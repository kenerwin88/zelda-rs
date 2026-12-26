//! Individual modern audio DSP voice synthesis and envelope state.

use super::*;

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) struct ModernVoice {
    pub(super) active: bool,
    #[serde(default)]
    pub(super) note_origin: Option<crate::game_output::AudioNoteOrigin>,
    pub(super) phase: u32,
    pub(super) phase_step: u32,
    pub(super) base_phase_step: u32,
    pub(super) amplitude: i32,
    pub(super) decay: u8,
    pub(super) timbre: u8,
    #[serde(default)]
    pub(super) instrument_timbre: u8,
    #[serde(default)]
    pub(super) noise_enabled: bool,
    #[serde(default)]
    pub(super) pan: i8,
    #[serde(default)]
    pub(super) echo_send: bool,
    pub(super) remaining_frames: u16,
    #[serde(default)]
    pub(super) pitch_slide_target: u32,
    #[serde(default)]
    pub(super) pitch_slide_frames: u8,
    #[serde(default)]
    pub(super) peak_amplitude: i32,
    #[serde(default)]
    pub(super) envelope_configured: bool,
    #[serde(default)]
    pub(super) envelope_attack_frames: u8,
    #[serde(default)]
    pub(super) envelope_decay_frames: u8,
    #[serde(default)]
    pub(super) envelope_sustain: u8,
    #[serde(default)]
    pub(super) envelope_release_frames: u8,
    #[serde(default)]
    pub(super) envelope_stage: u8,
    #[serde(default)]
    pub(super) envelope_frames_remaining: u8,
    #[serde(default)]
    pub(super) sample_data: Vec<i16>,
    #[serde(default)]
    pub(super) sample_loop_start: usize,
    #[serde(default)]
    pub(super) sample_loops: bool,
    #[serde(default)]
    pub(super) sample_position: u64,
    #[serde(default)]
    pub(super) sample_step: u64,
    #[serde(default)]
    pub(super) sample_backed: bool,
    #[serde(default)]
    pub(super) dsp_pitch_counter: u16,
    #[serde(default)]
    pub(super) dsp_sample_position: u64,
    #[serde(default)]
    pub(super) render_pitch_word: u16,
    #[serde(default)]
    pub(super) brr_block_start: usize,
    #[serde(default)]
    pub(super) brr_started: bool,
    #[serde(default)]
    pub(super) checkpoint_brr_decoder: Option<CheckpointBrrDecoder>,
    /// Decoded-sample index corresponding to the non-looping BRR END block.
    #[serde(default)]
    pub(super) dsp_terminal_block_start: Option<usize>,
    /// Samples remaining before a terminal header silences the voice pipeline.
    #[serde(default)]
    pub(super) dsp_end_pipeline: u8,
    #[serde(default)]
    pub(super) exact_pitch_word: u16,
    #[serde(default)]
    pub(super) dsp_pitch_configured: bool,
    #[serde(default)]
    pub(super) pitch_register_only: bool,
    #[serde(default)]
    pub(super) start_delay_samples: usize,
    #[serde(default)]
    pub(super) key_on_count: u32,
    #[serde(default)]
    pub(super) stereo_volume_configured: bool,
    #[serde(default)]
    pub(super) volume_left: i8,
    #[serde(default)]
    pub(super) volume_right: i8,
    #[serde(default)]
    pub(super) dsp_adsr1: u8,
    #[serde(default)]
    pub(super) dsp_adsr2: u8,
    #[serde(default)]
    pub(super) dsp_gain: u8,
    #[serde(default)]
    pub(super) dsp_envelope_configured: bool,
    #[serde(default)]
    pub(super) exact_parameters_pending: bool,
    #[serde(default)]
    pub(super) dsp_gain_level: u16,
    #[serde(default)]
    pub(super) dsp_hidden_gain_level: i32,
    #[serde(default)]
    pub(super) dsp_envelope_state: u8,
    #[serde(default)]
    pub(super) dsp_rate_counter: u16,
    #[serde(default)]
    pub(super) last_output_sample: i16,
    #[serde(default)]
    pub(super) mix_uses_previous_sample: bool,
    /// This voice was started by a raw KON event and therefore uses the
    /// free-running DSP pitch-counter/BRR pipeline.
    #[serde(default)]
    pub(super) dsp_key_on_timed: bool,
    /// A raw KON write waiting for the S-DSP's every-other-sample poll.
    #[serde(default)]
    pub(super) pending_dsp_key_on: Option<PendingDspKeyOn>,
    /// Parameters captured when the KON register is polled.
    #[serde(default)]
    pub(super) latched_dsp_key_on: Option<PendingDspKeyOn>,
    /// Remaining samples in the internal voice-start pipeline after KON poll.
    #[serde(default)]
    pub(super) dsp_key_on_pipeline: u8,
    #[serde(default)]
    pub(super) dsp_rate_phase: u32,
}

