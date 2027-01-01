//! Input state recorder, replay playback, save-state loader, and cheat patch commands.

use super::*;

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct StateRecorder {
    pub last_inputs: u16,
    pub frames_since_last: u32,
    pub total_frames: u32,
    pub replay_pos: u32,
    pub replay_pos_last_complete: u32,
    pub replay_frame_counter: u32,
    pub replay_next_cmd_at: u32,
    pub replay_cmd: u8,
    pub replay_mode: bool,
    pub log: ByteArray,
    pub base_snapshot: ByteArray,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateRecoderMultiPatch {
    pub count: u32,
    pub addr: u32,
    pub vals: [u8; 256],
}

impl Default for StateRecoderMultiPatch {
    fn default() -> Self {
        Self {
            count: 0,
            addr: 0,
            vals: [0; 256],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveLoadCommand {
    Save = 0,
    Load = 1,
    Replay = 2,
}


/// Recorded machine snapshot (WRAM, VRAM, SRAM, CGRAM, OAM, PPU registers, DMA channels)
/// used to seed a clean native gameplay segment.
pub struct ForeignMachineSeed<'a> {
    pub wram: &'a [u8],
    pub vram: &'a [u8],
    pub sram: &'a [u8],
    pub cgram: &'a [u16],
    pub oam: &'a [u8],
    pub ppu_override: Option<snes::PpuState>,
    pub dma_override: Option<snes::DmaState>,
}

impl ZeldaState {
    pub fn byte_array_append_vl(arr: &mut ByteArray, mut v: u32) {
        while v >= 255 {
            byte_array_append_byte(arr, 255);
            v -= 255;
        }
        byte_array_append_byte(arr, v as u8);
    }

    pub fn state_recorder_read_vl(data: &[u8], replay_pos: &mut usize) -> u32 {
        let mut value = 0u32;
        loop {
            assert!(*replay_pos < data.len());
            let byte = data[*replay_pos];
            *replay_pos += 1;
            value = value.wrapping_add(byte as u32);
            if byte != 255 {
                return value;
            }
        }
    }

    pub fn load_func(ctx: &mut LoadFuncState<'_>, data: &mut [u8]) {
        debug_assert!(ctx.remaining() >= data.len());
        let end = ctx.pos + data.len();
        data.copy_from_slice(&ctx.p[ctx.pos..end]);
        ctx.pos = end;
    }

    pub(super) fn load_snes_state(&mut self, func: &mut SaveLoadFunc<'_, '_>) {
        self.internal_save_load(func);
        self.display_update()
            .restore_spotlight_hdma_from_saveload_buffer();
        self.zelda_restore_music_after_load_locked(false);
        self.reload_direct_native_states_from_ram();
        self.sync_native_game_state_from_ram();
        self.reconstitute_palette_mirror_from_shadow();
        self.assert_native_world_location_state_matches_ram();
        self.assert_native_display_state_matches_ram();
        self.sync_overworld_map16_state_from_ram();
    }

    /// Replace WRAM, VRAM, SRAM, CGRAM, OAM, PPU registers, and DMA channels with a
    /// recorded machine snapshot and rebuild all native owners, palettes, CHR metadata,
    /// and active song bank / music state for deterministic segment execution.
    pub fn seed_from_foreign_image(&mut self, seed: ForeignMachineSeed<'_>) -> Result<(), String> {
        let ForeignMachineSeed {
            wram,
            vram,
            sram,
            cgram,
            oam,
            ppu_override,
            dma_override,
        } = seed;
        if wram.len() != self.ram.len() {
            return Err(format!(
                "seed WRAM has {} bytes, expected {}",
                wram.len(),
                self.ram.len()
            ));
        }
        if vram.len() != 0x1_0000 {
            return Err(format!("seed VRAM has {} bytes, expected 65536", vram.len()));
        }
        if cgram.len() != 0x100 {
            return Err(format!("seed CGRAM has {} colors, expected 256", cgram.len()));
        }
        if oam.len() != 0x220 {
            return Err(format!("seed OAM has {} bytes, expected 544", oam.len()));
        }
        if sram.is_empty() || sram.len() > self.sram.len() {
            return Err(format!(
                "seed SRAM has {} bytes, expected 1..={}",
                sram.len(),
                self.sram.len()
            ));
        }

        self.pacing.reset();
        self.bg3_vwf_glyph_runs.clear();
        self.bg3_vwf_glyph_run_dialogue_offsets.clear();
        self.published_bg3_vwf_glyph_runs.clear();
        self.published_bg3_vwf_glyph_run_dialogue_offsets.clear();

        self.import_wram_image(wram);
        self.sram[..sram.len()].copy_from_slice(sram);

        if let Some(mut ppu) = ppu_override {
            ppu.render_flags = self.ppu.render_flags;
            ppu.render_pitch = self.ppu.render_pitch;
            ppu.render_buffer = self.ppu.render_buffer.take();
            ppu.extra_left_cur = self.ppu.extra_left_cur;
            ppu.extra_right_cur = self.ppu.extra_right_cur;
            ppu.extra_left_right = self.ppu.extra_left_right;
            ppu.extra_bottom_cur = self.ppu.extra_bottom_cur;
            ppu.mode7_perspective_low = self.ppu.mode7_perspective_low;
            ppu.mode7_perspective_high = self.ppu.mode7_perspective_high;
            self.ppu = ppu;
        }
        self.ppu.vram = vram
            .chunks_exact(2)
            .map(|w| u16::from_le_bytes([w[0], w[1]]))
            .collect();
        self.ppu.cgram = cgram.to_vec();
        self.ppu.oam = oam
            .chunks_exact(2)
            .map(|w| u16::from_le_bytes([w[0], w[1]]))
            .collect();
        if let Some(dma) = dma_override {
            self.dma = dma;
        }

        self.display_update()
            .restore_spotlight_hdma_from_saveload_buffer();
        self.reload_direct_native_states_from_ram();
        self.sync_native_game_state_from_ram();
        self.reconstitute_palette_mirror_from_shadow();
        self.assert_native_world_location_state_matches_ram();
        self.assert_native_display_state_matches_ram();
        self.sync_overworld_map16_state_from_ram();
        self.reconstitute_vram_chr_sources_from_state();
        self.restore_audio_from_seeded_state()?;
        self.initialized = true;
        Ok(())
    }

    pub fn state_recorder_record_cmd(sr: &mut StateRecorder, cmd: u8) {
        let frames = sr.frames_since_last;
        sr.frames_since_last = 0;
        let x = if cmd < 0xc0 { 0xf } else { 0x1 };
        byte_array_append_byte(
            &mut sr.log,
            cmd | if frames < x { frames as u8 } else { x as u8 },
        );
        if frames >= x {
            Self::byte_array_append_vl(&mut sr.log, frames - x);
        }
    }

    pub fn state_recorder_record(sr: &mut StateRecorder, inputs: u16) {
        let diff = inputs ^ sr.last_inputs;
        if diff != 0 {
            sr.last_inputs = inputs;
            for i in 0..12 {
                if (diff >> i) & 1 != 0 {
                    Self::state_recorder_record_cmd(sr, (i << 4) as u8);
                }
            }
        }
        sr.frames_since_last = sr.frames_since_last.wrapping_add(1);
        sr.total_frames = sr.total_frames.wrapping_add(1);
    }

    pub fn state_recorder_record_patch_byte(
        sr: &mut StateRecorder,
        addr: u32,
        value: &[u8],
        num: usize,
    ) {
        assert!(addr < 0x20000);
        assert!(num <= value.len());
        let lq = (num.saturating_sub(1)).min(3);
        Self::state_recorder_record_cmd(
            sr,
            0xc0 | (if addr & 0x10000 != 0 { 2 } else { 0 }) | ((lq as u8) << 2),
        );
        if lq == 3 {
            Self::byte_array_append_vl(&mut sr.log, (num - 1 - 3) as u32);
        }
        byte_array_append_byte(&mut sr.log, (addr >> 8) as u8);
        byte_array_append_byte(&mut sr.log, addr as u8);
        for &byte in value.iter().take(num) {
            byte_array_append_byte(&mut sr.log, byte);
        }
    }

    pub fn state_recorder_clear_key_log(&mut self, sr: &mut StateRecorder) {
        sr.base_snapshot.data.clear();
        let mut save = SaveLoadFunc::Save(&mut sr.base_snapshot);
        self.save_snes_state(&mut save);

        let old_log = std::mem::take(&mut sr.log);
        let old_frames_since_last = sr.frames_since_last;
        sr.frames_since_last = 0;
        if sr.last_inputs != 0 {
            for i in 0..12 {
                if (sr.last_inputs >> i) & 1 != 0 {
                    Self::state_recorder_record_cmd(sr, (i << 4) as u8);
                }
            }
        }
        if sr.replay_mode {
            if sr.replay_next_cmd_at != u32::MAX {
                sr.replay_next_cmd_at = sr.replay_next_cmd_at.wrapping_sub(old_frames_since_last);
                sr.frames_since_last = sr.replay_next_cmd_at;
                sr.replay_pos_last_complete = sr.log.size() as u32;
                Self::state_recorder_record_cmd(sr, sr.replay_cmd);
                let old_replay_pos = sr.replay_pos as usize;
                sr.replay_pos = sr.log.size() as u32;
                byte_array_append_data(&mut sr.log, &old_log.data[old_replay_pos..]);
            }
            sr.total_frames = sr.total_frames.wrapping_sub(sr.replay_frame_counter);
            sr.replay_frame_counter = 0;
        } else {
            sr.total_frames = 0;
        }
        sr.frames_since_last = 0;
    }

    pub fn read_from_file<R: Read>(f: &mut R, data: &mut [u8]) {
        f.read_exact(data).expect("fread failed");
    }

    pub fn state_recorder_load<R: Read>(
        &mut self,
        sr: &mut StateRecorder,
        f: &mut R,
        replay_mode: bool,
    ) {
        let mut hdr_bytes = [0u8; 32];
        Self::read_from_file(f, &mut hdr_bytes);
        let mut hdr = [0u32; 8];
        for i in 0..8 {
            hdr[i] = u32::from_le_bytes([
                hdr_bytes[i * 4],
                hdr_bytes[i * 4 + 1],
                hdr_bytes[i * 4 + 2],
                hdr_bytes[i * 4 + 3],
            ]);
        }
        assert_eq!(hdr[0], 1);

        sr.total_frames = hdr[1];
        sr.log.data.resize(hdr[2] as usize, 0);
        Self::read_from_file(f, &mut sr.log.data);
        sr.last_inputs = hdr[3] as u16;
        sr.frames_since_last = hdr[4];

        sr.base_snapshot
            .data
            .resize(if hdr[5] & 1 != 0 { hdr[6] as usize } else { 0 }, 0);
        Self::read_from_file(f, &mut sr.base_snapshot.data);

        sr.replay_next_cmd_at = 0;
        sr.replay_mode = replay_mode;
        if replay_mode {
            sr.frames_since_last = 0;
            sr.last_inputs = 0;
            sr.replay_pos = 0;
            sr.replay_pos_last_complete = 0;
            sr.replay_frame_counter = 0;
            if !sr.base_snapshot.data.is_empty() {
                let mut state = LoadFuncState::new(&sr.base_snapshot.data);
                let mut load = SaveLoadFunc::Load(&mut state);
                self.load_snes_state(&mut load);
                assert_eq!(state.remaining(), 0);
            } else {
                self.zelda_reset(false);
            }
        } else {
            sr.replay_pos = hdr[5] >> 1;
            sr.replay_pos_last_complete = sr.replay_pos;
            sr.replay_frame_counter = hdr[7];
            sr.replay_mode = sr.replay_frame_counter != 0;

            let mut arr = vec![0; hdr[6] as usize];
            Self::read_from_file(f, &mut arr);
            let mut state = LoadFuncState::new(&arr);
            let mut load = SaveLoadFunc::Load(&mut state);
            self.load_snes_state(&mut load);
            assert_eq!(state.remaining(), 0);
        }
    }

    /// Match Snes9x libretro's opposing-direction handling.
    ///
    /// The core reports buttons in libretro ID order: Up, Down, Left, Right.
    /// With `Settings.UpAndDown` disabled, each pressed direction first clears
    /// both directions on its axis and then sets itself. Consequently Down wins
    /// Up+Down and Right wins Left+Right. Preserve every non-direction button.
    pub(super) fn sanitize_frame_inputs(inputs: i32) -> u16 {
        let mut raw = inputs as u16;
        // Reject impossible opposing D-pad combinations (Down wins Up+Down, Right wins Left+Right).
        const UP: u16 = 0x0800;
        const DOWN: u16 = 0x0400;
        const LEFT: u16 = 0x0200;
        const RIGHT: u16 = 0x0100;
        if raw & (UP | DOWN) == (UP | DOWN) {
            raw &= !UP;
        }
        if raw & (LEFT | RIGHT) == (LEFT | RIGHT) {
            raw &= !LEFT;
        }
        raw
    }

    pub fn zelda_run_frame(&mut self, inputs: i32) -> bool {
        self.zelda_run_frame_with_replay_input_override(inputs, None)
    }

    pub fn zelda_set_language(&mut self, language: Option<&str>) {
        let mut found = [0u8, 0, 0];
        if let Some(language) = language {
            let language_bytes = config_value_bytes(language);
            for i in 0.. {
                let Some(map) = self.asset_memblk(96, i) else {
                    eprintln!("Unable to find language '{}'", language);
                    break;
                };
                let name = find_index_in_memblk(map, 0);
                if name.ptr == language_bytes {
                    let conf = find_index_in_memblk(map, 1);
                    if conf.ptr.len() >= 3 {
                        found.copy_from_slice(&conf.ptr[..3]);
                    }
                    break;
                }
            }
        }
        self.dialogue_blk_index = found[0] as usize;
        self.dialogue_font_blk_index = found[1] as usize;
        self.dialogue_flags = found[2];
    }

    pub fn state_recoder_multi_patch_init(mp: &mut StateRecoderMultiPatch) {
        mp.count = 0;
        mp.addr = 0;
    }

    pub fn state_recoder_multi_patch_commit(
        sr: &mut StateRecorder,
        mp: &mut StateRecoderMultiPatch,
    ) {
        if mp.count != 0 {
            Self::state_recorder_record_patch_byte(sr, mp.addr, &mp.vals, mp.count as usize);
        }
    }

    pub fn state_recoder_multi_patch_patch(
        &mut self,
        sr: &mut StateRecorder,
        mp: &mut StateRecoderMultiPatch,
        addr: u32,
        value: u8,
    ) {
        if mp.count >= 256 || addr != mp.addr.wrapping_add(mp.count) {
            Self::state_recoder_multi_patch_commit(sr, mp);
            mp.addr = addr;
            mp.count = 0;
        }
        mp.vals[mp.count as usize] = value;
        mp.count += 1;
        self.set_compatibility_ram_byte(addr as usize, value);
    }

    pub fn patch_command(&mut self, c: char) {
        let mut state_recorder = std::mem::take(&mut self.state_recorder);
        let mut mp = StateRecoderMultiPatch::default();
        Self::state_recoder_multi_patch_init(&mut mp);
        match c {
            'w' => {
                self.state_recoder_multi_patch_patch(
                    &mut state_recorder,
                    &mut mp,
                    wram_patch_addr(LINK_HEARTS_FILLER),
                    80,
                );
                self.state_recoder_multi_patch_patch(
                    &mut state_recorder,
                    &mut mp,
                    wram_patch_addr(LINK_MAGIC_FILLER),
                    80,
                );
            }
            'W' => {
                self.state_recoder_multi_patch_patch(
                    &mut state_recorder,
                    &mut mp,
                    wram_patch_addr(LINK_BOMB_FILLER),
                    10,
                );
                self.state_recoder_multi_patch_patch(
                    &mut state_recorder,
                    &mut mp,
                    wram_patch_addr(LINK_ARROW_REFILL_COUNTER),
                    10,
                );
                let rupees = self
                    .game_state
                    .inventory
                    .player_resources
                    .rupees_goal()
                    .wrapping_add(100);
                self.state_recoder_multi_patch_patch(
                    &mut state_recorder,
                    &mut mp,
                    wram_patch_addr(LINK_RUPEES_GOAL),
                    rupees as u8,
                );
                self.state_recoder_multi_patch_patch(
                    &mut state_recorder,
                    &mut mp,
                    wram_patch_addr(LINK_RUPEES_GOAL + 1),
                    (rupees >> 8) as u8,
                );
            }
            'k' => self.state_recorder_clear_key_log(&mut state_recorder),
            'o' => self.state_recoder_multi_patch_patch(
                &mut state_recorder,
                &mut mp,
                wram_patch_addr(LINK_NUM_KEYS),
                1,
            ),
            'l' => Self::state_recorder_stop_replay(&mut state_recorder),
            'E' => self.state_recoder_multi_patch_patch(
                &mut state_recorder,
                &mut mp,
                wram_patch_addr(CHEAT_WALK_THROUGH_WALLS),
                self.game_state
                    .player
                    .follower_link
                    .cheat_walk_through_walls()
                    ^ 1,
            ),
            _ => {}
        }
        Self::state_recoder_multi_patch_commit(&mut state_recorder, &mut mp);
        self.state_recorder = state_recorder;
    }
}
