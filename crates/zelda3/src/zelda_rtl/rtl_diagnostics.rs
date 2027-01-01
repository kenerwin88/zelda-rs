//! Native frame entry point, state recorder replay, and lightweight diagnostics.

use super::*;

impl ZeldaState {
    pub(super) fn trace_frame_matches(&self, target: u32) -> bool {
        self.frame_ctr_dbg == target || self.state_recorder.replay_frame_counter == target
    }

    pub(super) fn replay_assert_native_coherent(&self, label: &str) {
        let Ok(mode) = crate::debug_env::var!("ZELDA3_ASSERT_NATIVE_COHERENT") else {
            return;
        };
        if let Some(frame) = Self::parse_trace_env_u32("ZELDA3_ASSERT_COHERENT_FRAME") {
            if !self.trace_frame_matches(frame) {
                return;
            }
        }
        let mut bad = self.game_state.report_incoherent_with_ram(&self.wram_image());
        if let Ok(ignore) = crate::debug_env::var!("ZELDA3_ASSERT_COHERENT_IGNORE") {
            let ignore: Vec<&str> = ignore.split(',').map(|s| s.trim()).collect();
            bad.retain(|name| !ignore.contains(name));
        }
        if bad.is_empty() {
            return;
        }
        let f = &self.game_state.frame;
        let msg = format!(
            "native-incoherent frame={} m=0x{:02x} sm=0x{:02x} ssm=0x{:02x} after '{label}': {:?}",
            self.frame_ctr_dbg, f.main_module, f.submodule, f.subsubmodule, bad
        );
        if mode == "panic" {
            panic!("{msg}");
        } else {
            eprintln!("{msg}");
        }
    }

    pub(super) fn replay_assert_scratch_conflicts(&self, label: &str) {
        let Ok(mode) = crate::debug_env::var!("ZELDA3_ASSERT_SCRATCH_CONFLICTS") else {
            return;
        };
        let conflicts = self.game_state.report_scratch_conflicts(&self.ram);
        if conflicts.is_empty() {
            return;
        }
        let f = &self.game_state.frame;
        for (addr, winner, wv, loser, lv) in &conflicts {
            let msg = format!(
                "scratch-conflict frame={} m=0x{:02x} sm=0x{:02x} ssm=0x{:02x} after '{label}': \
                 0x{addr:05x} {winner}=0x{wv:02x} clobbers {loser}=0x{lv:02x}",
                self.frame_ctr_dbg, f.main_module, f.submodule, f.subsubmodule
            );
            if mode == "panic" {
                panic!("{msg}");
            } else {
                eprintln!("{msg}");
            }
        }
    }

    pub(super) fn replay_trace_ram_watch(&self, label: &str) {
        self.replay_assert_native_coherent(label);
        self.replay_assert_scratch_conflicts(label);
    }

    pub(super) fn parse_trace_env_u32(name: &str) -> Option<u32> {
        let value = crate::debug_env::var(name).ok()?;
        if let Some(hex) = value
            .strip_prefix("0x")
            .or_else(|| value.strip_prefix("0X"))
        {
            u32::from_str_radix(hex, 16).ok()
        } else {
            value.parse::<u32>().ok()
        }
    }

    #[track_caller]
    pub(crate) fn assert_native_world_location_state_matches_ram(&self) {
        debug_assert_eq!(
            self.game_state.world.location,
            crate::game_state::WorldLocationState::load_from_ram(&self.ram),
            "native world location state diverged from compatibility RAM",
        );
    }

    pub fn state_recorder_read_next_replay_state(&mut self, sr: &mut StateRecorder) -> u16 {
        assert!(sr.replay_mode);
        while sr.frames_since_last >= sr.replay_next_cmd_at {
            let mut replay_pos = sr.replay_pos as usize;
            if replay_pos != sr.replay_pos_last_complete as usize {
                sr.frames_since_last = 0;
                if sr.replay_cmd < 0xc0 {
                    sr.last_inputs ^= 1 << (sr.replay_cmd >> 4);
                } else if sr.replay_cmd < 0xd0 {
                    let mut nb = 1usize + ((sr.replay_cmd >> 2) & 3) as usize;
                    if nb == 4 {
                        loop {
                            let t = sr.log.data[replay_pos];
                            replay_pos += 1;
                            nb += t as usize;
                            if t != 255 {
                                break;
                            }
                        }
                    }
                    let mut addr = (((sr.replay_cmd >> 1) & 1) as u32) << 16;
                    addr |= (sr.log.data[replay_pos] as u32) << 8;
                    replay_pos += 1;
                    addr |= sr.log.data[replay_pos] as u32;
                    replay_pos += 1;
                    while nb != 0 {
                        let offset = (addr & 0x1ffff) as usize;
                        self.set_compatibility_ram_byte(offset, sr.log.data[replay_pos]);
                        replay_pos += 1;
                        addr = addr.wrapping_add(1);
                        nb -= 1;
                    }
                } else if sr.replay_cmd < 0xe0 {
                    let snapshot_size =
                        Self::state_recorder_read_vl(&sr.log.data, &mut replay_pos) as usize;
                    assert!(snapshot_size <= sr.log.size().saturating_sub(replay_pos));
                    let snapshot_end = replay_pos + snapshot_size;
                    let mut state = LoadFuncState::new(&sr.log.data[replay_pos..snapshot_end]);
                    let mut load = SaveLoadFunc::Load(&mut state);
                    self.load_snes_state(&mut load);
                    assert_eq!(state.remaining(), 0);
                    replay_pos = snapshot_end;
                    sr.last_inputs = 0;
                } else {
                    panic!("unknown replay command {:02x}", sr.replay_cmd);
                }
            }
            sr.replay_pos_last_complete = replay_pos as u32;
            if replay_pos >= sr.log.size() {
                sr.replay_pos = replay_pos as u32;
                sr.replay_next_cmd_at = u32::MAX;
                break;
            }

            let cmd = sr.log.data[replay_pos];
            replay_pos += 1;
            let mask = if cmd < 0xc0 { 0xf } else { 0x1 };
            let mut frames = (cmd & mask) as u32;
            if frames == mask as u32 {
                loop {
                    let t = sr.log.data[replay_pos];
                    replay_pos += 1;
                    frames += t as u32;
                    if t != 255 {
                        break;
                    }
                }
            }
            sr.replay_next_cmd_at = frames;
            sr.replay_cmd = cmd;
            sr.replay_pos = replay_pos as u32;
        }
        sr.frames_since_last = sr.frames_since_last.wrapping_add(1);
        sr.replay_frame_counter = sr.replay_frame_counter.wrapping_add(1);
        if sr.replay_frame_counter >= sr.total_frames {
            sr.replay_mode = false;
        }
        sr.last_inputs
    }

