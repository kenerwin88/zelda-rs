//! DMA + HDMA register and channel state.

#[derive(Default, Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct DmaChannel {
    pub b_adr: u8,
    pub a_bank: u8,
    pub ind_bank: u8,
    pub rep_count: u8,
    pub a_adr: u16,
    pub size: u16, // also indirect hdma adr
    pub table_adr: u16,
    pub unused_byte: u8,
    pub dma_active: bool,
    pub hdma_active: bool,
    pub mode: u8,
    pub fixed: bool,
    pub decrement: bool,
    pub indirect: bool,
    pub from_b: bool,
    pub unused_bit: bool,
    pub do_transfer: bool,
    pub terminated: bool,
    pub off_index: u8,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DmaState {
    pub channel: [DmaChannel; 8],
    pub hdma_timer: u16,
    pub dma_timer: u32,
    pub dma_busy: bool,
}

impl Default for DmaState {
    fn default() -> Self {
        let mut s = Self {
            channel: [DmaChannel::default(); 8],
            hdma_timer: 0,
            dma_timer: 0,
            dma_busy: false,
        };
        s.reset();
        s
    }
}

impl DmaState {
    pub const C_SAVELOAD_SIZE: usize = 192;

    pub fn new() -> Self {
        Self::default()
    }

    pub fn write_register(&mut self, adr: u16, val: u8) {
        let c = ((adr & 0x70) >> 4) as usize;
        let ch = &mut self.channel[c];
        match adr & 0xf {
            0x0 => {
                ch.mode = val & 0x7;
                ch.fixed = val & 0x8 != 0;
                ch.decrement = val & 0x10 != 0;
                ch.unused_bit = val & 0x20 != 0;
                ch.indirect = val & 0x40 != 0;
                ch.from_b = val & 0x80 != 0;
            }
            0x1 => ch.b_adr = val,
            0x2 => ch.a_adr = (ch.a_adr & 0xff00) | val as u16,
            0x3 => ch.a_adr = (ch.a_adr & 0x00ff) | ((val as u16) << 8),
            0x4 => ch.a_bank = val,
            0x5 => ch.size = (ch.size & 0xff00) | val as u16,
            0x6 => ch.size = (ch.size & 0x00ff) | ((val as u16) << 8),
            0x7 => ch.ind_bank = val,
            0x8 => ch.table_adr = (ch.table_adr & 0xff00) | val as u16,
            0x9 => ch.table_adr = (ch.table_adr & 0x00ff) | ((val as u16) << 8),
            0xa => ch.rep_count = val,
            0xb | 0xf => ch.unused_byte = val,
            _ => {}
        }
    }

    /// Channel registers power up with all-ones in most fields and `mode = 7`.
    pub fn reset(&mut self) {
        for c in &mut self.channel {
            c.b_adr = 0xff;
            c.a_adr = 0xffff;
            c.a_bank = 0xff;
            c.size = 0xffff;
            c.ind_bank = 0xff;
            c.table_adr = 0xffff;
            c.rep_count = 0xff;
            c.unused_byte = 0xff;
            c.dma_active = false;
            c.hdma_active = false;
            c.mode = 7;
            c.fixed = true;
            c.decrement = true;
            c.indirect = true;
            c.from_b = true;
            c.unused_bit = true;
            c.do_transfer = false;
            c.terminated = false;
            c.off_index = 0;
        }
        self.hdma_timer = 0;
        self.dma_timer = 0;
        self.dma_busy = false;
    }

    /// Byte layout used by C `dma_saveload`.
    pub fn save_c_saveload(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(Self::C_SAVELOAD_SIZE);
        for ch in &self.channel {
            out.push(ch.b_adr);
            out.push(ch.a_bank);
            out.push(ch.ind_bank);
            out.push(ch.rep_count);
            out.extend_from_slice(&ch.a_adr.to_le_bytes());
            out.extend_from_slice(&ch.size.to_le_bytes());
            out.extend_from_slice(&ch.table_adr.to_le_bytes());
            out.push(ch.unused_byte);
            out.push(ch.dma_active as u8);
            out.push(ch.hdma_active as u8);
            out.push(ch.mode);
            out.push(ch.fixed as u8);
            out.push(ch.decrement as u8);
            out.push(ch.indirect as u8);
            out.push(ch.from_b as u8);
            out.push(ch.unused_bit as u8);
            out.push(ch.do_transfer as u8);
            out.push(ch.terminated as u8);
            out.push(ch.off_index);
        }
        out.extend_from_slice(&self.hdma_timer.to_le_bytes());
        out.extend_from_slice(&[0; 2]);
        out.extend_from_slice(&self.dma_timer.to_le_bytes());
        out.push(self.dma_busy as u8);
        out.extend_from_slice(&[0; 7]);
        debug_assert_eq!(out.len(), Self::C_SAVELOAD_SIZE);
        out
    }