impl ModernVoice {
    pub(super) fn begin_decay_or_sustain(&mut self) {
        if self.envelope_configured && self.envelope_decay_frames != 0 {
            self.envelope_stage = ENVELOPE_DECAY;
            self.envelope_frames_remaining = self.envelope_decay_frames;
        } else {
            self.envelope_stage = ENVELOPE_SUSTAIN;
            self.envelope_frames_remaining = 0;
            if self.envelope_configured {
                self.amplitude = self.sustain_amplitude();
            }
        }
    }

    pub(super) fn begin_release(&mut self) {
        if self.dsp_envelope_configured {
            self.remaining_frames = 0;
            self.pitch_slide_frames = 0;
            self.dsp_envelope_state = 4;
            return;
        }
        if !self.active {
            return;
        }
        self.remaining_frames = 0;
        self.pitch_slide_frames = 0;
        if self.envelope_configured && self.envelope_release_frames != 0 {
            self.envelope_stage = ENVELOPE_RELEASE;
            self.envelope_frames_remaining = self.envelope_release_frames;
        } else {
            self.active = false;
            self.amplitude = 0;
        }
    }

    pub(super) fn sustain_amplitude(&self) -> i32 {
        self.peak_amplitude
            .saturating_mul(i32::from(self.envelope_sustain))
            / 15
    }

    pub(super) fn advance_envelope(&mut self) {
        if !self.active {
            return;
        }
        if self.dsp_envelope_configured {
            return;
        }
        match self.envelope_stage {
            ENVELOPE_ATTACK => {
                let remaining = i32::from(self.envelope_frames_remaining.max(1));
                self.amplitude += (self.peak_amplitude - self.amplitude) / remaining;
                self.envelope_frames_remaining = self.envelope_frames_remaining.saturating_sub(1);
                if self.envelope_frames_remaining == 0 {
                    self.amplitude = self.peak_amplitude;
                    self.begin_decay_or_sustain();
                }
            }
            ENVELOPE_DECAY => {
                let target = self.sustain_amplitude();
                let remaining = i32::from(self.envelope_frames_remaining.max(1));
                self.amplitude += (target - self.amplitude) / remaining;
                self.envelope_frames_remaining = self.envelope_frames_remaining.saturating_sub(1);
                if self.envelope_frames_remaining == 0 {
                    self.amplitude = target;
                    self.envelope_stage = ENVELOPE_SUSTAIN;
                }
            }
            ENVELOPE_RELEASE => {
                let remaining = i32::from(self.envelope_frames_remaining.max(1));
                self.amplitude -= self.amplitude / remaining;
                self.envelope_frames_remaining = self.envelope_frames_remaining.saturating_sub(1);
                if self.envelope_frames_remaining == 0 {
                    self.amplitude = 0;
                    self.active = false;
                    self.envelope_stage = ENVELOPE_SUSTAIN;
                }
            }
            _ => {}
        }
    }

    pub(super) fn rescale_phase_step(&mut self, sample_rate: usize) {
        let sample_rate = sample_rate.max(1) as u64;
        self.phase_step = ((u64::from(self.base_phase_step) * 44_100) / sample_rate) as u32;
    }

    pub(super) fn next_sample(&mut self) -> i32 {
        self.next_sample_with_ram(None)
    }

    pub(super) fn next_sample_with_ram(&mut self, sample_ram: Option<&[u8]>) -> i32 {
        self.next_sample_with_ram_at_counter(sample_ram, None)
    }

    pub(super) fn advance_dsp_envelope_at_optional_counter(&mut self, counter: Option<u16>) {
        if let Some(counter) = counter {
            self.advance_dsp_envelope_at_counter(counter);
        } else {
            self.advance_dsp_envelope_for_output_sample();
        }
    }

