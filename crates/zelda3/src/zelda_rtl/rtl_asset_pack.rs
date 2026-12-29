//! Asset pack parser, ROM header stripping, and LZ asset decompression.

use super::*;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub(super) struct AssetPack {
    data: Vec<u8>,
    ranges: Vec<(usize, usize)>,
    #[serde(default)]
    names: Vec<String>,
    #[serde(skip)]
    tile_catalog: std::sync::OnceLock<Vec<[crate::tile_definition::NativeTile; 2]>>,
    #[serde(skip)]
    pub(super) dialogue_source_ir_table:
        std::sync::OnceLock<Option<Vec<Vec<crate::dialogue_ir::DialogueIrOp>>>>,
}

impl AssetPack {
    pub(super) const OVERWORLD_ATTRIBUTES_ASSET: usize = 163;

    pub(super) fn parse(data: &[u8]) -> Result<Self, String> {
        if data.len() < 88 || &data[..16] != ASSET_SIGNATURE_PREFIX {
            return Err("invalid zelda3_assets.dat signature".to_string());
        }

        let count = read_le_u32(data, 80)? as usize;
        let key_sig_len = read_le_u32(data, 84)? as usize;
        let sizes_start = 88usize;
        let key_sig_start = sizes_start
            .checked_add(count.checked_mul(4).ok_or("asset count overflow")?)
            .ok_or("asset header overflow")?;
        let mut offset = key_sig_start
            .checked_add(key_sig_len)
            .ok_or("asset key signature overflow")?;
        if key_sig_start > data.len() || offset > data.len() {
            return Err("asset header extends past file".to_string());
        }
        let names = data[key_sig_start..offset]
            .split(|byte| *byte == 0)
            .filter(|name| !name.is_empty())
            .map(|name| String::from_utf8(name.to_vec()).map_err(|_| "asset name is not utf8"))
            .collect::<Result<Vec<_>, _>>()?;
        if names.len() != count {
            return Err(format!(
                "asset key signature has {} names, expected {count}",
                names.len()
            ));
        }

        let mut ranges = Vec::with_capacity(count);
        for i in 0..count {
            let size = read_le_u32(data, sizes_start + i * 4)? as usize;
            offset = (offset + 3) & !3;
            let end = offset.checked_add(size).ok_or("asset range overflow")?;
            if end > data.len() {
                return Err("asset range extends past file".to_string());
            }
            ranges.push((offset, end));
            offset = end;
        }

        let data = data.to_vec();
        let dialogue_source_ir_table =
            Self::parse_dialogue_source_ir_table_result(&data, &ranges, &names)?;
        if names.iter().any(|name| name == "kDialogue") && dialogue_source_ir_table.is_none() {
            return Err(format!(
                "asset pack contains kDialogue but is missing required {DIALOGUE_SOURCE_SIDECAR_ASSET_NAME}"
            ));
        }

        let tile_catalog = std::sync::OnceLock::from(Self::decode_tile_catalog(&data, &ranges));
        Ok(Self {
            data,
            ranges,
            names,
            tile_catalog,
            dialogue_source_ir_table: std::sync::OnceLock::from(dialogue_source_ir_table),
        })
    }

    pub(super) fn from_data_ranges(data: Vec<u8>, ranges: Vec<(usize, usize)>) -> Self {
        Self::from_named_data_ranges(data, ranges, Vec::new())
    }

    pub(super) fn from_named_data_ranges(
        data: Vec<u8>,
        ranges: Vec<(usize, usize)>,
        names: Vec<String>,
    ) -> Self {
        let dialogue_source_ir_table = Self::parse_dialogue_source_ir_table(&data, &ranges, &names);
        let tile_catalog = std::sync::OnceLock::from(Self::decode_tile_catalog(&data, &ranges));
        Self {
            data,
            ranges,
            names,
            tile_catalog,
            dialogue_source_ir_table: std::sync::OnceLock::from(dialogue_source_ir_table),
        }
    }