    pub fn state_recorder_stop_replay(sr: &mut StateRecorder) {
        if !sr.replay_mode {
            return;
        }
        sr.replay_mode = false;
        sr.total_frames = sr.replay_frame_counter;
        sr.log.data.truncate(sr.replay_pos_last_complete as usize);
    }

    pub fn state_recorder_read_next_replay_state_with_input_override(
        &mut self,
        sr: &mut StateRecorder,
        input_override: Option<u16>,
    ) -> u16 {
        let replay_input = self.state_recorder_read_next_replay_state(sr);
        input_override.unwrap_or(replay_input)
    }

    /// Advance the game by one 60 Hz native frame.
    pub fn zelda_run_frame_with_replay_input_override(
        &mut self,
        inputs: i32,
        replay_input_override: Option<u16>,
    ) -> bool {
        let raw_inputs = inputs as u16;
        let inputs = Self::sanitize_frame_inputs(inputs);
        let replay_input_override =
            replay_input_override.map(|input| Self::sanitize_frame_inputs(input as i32));
        self.frame_ctr_dbg = self.frame_ctr_dbg.wrapping_add(1);

        let mut state_recorder = std::mem::take(&mut self.state_recorder);
        let is_replay = state_recorder.replay_mode;
        let input_state = if is_replay {
            self.state_recorder_read_next_replay_state_with_input_override(
                &mut state_recorder,
                replay_input_override,
            )
        } else {
            Self::state_recorder_record(&mut state_recorder, inputs);
            let apui00 = self.zelda_is_music_playing() as u8;
            if apui00 != self.game_state.system_signals.apui00() {
                self.signals_mut().set_apui00(apui00);
                Self::state_recorder_record_patch_byte(
                    &mut state_recorder,
                    SystemSignalsState::apui00_offset() as u32,
                    &[apui00],
                    1,
                );
            }
            if self.initialized_animated_tile_data_source() {
                if self.game_state.system_signals.bugs_fixed() < BUGFIX_LATEST {
                    self.signals_mut().set_bugs_fixed(BUGFIX_LATEST);
                    Self::state_recorder_record_patch_byte(
                        &mut state_recorder,
                        RAM_BUGS_FIXED as u32,
                        &[BUGFIX_LATEST],
                        1,
                    );
                }
                let wanted = self.wanted_zelda_features;
                if self.game_state.enhanced_features.bits() != wanted {
                    self.game_state.enhanced_features.set_bits(wanted);
                    Self::state_recorder_record_patch_byte(
                        &mut state_recorder,
                        ENHANCED_FEATURES0 as u32,
                        &wanted.to_le_bytes(),
                        4,
                    );
                }
            }
            inputs
        };
        self.previous_host_controller_input = if is_replay {
            raw_replay_input_override_or(replay_input_override, input_state)
        } else {
            raw_inputs
        };
        self.state_recorder = state_recorder;

        self.sync_native_game_state_from_ram();

        // Advance the 3D polyhedral worker (Triforce / crystal maiden) on its
        // configured frame cadence whenever the poly thread is active.
        let run_poly = self.game_state.display.nmi_thread_active && self.pacing.should_step_poly();
        let run_what = crate::RUN_MAIN | if run_poly { crate::RUN_POLY } else { 0 };

        crate::types::ww_set_cur_frame(self.frame_ctr_dbg);
        self.run_frame_internal(input_state, run_what);
        self.zelda_push_apu_state();
        is_replay
    }
}

fn raw_replay_input_override_or(override_input: Option<u16>, fallback: u16) -> u16 {
    override_input.unwrap_or(fallback)
}