    pub(super) fn render_dsp_key_on_pipeline_sample(&mut self, envelope_counter: Option<u16>) -> bool {
        if !self.dsp_key_on_timed || self.dsp_key_on_pipeline == 0 {
            return false;
        }

        self.dsp_key_on_pipeline -= 1;
        self.dsp_sample_position = if self.dsp_key_on_pipeline & 3 != 0 {
            0x4000
        } else {
            0
        };
        self.dsp_pitch_counter = self.dsp_sample_position as u16;
        self.dsp_gain_level = 0;
        self.dsp_hidden_gain_level = 0;
        if self.dsp_key_on_pipeline == 0 {
            // S-DSP advances the envelope after emitting the final silent KON
            // sample, making that gain visible to the following sample.
            self.advance_dsp_envelope_at_optional_counter(envelope_counter);
        }
        true
    }

    pub(super) fn next_sample_with_ram_at_counter(
        &mut self,
        sample_ram: Option<&[u8]>,
        envelope_counter: Option<u16>,
    ) -> i32 {
        if self.start_delay_samples != 0 {
            self.start_delay_samples -= 1;
            return 0;
        }
        if self.render_dsp_key_on_pipeline_sample(envelope_counter) {
            return 0;
        }
        if !self.dsp_key_on_timed {
            self.advance_dsp_envelope_at_optional_counter(envelope_counter);
        }
        if self.sample_backed && !self.sample_data.is_empty() {
            let (mut index, fraction) = if self.dsp_pitch_configured {
                let pitch = self.render_pitch_word;
                if self.checkpoint_brr_decoder.is_none() {
                    // Raw KON voices follow the S-DSP order exactly: render
                    // from the current BRR cursor, then add pitch. Semantic
                    // voices retain their historical pre-increment contract.
                    if !self.dsp_key_on_timed {
                        self.dsp_sample_position =
                            self.dsp_sample_position.saturating_add(u64::from(pitch));
                    }
                    self.dsp_pitch_counter = self.dsp_sample_position as u16;
                    let index = (self.dsp_sample_position >> 12) as usize;
                    self.brr_block_start = index & !15;
                    (index, ((self.dsp_sample_position >> 4) & 0xff) as u8)
                } else {
                    let sum = u32::from(self.dsp_pitch_counter) + u32::from(pitch);
                    let overflow = sum > 0xffff;
                    self.dsp_pitch_counter = sum as u16;
                    if overflow {
                        if let (Some(decoder), Some(sample_ram)) =
                            (&mut self.checkpoint_brr_decoder, sample_ram)
                        {
                            if let Some(block) = decoder.decode_next(sample_ram) {
                                let history_start = self.brr_block_start.saturating_add(13);
                                let history = [
                                    self.sample_data.get(history_start).copied().unwrap_or(0),
                                    self.sample_data
                                        .get(history_start + 1)
                                        .copied()
                                        .unwrap_or(0),
                                    self.sample_data
                                        .get(history_start + 2)
                                        .copied()
                                        .unwrap_or(0),
                                ];
                                self.sample_data.clear();
                                self.sample_data.extend_from_slice(&history);
                                self.sample_data.extend_from_slice(&block);
                                self.brr_block_start = 3;
                            } else {
                                self.brr_block_start = self.sample_data.len();
                            }
                        } else if self.brr_started {
                            self.brr_block_start = self.brr_block_start.saturating_add(16);
                        } else {
                            self.brr_started = true;
                            self.brr_block_start = 0;
                        }
                    }
                    if !self.brr_started {
                        return 0;
                    }
                    self.dsp_sample_position =
                        ((self.brr_block_start as u64) << 12) | u64::from(self.dsp_pitch_counter);
                    (
                        self.brr_block_start + usize::from(self.dsp_pitch_counter >> 12),
                        ((self.dsp_pitch_counter >> 4) & 0xff) as u8,
                    )
                }
            } else {
                self.sample_position = self.sample_position.wrapping_add(self.sample_step);
                (
                    (self.sample_position >> 32) as usize,
                    (self.sample_position >> 24) as u8,
                )
            };
            if index >= self.sample_data.len() {
                if self.sample_loops && self.sample_loop_start < self.sample_data.len() {
                    let loop_len = self.sample_data.len() - self.sample_loop_start;
                    index = self.sample_loop_start + (index - self.sample_loop_start) % loop_len;
                    if self.dsp_pitch_configured {
                        self.brr_block_start = index & !15;
                        if self.checkpoint_brr_decoder.is_none() {
                            self.dsp_sample_position =
                                ((index as u64) << 12) | (self.dsp_sample_position & 0x0fff);
                            self.dsp_pitch_counter = self.dsp_sample_position as u16;
                        }
                    } else {
                        self.sample_position = (index as u64) << 32;
                    }
                } else {
                    // On the decode attempt after a non-looping BRR END, the
                    // DSP raises ENDX and forces the channel to release with
                    // zero gain. Preserve the rate counter: a later KON does
                    // not reset it.
                    if self.dsp_envelope_configured {
                        self.dsp_envelope_state = 4;
                        self.dsp_gain_level = 0;
                    }
                    self.active = false;
                    return 0;
                }
            }
            let flat_dsp_pipeline = self.dsp_key_on_timed && self.checkpoint_brr_decoder.is_none();
            let sample = if flat_dsp_pipeline {
                snes::apu::dsp_gaussian_interpolate(
                    self.sample_at(index as isize),
                    self.sample_at(index as isize + 1),
                    self.sample_at(index as isize + 2),
                    self.sample_at(index as isize + 3),
                    fraction,
                )
            } else if self.dsp_key_on_timed {
                snes::apu::dsp_gaussian_interpolate(
                    self.sample_at(index as isize - 2),
                    self.sample_at(index as isize - 1),
                    self.sample_at(index as isize),
                    self.sample_at(index as isize + 1),
                    fraction,
                )
            } else {
                snes::apu::dsp_gaussian_interpolate(
                    self.sample_at(index as isize - 3),
                    self.sample_at(index as isize - 2),
                    self.sample_at(index as isize - 1),
                    self.sample_at(index as isize),
                    fraction,
                )
            };
            let gain = if self.dsp_envelope_configured {
                i32::from(self.dsp_gain_level)
            } else {
                self.amplitude
            };
            let sample = ((i32::from(sample) * gain) >> 11) & !1;
            if flat_dsp_pipeline {
                self.dsp_sample_position = self
                    .dsp_sample_position
                    .saturating_add(u64::from(self.render_pitch_word));
                self.dsp_pitch_counter = self.dsp_sample_position as u16;
                self.brr_block_start = (self.dsp_sample_position >> 12) as usize & !15;
                self.advance_flat_brr_end_pipeline();
            }
            if self.dsp_key_on_timed {
                // The S-DSP applies the current envelope to this sample, then
                // runs the envelope generator for the following sample.
                self.advance_dsp_envelope_at_optional_counter(envelope_counter);
            }
            return sample;
        }
        self.advance_pitch_counter_without_decode();
        self.phase = self.phase.wrapping_add(self.phase_step);
        let amplitude = if self.dsp_envelope_configured {
            i32::from(self.dsp_gain_level)
        } else {
            self.amplitude
        };
        let sample = match self.timbre {
            0 => {
                if self.phase & 0x8000_0000 == 0 {
                    amplitude
                } else {
                    -amplitude
                }
            }
            1 => {
                let ramp = ((self.phase >> 20) as i32 & 0xfff) - 2048;
                ramp * amplitude / 2048
            }
            2 => {
                let tri = if self.phase & 0x8000_0000 == 0 {
                    (self.phase >> 19) as i32 & 0xfff
                } else {
                    4095 - ((self.phase >> 19) as i32 & 0xfff)
                };
                (tri - 2048) * amplitude / 2048
            }
            _ => {
                let bit = ((self.phase >> 31) ^ (self.phase >> 27) ^ (self.phase >> 23)) & 1;
                if bit == 0 {
                    amplitude / 2
                } else {
                    -amplitude / 2
                }
            }
        };
        if self.dsp_key_on_timed {
            self.advance_dsp_envelope_at_optional_counter(envelope_counter);
        }
        sample
    }