    pub(super) fn memblk(&self, asset: usize, index: usize) -> Option<MemBlk<'_>> {
        let ptr = self.asset(asset)?;
        Some(find_index_in_memblk(MemBlk { ptr }, index))
    }

    pub(super) fn asset(&self, index: usize) -> Option<&[u8]> {
        let (start, end) = *self.ranges.get(index)?;
        Some(&self.data[start..end])
    }

    pub(super) fn asset_by_name(&self, name: &str) -> Option<&[u8]> {
        let index = self.names.iter().position(|candidate| candidate == name)?;
        self.asset(index)
    }

    pub(super) fn dialogue_source_sidecar_in<'a>(
        data: &'a [u8],
        ranges: &[(usize, usize)],
        names: &[String],
    ) -> Result<Option<&'a [u8]>, String> {
        let Some(index) = names
            .iter()
            .position(|name| name == DIALOGUE_SOURCE_SIDECAR_ASSET_NAME)
        else {
            return Ok(None);
        };
        let (start, end) = *ranges
            .get(index)
            .ok_or_else(|| format!("{DIALOGUE_SOURCE_SIDECAR_ASSET_NAME} range is missing"))?;
        let asset = data
            .get(start..end)
            .ok_or_else(|| format!("{DIALOGUE_SOURCE_SIDECAR_ASSET_NAME} range is invalid"))?;
        let payload = asset
            .strip_prefix(DIALOGUE_SOURCE_SIDECAR_MAGIC)
            .ok_or_else(|| {
                format!("{DIALOGUE_SOURCE_SIDECAR_ASSET_NAME} has invalid semantic sidecar magic")
            })?;
        if payload.is_empty() {
            return Err(format!(
                "{DIALOGUE_SOURCE_SIDECAR_ASSET_NAME} has empty semantic sidecar payload"
            ));
        }
        Ok(Some(payload))
    }

    pub(super) fn parse_dialogue_source_ir_table(
        data: &[u8],
        ranges: &[(usize, usize)],
        names: &[String],
    ) -> Option<Vec<Vec<crate::dialogue_ir::DialogueIrOp>>> {
        Self::parse_dialogue_source_ir_table_result(data, ranges, names)
            .ok()
            .flatten()
    }

    pub(super) fn parse_dialogue_source_ir_table_result(
        data: &[u8],
        ranges: &[(usize, usize)],
        names: &[String],
    ) -> Result<Option<Vec<Vec<crate::dialogue_ir::DialogueIrOp>>>, String> {
        let Some(payload) = Self::dialogue_source_sidecar_in(data, ranges, names)? else {
            return Ok(None);
        };
        let table = bincode::deserialize(payload).map_err(|err| {
            format!("failed to deserialize {DIALOGUE_SOURCE_SIDECAR_ASSET_NAME}: {err}")
        })?;
        Ok(Some(table))
    }

    pub(super) fn source_dialogue_ir_for_message(
        &self,
        message_id: u16,
    ) -> Option<Vec<crate::dialogue_ir::DialogueIrOp>> {
        let table = self
            .dialogue_source_ir_table
            .get_or_init(|| {
                Self::parse_dialogue_source_ir_table(&self.data, &self.ranges, &self.names)
            })
            .as_ref()?;
        table.get(usize::from(message_id)).cloned()
    }

    pub(super) fn decode_tile_catalog(
        data: &[u8],
        ranges: &[(usize, usize)],
    ) -> Vec<[crate::tile_definition::NativeTile; 2]> {
        use crate::tile_definition::NativeTile;
        let bytes = ranges
            .get(Self::OVERWORLD_ATTRIBUTES_ASSET)
            .map(|&(start, end)| &data[start..end])
            .unwrap_or(&[]);
        (0..512)
            .map(|index| {
                let tile = NativeTile::from_cartridge(bytes.get(index).copied().unwrap_or(0));
                [tile, tile.with_cartridge_orientation(1)]
            })
            .collect()
    }

    pub(super) fn outdoor_tile_definition(&self, map8: u16) -> crate::tile_definition::NativeTile {
        let catalog = self
            .tile_catalog
            .get_or_init(|| Self::decode_tile_catalog(&self.data, &self.ranges));
        catalog[(map8 & 0x01ff) as usize][((map8 >> 14) & 1) as usize]
    }

    pub(super) fn asset_mut(&mut self, index: usize) -> Option<&mut [u8]> {
        if index == Self::OVERWORLD_ATTRIBUTES_ASSET {
            self.tile_catalog.take();
        }
        let (start, end) = *self.ranges.get(index)?;
        Some(&mut self.data[start..end])
    }
}


pub(super) fn strip_copier_header(rom: &[u8]) -> &[u8] {
    if rom.len() & 0xfffff == 0x200 {
        &rom[0x200..]
    } else {
        rom
    }
}

pub(super) fn read_le_u32(bytes: &[u8], offset: usize) -> Result<u32, String> {
    let end = offset
        .checked_add(4)
        .ok_or_else(|| "asset offset overflow".to_string())?;
    let word = bytes
        .get(offset..end)
        .ok_or_else(|| "asset header truncated".to_string())?;
    Ok(u32::from_le_bytes([word[0], word[1], word[2], word[3]]))
}


pub(super) fn decompress_asset(src: &[u8]) -> Vec<u8> {
    let mut dst = Vec::new();
    let mut cursor = 0usize;
    loop {
        let Some(mut cmd) = src.get(cursor).copied() else {
            return dst;
        };
        cursor += 1;
        if cmd == 0xff {
            return dst;
        }

        let len = if cmd & 0xe0 != 0xe0 {
            let len = (cmd & 0x1f) as usize + 1;
            cmd &= 0xe0;
            len
        } else {
            let Some(next) = src.get(cursor).copied() else {
                return dst;
            };
            cursor += 1;
            let len = next as usize + (((cmd & 3) as usize) << 8) + 1;
            cmd = (cmd << 3) & 0xe0;
            len
        };

        if cmd == 0 {
            for _ in 0..len {
                let Some(value) = src.get(cursor).copied() else {
                    return dst;
                };
                cursor += 1;
                dst.push(value);
            }
        } else if cmd & 0x80 != 0 {
            let Some(lo) = src.get(cursor).copied() else {
                return dst;
            };
            let Some(hi) = src.get(cursor + 1).copied() else {
                return dst;
            };
            cursor += 2;
            let mut offset = lo as usize | ((hi as usize) << 8);
            for _ in 0..len {
                let value = dst.get(offset).copied().unwrap_or(0);
                dst.push(value);
                offset += 1;
            }
        } else if cmd & 0x40 == 0 {
            let Some(value) = src.get(cursor).copied() else {
                return dst;
            };
            cursor += 1;
            dst.extend(std::iter::repeat_n(value, len));
        } else if cmd & 0x20 == 0 {
            let Some(lo) = src.get(cursor).copied() else {
                return dst;
            };
            let Some(hi) = src.get(cursor + 1).copied() else {
                return dst;
            };
            cursor += 2;
            for i in 0..len {
                dst.push(if i & 1 == 0 { lo } else { hi });
            }
        } else {
            let Some(mut value) = src.get(cursor).copied() else {
                return dst;
            };
            cursor += 1;
            for _ in 0..len {
                dst.push(value);
                value = value.wrapping_add(1);
            }
        }
    }
}