    pub fn load_c_saveload(&mut self, data: &[u8]) -> Result<(), String> {
        if data.len() != Self::C_SAVELOAD_SIZE {
            return Err(format!(
                "invalid DMA saveload size {}, expected {}",
                data.len(),
                Self::C_SAVELOAD_SIZE
            ));
        }
        let mut pos = 0usize;
        for ch in &mut self.channel {
            ch.b_adr = data[pos];
            ch.a_bank = data[pos + 1];
            ch.ind_bank = data[pos + 2];
            ch.rep_count = data[pos + 3];
            ch.a_adr = u16::from_le_bytes([data[pos + 4], data[pos + 5]]);
            ch.size = u16::from_le_bytes([data[pos + 6], data[pos + 7]]);
            ch.table_adr = u16::from_le_bytes([data[pos + 8], data[pos + 9]]);
            ch.unused_byte = data[pos + 10];
            ch.dma_active = data[pos + 11] != 0;
            ch.hdma_active = data[pos + 12] != 0;
            ch.mode = data[pos + 13];
            ch.fixed = data[pos + 14] != 0;
            ch.decrement = data[pos + 15] != 0;
            ch.indirect = data[pos + 16] != 0;
            ch.from_b = data[pos + 17] != 0;
            ch.unused_bit = data[pos + 18] != 0;
            ch.do_transfer = data[pos + 19] != 0;
            ch.terminated = data[pos + 20] != 0;
            ch.off_index = data[pos + 21];
            pos += 22;
        }
        self.hdma_timer = u16::from_le_bytes([data[pos], data[pos + 1]]);
        pos += 4;
        self.dma_timer =
            u32::from_le_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]]);
        pos += 4;
        self.dma_busy = data[pos] != 0;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c_saveload_layout_matches_dma_c_abi_size() {
        let mut dma = DmaState::new();
        dma.channel[0].b_adr = 0x18;
        dma.channel[0].a_adr = 0x1234;
        dma.channel[0].a_bank = 0x7e;
        dma.channel[0].size = 0x0400;
        dma.channel[0].mode = 1;
        dma.channel[0].dma_active = true;
        dma.hdma_timer = 0x5678;
        dma.dma_timer = 0x9abcdef0;
        dma.dma_busy = true;

        let bytes = dma.save_c_saveload();
        assert_eq!(bytes.len(), DmaState::C_SAVELOAD_SIZE);

        let mut restored = DmaState::new();
        restored.load_c_saveload(&bytes).unwrap();
        assert_eq!(restored.channel[0].b_adr, 0x18);
        assert_eq!(restored.channel[0].a_adr, 0x1234);
        assert_eq!(restored.channel[0].a_bank, 0x7e);
        assert_eq!(restored.channel[0].size, 0x0400);
        assert_eq!(restored.channel[0].mode, 1);
        assert!(restored.channel[0].dma_active);
        assert_eq!(restored.hdma_timer, 0x5678);
        assert_eq!(restored.dma_timer, 0x9abcdef0);
        assert!(restored.dma_busy);
    }

    #[test]
    fn reset_initializes_channels_to_ones() {
        let dma = DmaState::new();
        for ch in &dma.channel {
            assert_eq!(ch.b_adr, 0xff);
            assert_eq!(ch.a_adr, 0xffff);
            assert_eq!(ch.mode, 7);
            assert!(!ch.dma_active);
            assert!(!ch.hdma_active);
        }
    }

    #[test]
    fn write_register_updates_channel_fields() {
        let mut dma = DmaState::new();
        dma.write_register(0x4370, 0x41);
        dma.write_register(0x4371, 0x26);
        dma.write_register(0x4372, 0x34);
        dma.write_register(0x4373, 0x12);
        dma.write_register(0x4374, 0x7e);
        let ch = &dma.channel[7];
        assert_eq!(ch.mode, 1);
        assert!(ch.indirect);
        assert_eq!(ch.b_adr, 0x26);
        assert_eq!(ch.a_adr, 0x1234);
        assert_eq!(ch.a_bank, 0x7e);
    }
}