    pub(super) fn next_noise_sample_at_counter(
        &mut self,
        noise_sample: i16,
        envelope_counter: Option<u16>,
    ) -> i32 {
        if self.start_delay_samples != 0 {
            self.start_delay_samples -= 1;
            return 0;
        }
        if self.render_dsp_key_on_pipeline_sample(envelope_counter) {
            return 0;
        }
        self.advance_pitch_counter_without_decode();
        if !self.dsp_key_on_timed {
            self.advance_dsp_envelope_at_optional_counter(envelope_counter);
        }
        let gain = if self.dsp_envelope_configured {
            i32::from(self.dsp_gain_level)
        } else {
            self.amplitude
        };
        let sample = (i32::from(noise_sample) * gain) >> 11;
        if self.dsp_key_on_timed {
            self.advance_dsp_envelope_at_optional_counter(envelope_counter);
        }
        sample
    }

    pub(super) fn advance_inactive_pitch_counter(&mut self) {
        if !self.pitch_register_only {
            self.render_pitch_word = self.exact_pitch_word;
        }
        self.advance_pitch_counter_without_decode();
    }

    pub(super) fn advance_flat_brr_end_pipeline(&mut self) {
        if self.dsp_end_pipeline != 0 {
            self.dsp_end_pipeline -= 1;
            if self.dsp_end_pipeline == 0 {
                self.dsp_envelope_state = 4;
                self.dsp_gain_level = 0;
                self.dsp_hidden_gain_level = 0;
                self.active = false;
            }
            return;
        }
        let Some(terminal_block_start) = self.dsp_terminal_block_start else {
            return;
        };
        // The S-DSP decoder works twelve decoded samples ahead of the Gaussian
        // cursor. Crossing this boundary advances to the terminal BRR block;
        // its header reaches the envelope stage two output samples later.
        let decoder_boundary = terminal_block_start.saturating_sub(12);
        if (self.dsp_sample_position >> 12) as usize >= decoder_boundary {
            self.dsp_end_pipeline = 2;
        }
    }

    pub(super) fn advance_pitch_counter_without_decode(&mut self) {
        if self.dsp_pitch_configured {
            if self.checkpoint_brr_decoder.is_none() {
                self.dsp_sample_position = self
                    .dsp_sample_position
                    .saturating_add(u64::from(self.render_pitch_word));
                self.dsp_pitch_counter = self.dsp_sample_position as u16;
            } else {
                self.dsp_pitch_counter =
                    self.dsp_pitch_counter.wrapping_add(self.render_pitch_word);
            }
        }
    }

    pub(super) fn sample_at(&self, index: isize) -> i16 {
        if index < 0 || self.sample_data.is_empty() {
            return 0;
        }
        let index = index as usize;
        if index < self.sample_data.len() {
            return self.sample_data[index];
        }
        if self.sample_loops && self.sample_loop_start < self.sample_data.len() {
            let loop_len = self.sample_data.len() - self.sample_loop_start;
            return self.sample_data
                [self.sample_loop_start + (index - self.sample_loop_start) % loop_len];
        }
        0
    }

    pub(super) fn initialize_dsp_envelope(&mut self) {
        self.dsp_gain_level = 0;
        self.dsp_hidden_gain_level = 0;
        self.dsp_envelope_state = if self.dsp_adsr1 & 0x80 == 0 { 3 } else { 0 };
    }

    pub(super) fn advance_dsp_envelope_for_output_sample(&mut self) {
        if !self.dsp_envelope_configured {
            return;
        }
        self.advance_dsp_envelope_tick();
    }

    pub(super) fn advance_dsp_envelope_at_counter(&mut self, counter: u16) {
        if !self.dsp_envelope_configured {
            return;
        }
        if self.dsp_envelope_state == 4 {
            self.dsp_gain_level = self.dsp_gain_level.saturating_sub(8);
            self.dsp_hidden_gain_level = i32::from(self.dsp_gain_level);
            if self.dsp_gain_level == 0 {
                self.active = false;
            }
            return;
        }

        let use_gain = self.dsp_adsr1 & 0x80 == 0;
        let mut envelope = i32::from(self.dsp_gain_level);
        let rate_index;
        if !use_gain {
            if self.dsp_envelope_state >= 1 {
                envelope -= 1;
                envelope -= envelope >> 8;
                rate_index = if self.dsp_envelope_state == 1 {
                    usize::from(((self.dsp_adsr1 >> 3) & 0x0e) + 0x10)
                } else {
                    usize::from(self.dsp_adsr2 & 0x1f)
                };
            } else {
                rate_index = usize::from((self.dsp_adsr1 & 0x0f) * 2 + 1);
                envelope += if rate_index < 31 { 0x20 } else { 0x400 };
            }
        } else {
            let mode = self.dsp_gain >> 5;
            if mode < 4 {
                envelope = i32::from(self.dsp_gain) * 0x10;
                rate_index = 31;
            } else {
                rate_index = usize::from(self.dsp_gain & 0x1f);
                match mode {
                    4 => envelope -= 0x20,
                    5 => {
                        envelope -= 1;
                        envelope -= envelope >> 8;
                    }
                    _ => {
                        envelope += 0x20;
                        if mode > 6 && self.dsp_hidden_gain_level >= 0x600 {
                            envelope += 0x8 - 0x20;
                        }
                    }
                }
            }
        }

        if self.dsp_envelope_state == 1 && (envelope >> 8) == i32::from(self.dsp_adsr2 >> 5) {
            self.dsp_envelope_state = 2;
        }
        self.dsp_hidden_gain_level = envelope;
        if !(0..=0x7ff).contains(&envelope) {
            envelope = if envelope < 0 { 0 } else { 0x7ff };
            if self.dsp_envelope_state == 0 {
                self.dsp_envelope_state = 1;
            }
        }
        let rate = DSP_ENVELOPE_RATE_VALUES[rate_index];
        let offset = DSP_ENVELOPE_COUNTER_OFFSETS[rate_index];
        if rate != 0 && (u32::from(counter) + u32::from(offset)) % u32::from(rate) == 0 {
            self.dsp_gain_level = envelope as u16;
        }
    }

    pub(super) fn advance_dsp_envelope_tick(&mut self) {
        let use_gain = self.dsp_adsr1 & 0x80 == 0;
        let direct_gain = use_gain && self.dsp_gain & 0x80 == 0;
        if direct_gain && self.dsp_envelope_state != 4 {
            self.dsp_gain_level = u16::from(self.dsp_gain & 0x7f) * 16;
            return;
        }
        let rate_index = match self.dsp_envelope_state {
            0 => usize::from((self.dsp_adsr1 & 0x0f) * 2 + 1),
            1 => usize::from(((self.dsp_adsr1 & 0x70) >> 4) * 2 + 16),
            2 => usize::from(self.dsp_adsr2 & 0x1f),
            3 => usize::from(self.dsp_gain & 0x1f),
            _ => 0,
        };
        let rate = DSP_ENVELOPE_RATE_VALUES[rate_index];
        if self.dsp_envelope_state != 4 && rate != 0 {
            self.dsp_rate_counter = self.dsp_rate_counter.wrapping_add(1);
            if self.dsp_rate_counter < rate {
                return;
            }
            self.dsp_rate_counter = 0;
        } else if self.dsp_envelope_state != 4 {
            return;
        }
        match self.dsp_envelope_state {
            0 => {
                self.dsp_gain_level =
                    self.dsp_gain_level
                        .wrapping_add(if rate == 1 { 1024 } else { 32 });
                if self.dsp_gain_level >= 0x7e0 {
                    self.dsp_envelope_state = 1;
                }
                self.dsp_gain_level = self.dsp_gain_level.min(0x7ff);
            }
            1 => {
                self.dsp_gain_level = dsp_exp_decrease(self.dsp_gain_level);
                let sustain = (u16::from(self.dsp_adsr2 >> 5) + 1) * 0x100;
                if self.dsp_gain_level < sustain {
                    self.dsp_envelope_state = 2;
                }
            }
            2 => self.dsp_gain_level = dsp_exp_decrease(self.dsp_gain_level),
            3 => match (self.dsp_gain >> 5) & 3 {
                0 => self.dsp_gain_level = self.dsp_gain_level.saturating_sub(32),
                1 => self.dsp_gain_level = dsp_exp_decrease(self.dsp_gain_level),
                2 => self.dsp_gain_level = (self.dsp_gain_level + 32).min(0x7ff),
                _ => {
                    self.dsp_gain_level = (self.dsp_gain_level
                        + if self.dsp_gain_level < 0x600 { 32 } else { 8 })
                    .min(0x7ff);
                }
            },
            _ => {
                self.dsp_gain_level = self.dsp_gain_level.saturating_sub(8);
                if self.dsp_gain_level == 0 {
                    self.active = false;
                }
            }
        }
    }
}

pub(super) const DSP_ENVELOPE_RATE_VALUES: [u16; 32] = [
    0, 2048, 1536, 1280, 1024, 768, 640, 512, 384, 320, 256, 192, 160, 128, 96, 80, 64, 48, 40, 32,
    24, 20, 16, 12, 10, 8, 6, 5, 4, 3, 2, 1,
];

const DSP_ENVELOPE_COUNTER_OFFSETS: [u16; 32] = [
    1, 0, 1040, 536, 0, 1040, 536, 0, 1040, 536, 0, 1040, 536, 0, 1040, 536, 0, 1040, 536, 0, 1040,
    536, 0, 1040, 536, 0, 1040, 536, 0, 1040, 0, 0,
];

pub(super) fn dsp_exp_decrease(gain: u16) -> u16 {
    let step = (((i32::from(gain) - 1) >> 8) + 1) as u16;
    gain.saturating_sub(step)
}
