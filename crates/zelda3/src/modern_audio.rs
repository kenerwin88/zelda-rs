use crate::game_output::{
    AudioEventFrame, AudioEventKind, AudioSampleStats, EchoParameterKind, MusicControlState,
    VoiceParameterKind,
};

const MODERN_AUDIO_VOICES: usize = 8;
const DEFAULT_FRAME_RATE: usize = 60;
const DSP_SAMPLES_PER_FRAME: usize = 534;

const fn default_echo_mix() -> i8 {
    0
}

const fn default_echo_feedback() -> i8 {
    64
}

const fn default_master_volume() -> i8 {
    96
}

const fn default_music_volume() -> u8 {
    96
}

const fn default_noise_sample() -> i16 {
    -0x4000
}

#[derive(Clone, Debug, Default)]
struct DebugVoiceSamples([Vec<i16>; MODERN_AUDIO_VOICES]);

impl PartialEq for DebugVoiceSamples {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl Eq for DebugVoiceSamples {}

#[derive(Clone, Debug, Default)]
struct DebugMixSamples(Vec<[i32; 4]>);

impl PartialEq for DebugMixSamples {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl Eq for DebugMixSamples {}

#[derive(Clone, Debug, Default)]
struct DebugVoicePositions([Vec<u64>; MODERN_AUDIO_VOICES]);

impl PartialEq for DebugVoicePositions {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl Eq for DebugVoicePositions {}

#[derive(Clone, Debug, Default)]
struct DebugVoicePitchWords([Vec<u16>; MODERN_AUDIO_VOICES]);

impl PartialEq for DebugVoicePitchWords {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl Eq for DebugVoicePitchWords {}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct EchoRamRegion {
    start: usize,
    left: Vec<i16>,
    right: Vec<i16>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct PendingDspKeyOn {
    pitch: u8,
    instrument: u8,
    volume: u8,
    #[serde(default)]
    write_phase: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ModernAudioFrameStats {
    pub samples_per_channel: usize,
    pub channels: usize,
    pub understood_events: u32,
    pub ignored_events: u32,
    pub triggered_voices: u32,
    pub active_voices: u32,
    pub peak: i16,
    pub checksum: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ModernAudioEngine {
    voices: [ModernVoice; MODERN_AUDIO_VOICES],
    last_music: MusicControlState,
    last_ports: [u8; 4],
    /// Canonical instrument/echo context selected by the game state.
    #[serde(skip, default)]
    sample_bank_id: u8,
    #[serde(default)]
    sample_bank_generation: u32,
    #[serde(default)]
    echo_left: Vec<i16>,
    #[serde(default)]
    echo_right: Vec<i16>,
    #[serde(default = "default_echo_mix")]
    echo_mix_left: i8,
    #[serde(default = "default_echo_mix")]
    echo_mix_right: i8,
    #[serde(default = "default_echo_feedback")]
    echo_feedback: i8,
    #[serde(default = "default_master_volume")]
    master_volume_left: i8,
    #[serde(default = "default_master_volume")]
    master_volume_right: i8,
    #[serde(default = "default_music_volume")]
    music_volume: u8,
    #[serde(default)]
    fir_coefficients: [i8; 8],
    #[serde(default)]
    echo_delay_samples: u16,
    /// EDL register value waiting for phase 29 at echo offset zero.
    #[serde(default)]
    echo_delay_register_samples: u16,
    #[serde(default)]
    dsp_flags: u8,
    #[serde(default)]
    pitch_modulation_mask: u8,
    #[serde(default)]
    noise_enable_mask: u8,
    #[serde(default)]
    fir_history_left: [i16; 8],
    #[serde(default)]
    fir_history_right: [i16; 8],
    #[serde(default)]
    fir_history_index: u8,
    #[serde(default)]
    echo_ring_index: usize,
    #[serde(default)]
    echo_remaining_samples: u16,
    #[serde(default)]
    echo_start_page: u8,
    #[serde(default)]
    echo_ram_initialized: bool,
    #[serde(default)]
    echo_preserved_regions: Vec<EchoRamRegion>,
    #[serde(default = "default_noise_sample")]
    noise_sample: i16,
    #[serde(default)]
    noise_counter: u16,
    #[serde(default)]
    dsp_global_counter: u16,
    #[serde(default)]
    dsp_rendered_samples: u64,
    /// Final S-DSP mix waiting in the one-sample DAC/output staging register.
    #[serde(default)]
    dsp_output_left: i16,
    #[serde(default)]
    dsp_output_right: i16,
    /// Inputs retained for a final-output register write that lands after the
    /// internal mix but before this staged sample reaches the DAC.
    #[serde(default)]
    dsp_output_raw_main_left: i16,
    #[serde(default)]
    dsp_output_raw_main_right: i16,
    #[serde(default)]
    dsp_output_filtered_left: i16,
    #[serde(default)]
    dsp_output_filtered_right: i16,
    /// Voice mix accumulated for the in-flight DSP cycle's echo write.
    #[serde(default)]
    dsp_output_echo_input_left: i16,
    #[serde(default)]
    dsp_output_echo_input_right: i16,
    /// S-DSP polls KON after every other output sample.
    #[serde(default)]
    dsp_even_cycle: bool,
    /// KOFF writes remain pending until the same every-other-sample register
    /// poll used by the hardware voice pipeline.
    #[serde(default)]
    pending_dsp_key_off_mask: u8,
    #[serde(default)]
    pending_dsp_key_off_delays: [u8; MODERN_AUDIO_VOICES],
    #[serde(default)]
    checkpoint_sample_prefix: Vec<i16>,
    #[serde(default)]
    checkpoint_sample_offset: u16,
    last_stats: ModernAudioFrameStats,
    #[serde(skip, default)]
    debug_voice_samples: DebugVoiceSamples,
    #[serde(skip, default)]
    debug_voice_gains: DebugVoiceSamples,
    #[serde(skip, default)]
    debug_mix_samples: DebugMixSamples,
    #[serde(skip, default)]
    debug_voice_positions: DebugVoicePositions,
    #[serde(skip, default)]
    debug_voice_pitch_words: DebugVoicePitchWords,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct ModernVoiceDebugState {
    pub active: bool,
    pub volume_left: i8,
    pub volume_right: i8,
    pub echo_send: bool,
    pub pitch: u16,
    pub pitch_counter: u16,
    pub dsp_sample_position: u64,
    pub gain: u16,
    pub envelope_state: u8,
    pub envelope_rate_counter: u16,
    pub adsr1: u8,
    pub adsr2: u8,
    pub gain_config: u8,
    pub sample_out: i16,
    pub sample_backed: bool,
    pub sample_length: usize,
    pub sample_loops: bool,
    pub sample_loop_start: usize,
    pub brr_block_start: usize,
}

impl Default for ModernAudioEngine {
    fn default() -> Self {
        Self {
            voices: std::array::from_fn(|_| ModernVoice::default()),
            last_music: MusicControlState::default(),
            last_ports: [0; 4],
            sample_bank_id: 0,
            sample_bank_generation: 0,
            echo_left: Vec::new(),
            echo_right: Vec::new(),
            echo_mix_left: default_echo_mix(),
            echo_mix_right: default_echo_mix(),
            echo_feedback: default_echo_feedback(),
            master_volume_left: default_master_volume(),
            master_volume_right: default_master_volume(),
            music_volume: default_music_volume(),
            fir_coefficients: [0; 8],
            // Hardware EDL starts at zero. Represent its zero-byte ring as a
            // one-sample sentinel so the cursor remains pinned at zero.
            echo_delay_samples: 1,
            echo_delay_register_samples: 1,
            dsp_flags: 0x20,
            pitch_modulation_mask: 0,
            noise_enable_mask: 0,
            fir_history_left: [0; 8],
            fir_history_right: [0; 8],
            fir_history_index: 0,
            echo_ring_index: 0,
            echo_remaining_samples: 1,
            echo_start_page: 0xc8,
            echo_ram_initialized: false,
            echo_preserved_regions: Vec::new(),
            noise_sample: default_noise_sample(),
            noise_counter: 0,
            dsp_global_counter: 0,
            dsp_rendered_samples: 0,
            dsp_output_left: 0,
            dsp_output_right: 0,
            dsp_output_raw_main_left: 0,
            dsp_output_raw_main_right: 0,
            dsp_output_filtered_left: 0,
            dsp_output_filtered_right: 0,
            dsp_output_echo_input_left: 0,
            dsp_output_echo_input_right: 0,
            dsp_even_cycle: false,
            pending_dsp_key_off_mask: 0,
            pending_dsp_key_off_delays: [0; MODERN_AUDIO_VOICES],
            checkpoint_sample_prefix: Vec::new(),
            checkpoint_sample_offset: 0,
            last_stats: ModernAudioFrameStats::default(),
            debug_voice_samples: DebugVoiceSamples::default(),
            debug_voice_gains: DebugVoiceSamples::default(),
            debug_mix_samples: DebugMixSamples::default(),
            debug_voice_positions: DebugVoicePositions::default(),
            debug_voice_pitch_words: DebugVoicePitchWords::default(),
        }
    }
}

impl ModernAudioEngine {
    pub fn select_sample_bank(&mut self, bank_id: u8) {
        // Validate eagerly so a corrupt route cannot fail much later in mixing.
        let _ = crate::modern_sample_bank::bank_name(bank_id);
        if self.sample_bank_id != bank_id {
            self.sample_bank_id = bank_id;
            self.echo_ram_initialized = false;
        }
    }

    /// Publish a completed SPC upload without replacing DSP-owned echo state.
    ///
    /// The song-bank stream changes instrument data in shared APU RAM while
    /// the S-DSP continues advancing its echo cursor and FIR history. Those
    /// live values belong to the renderer, so completing the host transfer
    /// changes the BRR bank identity but must not re-seed the echo ring.
    pub fn complete_sample_bank_upload(&mut self, bank_id: u8, generation: u32) {
        // Validate eagerly so a corrupt upload cannot fail later in mixing.
        let _ = crate::modern_sample_bank::bank_name(bank_id);
        self.sample_bank_id = bank_id;
        self.sample_bank_generation = generation;
    }

    pub fn sample_bank_id(&self) -> u8 {
        self.sample_bank_id
    }
    pub fn seed_dsp_checkpoint_state(&mut self, sample_ram: &[u8], dsp: &[u8]) {
        if dsp.len() < 3022 {
            return;
        }
        self.checkpoint_sample_offset =
            u16::from_le_bytes([dsp[3020], dsp[3021]]).min(DSP_SAMPLES_PER_FRAME as u16);
        let prefix_samples = usize::from(self.checkpoint_sample_offset) * 2;
        self.checkpoint_sample_prefix = (0..prefix_samples)
            .map(|index| {
                let offset = 884 + index * 2;
                i16::from_le_bytes([dsp[offset], dsp[offset + 1]])
            })
            .collect();
        self.master_volume_left = dsp[821] as i8;
        self.dsp_even_cycle = dsp[818] != 0;
        self.master_volume_right = dsp[822] as i8;
        self.echo_mix_left = dsp[831] as i8;
        self.echo_mix_right = dsp[832] as i8;
        self.echo_feedback = dsp[833] as i8;
        self.dsp_flags = dsp[0x6c];
        self.pitch_modulation_mask = dsp[0x2d];
        self.noise_enable_mask = dsp[0x3d];
        self.echo_start_page = dsp[0x6d];
        self.echo_delay_samples = u16::from(dsp[0x7d] & 0x0f).saturating_mul(512).max(1);
        self.fir_coefficients = std::array::from_fn(|index| dsp[843 + index] as i8);

        for voice_index in 0..MODERN_AUDIO_VOICES {
            let base = 0x80 + voice_index * 86;
            let word = |offset| u16::from_le_bytes([dsp[base + offset], dsp[base + offset + 1]]);
            let source = dsp[base + 44];
            let voice = &mut self.voices[voice_index];
            voice.exact_pitch_word = word(0);
            voice.render_pitch_word = word(0);
            voice.dsp_pitch_configured = true;
            voice.pitch_register_only = false;
            voice.dsp_pitch_counter = word(2);
            voice.dsp_adsr1 = dsp[voice_index * 0x10 + 5];
            voice.dsp_adsr2 = dsp[voice_index * 0x10 + 6];
            voice.dsp_gain = dsp[voice_index * 0x10 + 7];
            voice.dsp_envelope_configured = true;
            voice.dsp_rate_counter = word(64);
            voice.dsp_envelope_state = dsp[base + 66];
            voice.dsp_gain_level = word(76);
            voice.volume_left = dsp[base + 82] as i8;
            voice.volume_right = dsp[base + 83] as i8;
            voice.stereo_volume_configured = true;
            voice.echo_send = dsp[base + 84] != 0;
            voice.noise_enabled = self.noise_enable_mask & (1 << voice_index) != 0;
            voice.last_output_sample = word(80) as i16;
            voice.active = voice.dsp_envelope_state != 4 || voice.dsp_gain_level != 0;
            voice.start_delay_samples = 0;
            voice.pitch_slide_frames = 0;

            if let Some(sample) = decode_brr_sample(sample_ram, source) {
                let classic_window: [i16; 19] = std::array::from_fn(|index| {
                    let offset = base + 6 + index * 2;
                    i16::from_le_bytes([dsp[offset], dsp[offset + 1]])
                });
                let decode_offset = usize::from(word(46));
                let matched_block_start = sample
                    .pcm
                    .chunks_exact(16)
                    .enumerate()
                    .rev()
                    .find(|(index, block)| {
                        let start = *index * 16;
                        **block == classic_window[3..]
                            && start >= 3
                            && sample.pcm[start - 3..start + 16] == classic_window
                            && (sample.block_addresses[*index].wrapping_add(9) & 0xffff)
                                == decode_offset
                    })
                    .or_else(|| {
                        sample
                            .pcm
                            .chunks_exact(16)
                            .enumerate()
                            .rev()
                            .find(|(index, block)| {
                                let start = *index * 16;
                                **block == classic_window[3..]
                                    && start >= 3
                                    && sample.pcm[start - 3..start + 16] == classic_window
                            })
                    })
                    .map(|(index, _)| index * 16);
                let (sample, block_start, checkpoint_decoder) =
                    if let Some(block_start) = matched_block_start {
                        (sample, block_start, None)
                    } else {
                        let previous_flags = dsp[base + 48];
                        let old = word(50) as i16;
                        let older = word(52) as i16;
                        decode_brr_checkpoint_continuation(
                            sample_ram,
                            source,
                            decode_offset,
                            previous_flags,
                            old,
                            older,
                            classic_window,
                        )
                        .map_or((sample, 0, None), |(continuation, decoder)| {
                            (continuation, 3, Some(decoder))
                        })
                    };
                if crate::debug_env::var_os!("ZELDA3_AUDIO_CHECKPOINT_DEBUG").is_some() {
                    eprintln!(
                        "modern checkpoint voice={voice_index} source={source} decode_offset={decode_offset:04x} block_start={block_start} block_address={:04x}",
                        sample.block_addresses[block_start / 16]
                    );
                }
                voice.sample_data = sample.pcm;
                voice.sample_loop_start = sample.loop_start;
                voice.sample_loops = sample.loops;
                voice.dsp_terminal_block_start = sample.terminal_block_start;
                voice.dsp_end_pipeline = 0;
                voice.sample_backed = true;
                voice.brr_block_start = block_start;
                voice.brr_started = true;
                voice.checkpoint_brr_decoder = checkpoint_decoder;
                voice.sample_position = (block_start as u64) << 32;
                voice.sample_step = sample_step_for_pitch_word(voice.exact_pitch_word, 32_000);
            } else {
                voice.sample_data.clear();
                voice.sample_backed = false;
                voice.brr_block_start = 0;
                voice.brr_started = false;
                voice.checkpoint_brr_decoder = None;
            }
        }
    }

    /// Notify the renderer that the SPC address space backing samples and echo
    /// has been replaced or modified by a song-bank upload.
    ///
    /// Zelda's uploads can overlap the active echo window. The hardware DSP
    /// reads those bytes on its next echo pass, so the modern cache must be
    /// rebuilt from the updated RAM before rendering again.
    pub fn sample_ram_changed(&mut self) {
        self.echo_ram_initialized = false;
    }

    pub fn render_frame(
        &mut self,
        frame: &AudioEventFrame,
        audio_buffer: &mut [i16],
        samples: i32,
        channels: i32,
    ) -> ModernAudioFrameStats {
        self.render_frame_with_sample_ram(frame, audio_buffer, samples, channels, None)
    }

    pub fn render_frame_with_sample_ram(
        &mut self,
        frame: &AudioEventFrame,
        audio_buffer: &mut [i16],
        samples: i32,
        channels: i32,
        sample_ram: Option<&[u8]>,
    ) -> ModernAudioFrameStats {
        let samples_per_channel = samples.max(0) as usize;
        let channels = channels.max(0) as usize;
        let count = samples_per_channel.saturating_mul(channels);
        for value in audio_buffer.iter_mut().take(count) {
            *value = 0;
        }

        let mut stats = ModernAudioFrameStats {
            samples_per_channel,
            channels,
            ..ModernAudioFrameStats::default()
        };
        let mut deferred_globals = Vec::new();
        let mut deferred_music_volumes = Vec::new();
        let mut deferred_voice_events = Vec::new();
        let has_modern_intent = frame.events.iter().any(|event| {
            matches!(
                event.kind,
                AudioEventKind::PlayMusic { .. }
                    | AudioEventKind::StopMusic
                    | AudioEventKind::PlaySfx { .. }
                    | AudioEventKind::SetTempo { .. }
                    | AudioEventKind::SetMusicVolume { .. }
                    | AudioEventKind::SetNoteOrigin { .. }
                    | AudioEventKind::SetPitchWord { .. }
                    | AudioEventKind::SetStereoVolume { .. }
                    | AudioEventKind::SetDspEnvelope { .. }
                    | AudioEventKind::NoteOn { .. }
                    | AudioEventKind::DspKeyOn { .. }
                    | AudioEventKind::DspKeyOff { .. }
                    | AudioEventKind::KeyOnVoice { .. }
                    | AudioEventKind::NoteOff { .. }
                    | AudioEventKind::SetDuration { .. }
                    | AudioEventKind::PitchSlide { .. }
                    | AudioEventKind::SetNoise { .. }
                    | AudioEventKind::SetPan { .. }
                    | AudioEventKind::SetEchoSend { .. }
                    | AudioEventKind::SetEnvelope { .. }
            )
        });

        for event in &frame.events {
            if event.sample_offset > 0 && is_deferred_voice_event(&event.kind) {
                let mut deferred = event.clone();
                let retrigger_shift = deferred_event_voice(&event.kind)
                    .and_then(|voice| {
                        let state = self.voices.get(voice)?;
                        Some(deferred_retrigger_shift(
                            frame,
                            event,
                            state.key_on_count,
                            state.active,
                            state.note_origin,
                        ))
                    })
                    .unwrap_or(0);
                let retriggered_note_off = matches!(event.kind, AudioEventKind::NoteOff { .. })
                    && deferred_event_voice(&event.kind).is_some_and(|voice| {
                        self.voices
                            .get(voice)
                            .is_some_and(|voice| voice.key_on_count > 1)
                    });
                deferred.sample_offset = deferred_voice_sample_offset_with_bank_generation(
                    event,
                    retrigger_shift,
                    retriggered_note_off,
                    self.dsp_global_counter,
                    self.sample_bank_generation,
                );
                deferred_voice_events.push(deferred);
                stats.understood_events += 1;
                if matches!(
                    event.kind,
                    AudioEventKind::NoteOn { .. }
                        | AudioEventKind::DspKeyOn { .. }
                        | AudioEventKind::KeyOnVoice { .. }
                ) {
                    stats.triggered_voices += 1;
                }
                continue;
            }
            match &event.kind {
                AudioEventKind::MusicState(music) => {
                    stats.understood_events += 1;
                    if !frame.sequenced && !has_modern_intent {
                        self.handle_music_state(*music, &mut stats);
                    }
                }
                AudioEventKind::SampleBankState {
                    bank_id,
                    generation,
                } => {
                    stats.understood_events += 1;
                    if *generation != self.sample_bank_generation {
                        self.sample_bank_generation = *generation;
                        let echo_ram_initialized = self.echo_ram_initialized;
                        self.select_sample_bank(*bank_id);
                        if sample_ram.is_some() {
                            // The exact bridge owns a live echo ring already
                            // synchronized with SPC RAM. A bank selection must
                            // not replace that runtime state with a catalog seed.
                            self.echo_ram_initialized = echo_ram_initialized;
                        }
                        self.echo_mix_left = 0;
                        self.echo_mix_right = 0;
                        for voice in &mut self.voices {
                            voice.begin_release();
                        }
                    }
                }
                AudioEventKind::ApuPorts {
                    input,
                    write,
                    pending,
                    ..
                } => {
                    stats.understood_events += 1;
                    if !frame.sequenced && !has_modern_intent {
                        self.handle_ports(*input, *write, *pending, &mut stats);
                    }
                }
                AudioEventKind::PlayMusic { .. }
                | AudioEventKind::PlaySfx { .. }
                | AudioEventKind::SetTempo { .. } => {
                    stats.understood_events += 1;
                }
                AudioEventKind::SetMusicVolume { value } => {
                    stats.understood_events += 1;
                    if event.sample_offset > 0 {
                        deferred_music_volumes.push((event.sample_offset as usize, *value));
                    } else {
                        self.music_volume = *value;
                    }
                }
                AudioEventKind::StopMusic => {
                    stats.understood_events += 1;
                    if !frame.sequenced {
                        for voice in &mut self.voices {
                            voice.begin_release();
                        }
                    }
                }
                AudioEventKind::SetNoteOrigin { voice, origin } => {
                    stats.understood_events += 1;
                    if let Some(voice) = self.voices.get_mut(*voice as usize) {
                        voice.note_origin = Some(*origin);
                    }
                }
                AudioEventKind::SetPitchWord { voice, pitch_word } => {
                    stats.understood_events += 1;
                    if let Some(voice) = self.voices.get_mut(*voice as usize) {
                        voice.exact_pitch_word = *pitch_word;
                        voice.dsp_pitch_configured = true;
                        voice.pitch_register_only = false;
                    }
                }
                AudioEventKind::SetPitchRegisterWord { voice, pitch_word } => {
                    stats.understood_events += 1;
                    if let Some(voice) = self.voices.get_mut(*voice as usize) {
                        voice.exact_pitch_word = *pitch_word;
                        voice.dsp_pitch_configured = true;
                        voice.pitch_register_only = true;
                    }
                }
                AudioEventKind::SetStereoVolume { voice, left, right } => {
                    stats.understood_events += 1;
                    if let Some(voice) = self.voices.get_mut(*voice as usize) {
                        voice.volume_left = *left;
                        voice.volume_right = *right;
                        voice.stereo_volume_configured = true;
                    }
                }
                AudioEventKind::SetDspEnvelope {
                    voice,
                    adsr1,
                    adsr2,
                    gain,
                } => {
                    stats.understood_events += 1;
                    if let Some(voice) = self.voices.get_mut(*voice as usize) {
                        voice.dsp_adsr1 = *adsr1;
                        voice.dsp_adsr2 = *adsr2;
                        voice.dsp_gain = *gain;
                        voice.dsp_envelope_configured = true;
                        voice.exact_parameters_pending = true;
                    }
                }
                AudioEventKind::SetEnvelopeRateCounter {
                    voice,
                    rate_counter,
                } => {
                    stats.understood_events += 1;
                    if let Some(voice) = self.voices.get_mut(*voice as usize) {
                        voice.dsp_rate_counter = *rate_counter;
                    }
                }
                AudioEventKind::NoteOn {
                    voice,
                    pitch,
                    instrument,
                    volume,
                } => {
                    stats.understood_events += 1;
                    self.trigger_voice_with_params(*voice as usize, *pitch, *instrument, *volume);
                    if let Some(voice) = self.voices.get_mut(*voice as usize) {
                        voice.start_delay_samples = event.sample_offset.max(0) as usize;
                    }
                    self.load_voice_sample(*voice as usize, *instrument, *pitch, sample_ram);
                    stats.triggered_voices += 1;
                }
                AudioEventKind::DspKeyOn {
                    voice,
                    pitch,
                    instrument,
                    volume,
                } => {
                    stats.understood_events += 1;
                    self.schedule_dsp_key_on(
                        *voice as usize,
                        *pitch,
                        *instrument,
                        *volume,
                        event.timer_cycles,
                    );
                    stats.triggered_voices += 1;
                }
                AudioEventKind::DspKeyOff { voice } => {
                    stats.understood_events += 1;
                    self.schedule_dsp_key_off(*voice as usize, event.timer_cycles);
                }
                AudioEventKind::RetriggerVoice { voice } => {
                    stats.understood_events += 1;
                    self.retrigger_voice(*voice as usize);
                    if let Some(voice) = self.voices.get_mut(*voice as usize) {
                        voice.start_delay_samples = event.sample_offset.max(0) as usize;
                    }
                    stats.triggered_voices += 1;
                }
                AudioEventKind::KeyOnVoice {
                    voice,
                    source,
                    adsr1,
                    adsr2,
                    gain,
                    volume_left,
                    volume_right,
                    rate_counter,
                } => {
                    stats.understood_events += 1;
                    self.key_on_voice(
                        *voice as usize,
                        *source,
                        *adsr1,
                        *adsr2,
                        *gain,
                        *volume_left,
                        *volume_right,
                        *rate_counter,
                        sample_ram,
                    );
                    if let Some(voice) = self.voices.get_mut(*voice as usize) {
                        voice.start_delay_samples = event.sample_offset.max(0) as usize;
                    }
                    stats.triggered_voices += 1;
                }
                AudioEventKind::NoteOff { voice } => {
                    stats.understood_events += 1;
                    if let Some(voice) = self.voices.get_mut(*voice as usize) {
                        voice.begin_release();
                    }
                }
                AudioEventKind::SetEnvelope {
                    attack,
                    voice,
                    decay,
                    sustain,
                    release,
                } => {
                    stats.understood_events += 1;
                    if let Some(voice) = self.voices.get_mut(*voice as usize) {
                        voice.envelope_configured = true;
                        voice.envelope_attack_frames = *attack;
                        voice.envelope_decay_frames = *decay;
                        voice.envelope_sustain = (*sustain).min(15);
                        voice.envelope_release_frames = *release;
                    }
                }
                AudioEventKind::SetDuration { voice, frames } => {
                    stats.understood_events += 1;
                    if let Some(voice) = self.voices.get_mut(*voice as usize) {
                        voice.remaining_frames = *frames;
                    }
                }
                AudioEventKind::PitchSlide {
                    voice,
                    target_pitch,
                    frames,
                } => {
                    stats.understood_events += 1;
                    if let Some(voice) = self.voices.get_mut(*voice as usize) {
                        let target = phase_step_for_code(*target_pitch);
                        if *frames == 0 {
                            voice.base_phase_step = target;
                            voice.phase_step = target;
                            voice.pitch_slide_frames = 0;
                        } else {
                            voice.pitch_slide_target = target;
                            voice.pitch_slide_frames = *frames;
                        }
                    }
                }
                AudioEventKind::SetNoise { voice, enabled } => {
                    stats.understood_events += 1;
                    if let Some(voice) = self.voices.get_mut(*voice as usize) {
                        voice.noise_enabled = *enabled;
                        voice.timbre = if *enabled {
                            3
                        } else {
                            voice.instrument_timbre % 3
                        };
                    }
                }
                AudioEventKind::SetPan { voice, pan } => {
                    stats.understood_events += 1;
                    if let Some(voice) = self.voices.get_mut(*voice as usize) {
                        voice.pan = *pan;
                    }
                }
                AudioEventKind::SetEchoSend { voice, enabled } => {
                    stats.understood_events += 1;
                    if let Some(voice) = self.voices.get_mut(*voice as usize) {
                        voice.echo_send = *enabled;
                    }
                }
                AudioEventKind::VoiceKeyOn { mask } => {
                    stats.understood_events += 1;
                    for voice in 0..MODERN_AUDIO_VOICES {
                        if mask & (1 << voice) != 0 {
                            self.schedule_staged_dsp_key_on(voice, event.timer_cycles);
                            stats.triggered_voices += 1;
                        }
                    }
                }
                AudioEventKind::VoiceKeyOff { mask } => {
                    stats.understood_events += 1;
                    for voice in 0..MODERN_AUDIO_VOICES {
                        if mask & (1 << voice) != 0 {
                            self.schedule_dsp_key_off(voice, event.timer_cycles);
                        }
                    }
                }
                AudioEventKind::VoiceParameter {
                    voice,
                    parameter,
                    value,
                } => {
                    stats.understood_events += 1;
                    let application_offset = deferred_voice_sample_offset_with_bank_generation(
                        event,
                        0,
                        false,
                        self.dsp_global_counter,
                        self.sample_bank_generation,
                    );
                    if application_offset < 0 {
                        self.handle_backdated_voice_parameter(*voice, *parameter, *value);
                    } else if application_offset > 0 {
                        let mut deferred = event.clone();
                        deferred.sample_offset = application_offset;
                        deferred_voice_events.push(deferred);
                    } else {
                        self.handle_voice_parameter(*voice, *parameter, *value);
                    }
                }
                AudioEventKind::EchoParameter { parameter, value } => {
                    let register = match parameter {
                        EchoParameterKind::VolumeLeft => 0x2c,
                        EchoParameterKind::VolumeRight => 0x3c,
                        EchoParameterKind::Feedback => 0x0d,
                        EchoParameterKind::EnableMask => 0x4d,
                        EchoParameterKind::Fir(index) => (index << 4) | 0x0f,
                        EchoParameterKind::Delay => 0x7d,
                        EchoParameterKind::StartAddress => 0x6d,
                    };
                    let application_offset = dsp_global_application_sample_offset(event, register);
                    if application_offset < 0 {
                        if self.handle_backdated_output_parameter(register, *value) {
                            stats.understood_events += 1;
                        } else {
                            stats.ignored_events += 1;
                        }
                    } else if application_offset > 0 {
                        deferred_globals.push((application_offset as usize, register, *value));
                        stats.understood_events += 1;
                    } else if self.handle_global_parameter(register, *value) {
                        stats.understood_events += 1;
                    } else {
                        stats.ignored_events += 1;
                    }
                }
                AudioEventKind::ResetEchoVolume { restore_offset } => {
                    stats.understood_events += 1;
                    let restore_left = self.echo_mix_left as u8;
                    let restore_right = self.echo_mix_right as u8;
                    self.echo_mix_left = 0;
                    self.echo_mix_right = 0;
                    deferred_globals.push((usize::from(*restore_offset), 0x2c, restore_left));
                    deferred_globals.push((usize::from(*restore_offset), 0x3c, restore_right));
                }
                AudioEventKind::GlobalParameter { register, value } => {
                    let application_offset = dsp_global_application_sample_offset(event, *register);
                    if application_offset < 0 {
                        if self.handle_backdated_output_parameter(*register, *value) {
                            stats.understood_events += 1;
                        } else {
                            stats.ignored_events += 1;
                        }
                    } else if application_offset > 0 {
                        deferred_globals.push((application_offset as usize, *register, *value));
                        stats.understood_events += 1;
                    } else if self.handle_global_parameter(*register, *value) {
                        stats.understood_events += 1;
                    } else {
                        stats.ignored_events += 1;
                    }
                }
                AudioEventKind::UnresolvedDspWrite { .. } => {
                    stats.ignored_events += 1;
                }
            }
        }

        self.advance_envelopes();
        deferred_globals.sort_unstable_by_key(|event| event.0);
        deferred_music_volumes.sort_unstable_by_key(|event| event.0);
        deferred_voice_events.sort_by_key(|event| event.sample_offset);
        if samples_per_channel != 0 && channels != 0 {
            // Uploads change echo RAM contents, not the DSP's live cursor or
            // FIR phase. Rebuild the cached ring without resetting that state.
            self.resize_echo_ring_from_ram(sample_ram);
            let native_samples = if (400..=DSP_SAMPLES_PER_FRAME).contains(&samples_per_channel) {
                samples_per_channel
            } else {
                DSP_SAMPLES_PER_FRAME
            };
            let mut native_audio = vec![0i16; native_samples.saturating_mul(channels)];
            let sample_start = if channels == 2 {
                let prefix_len = self.checkpoint_sample_prefix.len().min(native_audio.len());
                native_audio[..prefix_len]
                    .copy_from_slice(&self.checkpoint_sample_prefix[..prefix_len]);
                usize::from(self.checkpoint_sample_offset).min(native_samples)
            } else {
                0
            };
            self.mix(
                &mut native_audio,
                sample_start,
                native_samples,
                channels,
                &deferred_globals,
                &deferred_music_volumes,
                &deferred_voice_events,
                sample_ram,
            );
            self.checkpoint_sample_prefix.clear();
            self.checkpoint_sample_offset = 0;
            if native_samples == samples_per_channel {
                audio_buffer[..count].copy_from_slice(&native_audio[..count]);
            } else {
                resample_nearest(
                    &native_audio,
                    audio_buffer,
                    native_samples,
                    samples_per_channel,
                    channels,
                );
            }
        }
        self.advance_pitch_slides();
        self.advance_voice_durations();
        stats.active_voices = self.voices.iter().filter(|voice| voice.active).count() as u32;

        let sample_stats = AudioSampleStats::from_interleaved(&audio_buffer[..count], channels);
        stats.peak = sample_stats.peak;
        stats.checksum = sample_stats.checksum;
        self.last_stats = stats;
        stats
    }

    pub fn last_stats(&self) -> ModernAudioFrameStats {
        self.last_stats
    }

    pub fn voice_debug_states(&self) -> [ModernVoiceDebugState; MODERN_AUDIO_VOICES] {
        std::array::from_fn(|voice| {
            let voice = &self.voices[voice];
            ModernVoiceDebugState {
                active: voice.active,
                volume_left: voice.volume_left,
                volume_right: voice.volume_right,
                echo_send: voice.echo_send,
                pitch: voice.exact_pitch_word,
                pitch_counter: voice.dsp_pitch_counter,
                dsp_sample_position: voice.dsp_sample_position,
                gain: voice.dsp_gain_level,
                envelope_state: voice.dsp_envelope_state,
                envelope_rate_counter: voice.dsp_rate_counter,
                adsr1: voice.dsp_adsr1,
                adsr2: voice.dsp_adsr2,
                gain_config: voice.dsp_gain,
                sample_out: voice.last_output_sample,
                sample_backed: voice.sample_backed,
                sample_length: voice.sample_data.len(),
                sample_loops: voice.sample_loops,
                sample_loop_start: voice.sample_loop_start,
                brr_block_start: voice.brr_block_start,
            }
        })
    }

    pub fn echo_debug_state(&self) -> (usize, u8, u16) {
        (
            self.echo_ring_index,
            self.fir_history_index,
            self.echo_remaining_samples,
        )
    }

    pub fn echo_debug_config(&self) -> (u8, u16, bool) {
        (
            self.echo_start_page,
            self.echo_delay_samples,
            self.echo_ram_initialized,
        )
    }

    pub fn echo_debug_value(&self) -> (i16, i16) {
        (
            self.echo_left
                .get(self.echo_ring_index)
                .copied()
                .unwrap_or(0),
            self.echo_right
                .get(self.echo_ring_index)
                .copied()
                .unwrap_or(0),
        )
    }

    pub fn echo_debug_ring(&self) -> (&[i16], &[i16]) {
        (&self.echo_left, &self.echo_right)
    }

    pub fn echo_debug_fir_history(&self) -> (&[i16; 8], &[i16; 8]) {
        (&self.fir_history_left, &self.fir_history_right)
    }

    pub fn global_debug_state(&self) -> (i8, i8, i8, i8, i8, u8, u8, u8, [i8; 8]) {
        (
            self.master_volume_left,
            self.master_volume_right,
            self.echo_mix_left,
            self.echo_mix_right,
            self.echo_feedback,
            self.dsp_flags,
            self.pitch_modulation_mask,
            self.noise_enable_mask,
            self.fir_coefficients,
        )
    }

    pub fn debug_voice_samples(&self) -> &[Vec<i16>; MODERN_AUDIO_VOICES] {
        &self.debug_voice_samples.0
    }

    pub fn debug_voice_gains(&self) -> &[Vec<i16>; MODERN_AUDIO_VOICES] {
        &self.debug_voice_gains.0
    }

    pub fn debug_mix_samples(&self) -> &[[i32; 4]] {
        &self.debug_mix_samples.0
    }

    pub fn debug_staged_output_components(&self) -> [i16; 6] {
        [
            self.dsp_output_left,
            self.dsp_output_right,
            self.dsp_output_raw_main_left,
            self.dsp_output_raw_main_right,
            self.dsp_output_filtered_left,
            self.dsp_output_filtered_right,
        ]
    }

    pub fn debug_voice_positions(&self) -> &[Vec<u64>; MODERN_AUDIO_VOICES] {
        &self.debug_voice_positions.0
    }

    pub fn debug_voice_pitch_words(&self) -> &[Vec<u16>; MODERN_AUDIO_VOICES] {
        &self.debug_voice_pitch_words.0
    }

    pub fn debug_dsp_global_counter(&self) -> u16 {
        self.dsp_global_counter
    }

    pub fn debug_dsp_rendered_samples(&self) -> u64 {
        self.dsp_rendered_samples
    }

    pub fn debug_checkpoint_sample_offset(&self) -> u16 {
        self.checkpoint_sample_offset
    }

    pub fn debug_voice_sample_data(&self, voice: usize) -> Option<&[i16]> {
        self.voices
            .get(voice)
            .map(|voice| voice.sample_data.as_slice())
    }

    pub fn seed_echo_checkpoint_state(
        &mut self,
        sample_ram: &[u8],
        start_page: u8,
        delay_register: u8,
        ring_index: u16,
        echo_remaining: u16,
        fir_index: u8,
        fir_left: [i16; 8],
        fir_right: [i16; 8],
        rewind_samples: u16,
    ) {
        self.echo_start_page = start_page;
        self.echo_delay_samples = u16::from(delay_register & 0x0f).saturating_mul(512).max(1);
        self.echo_delay_register_samples = self.echo_delay_samples;
        self.echo_ram_initialized = false;
        self.initialize_echo_ring_from_source(Some(sample_ram));
        let echo_len = self.echo_left.len().max(1);
        self.echo_ring_index = (usize::from(ring_index) + echo_len
            - usize::from(rewind_samples) % echo_len)
            % echo_len;
        self.echo_remaining_samples = if rewind_samples == 0 {
            echo_remaining.max(1)
        } else {
            self.echo_delay_samples
                .saturating_sub(self.echo_ring_index as u16)
                .max(1)
        };
        self.fir_history_index = fir_index.wrapping_sub(rewind_samples as u8) & 7;
        self.fir_history_left = fir_left;
        self.fir_history_right = fir_right;
    }

    fn handle_music_state(&mut self, music: MusicControlState, stats: &mut ModernAudioFrameStats) {
        let melody = music.music_control;
        if melody != 0 && melody != self.last_music.music_control {
            self.trigger_voice(0, melody, 700);
            stats.triggered_voices += 1;
        }
        for (voice, code) in [
            music.sound_effect_ambient,
            music.sound_effect_1,
            music.sound_effect_2,
            music.queued_music_control,
        ]
        .into_iter()
        .enumerate()
        {
            if code != 0 {
                self.trigger_voice((voice + 1).min(MODERN_AUDIO_VOICES - 1), code, 1000);
                stats.triggered_voices += 1;
            }
        }
        self.last_music = music;
    }

    fn handle_ports(
        &mut self,
        input: [u8; 4],
        write: [u8; 4],
        pending: [u8; 4],
        stats: &mut ModernAudioFrameStats,
    ) {
        for port in 0..4 {
            let code = [input[port], write[port], pending[port]]
                .into_iter()
                .find(|value| *value != 0)
                .unwrap_or(0);
            if code != 0 && code != self.last_ports[port] {
                self.trigger_voice(port, code, 1100);
                stats.triggered_voices += 1;
            }
            self.last_ports[port] = input[port];
        }
    }

    fn handle_voice_parameter(&mut self, voice: u8, parameter: VoiceParameterKind, value: u8) {
        let Some(voice) = self.voices.get_mut(voice as usize) else {
            return;
        };
        match parameter {
            VoiceParameterKind::VolumeLeft => {
                voice.volume_left = value as i8;
                voice.stereo_volume_configured = true;
            }
            VoiceParameterKind::VolumeRight => {
                voice.volume_right = value as i8;
                voice.stereo_volume_configured = true;
            }
            VoiceParameterKind::PitchLow => {
                voice.exact_pitch_word = (voice.exact_pitch_word & 0x3f00) | u16::from(value);
                voice.dsp_pitch_configured = true;
                voice.pitch_register_only = false;
            }
            VoiceParameterKind::PitchHigh => {
                voice.exact_pitch_word =
                    (voice.exact_pitch_word & 0x00ff) | (u16::from(value & 0x3f) << 8);
                voice.dsp_pitch_configured = true;
                voice.pitch_register_only = false;
            }
            VoiceParameterKind::Source => {
                voice.instrument_timbre = value;
                if !voice.noise_enabled {
                    voice.timbre = voice.instrument_timbre % 3;
                }
            }
            VoiceParameterKind::Adsr1 => {
                voice.dsp_adsr1 = value;
                voice.dsp_envelope_configured = true;
            }
            VoiceParameterKind::Adsr2 => {
                voice.dsp_adsr2 = value;
                voice.dsp_envelope_configured = true;
            }
            VoiceParameterKind::Gain => {
                voice.dsp_gain = value;
                voice.dsp_envelope_configured = true;
            }
        }
    }

    /// Apply a register write consumed by a voice phase in the partial DSP
    /// cycle before this host frame's first output sample.
    ///
    /// Audio from the preceding host frame has already been presented, but a
    /// pitch write in that partial cycle has also advanced the hardware BRR
    /// cursor. Reconcile that persistent cursor by the pitch delta while
    /// keeping final-output staging at the renderer boundary.
    fn handle_backdated_voice_parameter(
        &mut self,
        voice_index: u8,
        parameter: VoiceParameterKind,
        value: u8,
    ) {
        let voice_slot = usize::from(voice_index);
        let old_pitch = self
            .voices
            .get(voice_slot)
            .map(|voice| voice.exact_pitch_word)
            .unwrap_or_default();
        let old_volume_mix = self.voices.get(voice_slot).and_then(|voice| {
            let volume = match parameter {
                VoiceParameterKind::VolumeLeft => voice.volume_left,
                VoiceParameterKind::VolumeRight => voice.volume_right,
                _ => return None,
            };
            Some((
                staged_voice_channel_mix(voice, volume, self.music_volume),
                voice.echo_send,
            ))
        });
        self.handle_voice_parameter(voice_index, parameter, value);
        if let Some((old_mix, echo_send)) = old_volume_mix {
            let voice = &self.voices[voice_slot];
            let volume = match parameter {
                VoiceParameterKind::VolumeLeft => voice.volume_left,
                VoiceParameterKind::VolumeRight => voice.volume_right,
                _ => unreachable!(),
            };
            let new_mix = staged_voice_channel_mix(voice, volume, self.music_volume);
            self.reconcile_backdated_volume_mix(parameter, new_mix - old_mix, echo_send);
            return;
        }
        if !matches!(
            parameter,
            VoiceParameterKind::PitchLow | VoiceParameterKind::PitchHigh
        ) {
            return;
        }
        let Some(voice) = self.voices.get_mut(usize::from(voice_index)) else {
            return;
        };
        if !voice.active || !voice.dsp_key_on_timed || voice.checkpoint_brr_decoder.is_some() {
            return;
        }
        let new_pitch = voice.exact_pitch_word;
        if new_pitch >= old_pitch {
            voice.dsp_sample_position = voice
                .dsp_sample_position
                .saturating_add(u64::from(new_pitch - old_pitch));
        } else {
            voice.dsp_sample_position = voice
                .dsp_sample_position
                .saturating_sub(u64::from(old_pitch - new_pitch));
        }
        voice.dsp_pitch_counter = voice.dsp_sample_position as u16;
        voice.brr_block_start = (voice.dsp_sample_position >> 12) as usize & !15;
    }

    fn reconcile_backdated_volume_mix(
        &mut self,
        parameter: VoiceParameterKind,
        delta: i32,
        echo_send: bool,
    ) {
        let (raw_main, echo_input, filtered, echo_ring) = match parameter {
            VoiceParameterKind::VolumeLeft => (
                &mut self.dsp_output_raw_main_left,
                &mut self.dsp_output_echo_input_left,
                self.dsp_output_filtered_left,
                &mut self.echo_left,
            ),
            VoiceParameterKind::VolumeRight => (
                &mut self.dsp_output_raw_main_right,
                &mut self.dsp_output_echo_input_right,
                self.dsp_output_filtered_right,
                &mut self.echo_right,
            ),
            _ => return,
        };
        *raw_main = (i32::from(*raw_main) + delta).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
        if echo_send {
            *echo_input =
                (i32::from(*echo_input) + delta).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
            if self.dsp_flags & 0x20 == 0 && !echo_ring.is_empty() {
                let previous = (self.echo_ring_index + echo_ring.len() - 1) % echo_ring.len();
                echo_ring[previous] = (i32::from(*echo_input)
                    + ((i32::from(filtered) * i32::from(self.echo_feedback)) >> 7))
                    .clamp(i16::MIN as i32, i16::MAX as i32)
                    as i16
                    & !1;
            }
        }
        self.rebuild_staged_output();
    }

    fn handle_global_parameter(&mut self, register: u8, value: u8) -> bool {
        match register & 0x7f {
            0x0c => self.master_volume_left = value as i8,
            0x1c => self.master_volume_right = value as i8,
            0x2c => self.echo_mix_left = value as i8,
            0x3c => self.echo_mix_right = value as i8,
            0x0d => self.echo_feedback = value as i8,
            0x2d => self.pitch_modulation_mask = value,
            0x3d => {
                self.noise_enable_mask = value;
                for voice in 0..MODERN_AUDIO_VOICES {
                    self.voices[voice].noise_enabled = value & (1 << voice) != 0;
                }
            }
            0x4d => {
                for voice in 0..MODERN_AUDIO_VOICES {
                    self.voices[voice].echo_send = value & (1 << voice) != 0;
                }
            }
            0x6c => self.dsp_flags = value,
            0x7d => {
                let delay = u16::from(value & 0x0f).saturating_mul(512).max(1);
                self.echo_delay_register_samples = delay;
            }
            register if register & 0x0f == 0x0f => {
                self.fir_coefficients[usize::from(register >> 4)] = value as i8;
            }
            0x6d => {
                if value != self.echo_start_page {
                    self.preserve_current_echo_region();
                    self.echo_start_page = value;
                    self.echo_ram_initialized = false;
                }
            }
            _ => return false,
        }
        true
    }

    fn handle_backdated_output_parameter(&mut self, register: u8, value: u8) -> bool {
        if !self.handle_global_parameter(register, value) {
            return false;
        }
        if matches!(register & 0x7f, 0x0c | 0x1c | 0x2c | 0x3c) {
            self.rebuild_staged_output();
        }
        true
    }

    fn rebuild_staged_output(&mut self) {
        let left =
            ((i32::from(self.dsp_output_raw_main_left) * i32::from(self.master_volume_left)) >> 7)
                + ((i32::from(self.dsp_output_filtered_left) * i32::from(self.echo_mix_left)) >> 7);
        let right = ((i32::from(self.dsp_output_raw_main_right)
            * i32::from(self.master_volume_right))
            >> 7)
            + ((i32::from(self.dsp_output_filtered_right) * i32::from(self.echo_mix_right)) >> 7);
        self.dsp_output_left = left.clamp(i16::MIN as i32, i16::MAX as i32) as i16;
        self.dsp_output_right = right.clamp(i16::MIN as i32, i16::MAX as i32) as i16;
    }

    fn initialize_echo_ring_from_source(&mut self, sample_ram: Option<&[u8]>) {
        if self.echo_ram_initialized {
            return;
        }
        let delay = usize::from(self.echo_delay_samples.max(1));
        self.echo_left.resize(delay, 0);
        self.echo_right.resize(delay, 0);
        let start = usize::from(self.echo_start_page) << 8;
        for index in 0..delay {
            let address = start + index * 4;
            if let Some((left, right)) = self.preserved_echo_value(address) {
                self.echo_left[index] = left;
                self.echo_right[index] = right;
            } else if let Some(bytes) =
                sample_source_bytes(self.sample_bank_id, sample_ram, address)
            {
                self.echo_left[index] = i16::from_le_bytes([bytes[0], bytes[1]]);
                self.echo_right[index] = i16::from_le_bytes([bytes[2], bytes[3]]);
            } else {
                self.echo_left[index] = 0;
                self.echo_right[index] = 0;
            }
        }
        self.echo_ring_index = 0;
        self.echo_remaining_samples = self.echo_delay_samples.max(1);
        self.fir_history_left = [0; 8];
        self.fir_history_right = [0; 8];
        self.fir_history_index = 0;
        self.echo_ram_initialized = true;
    }

    fn preserve_current_echo_region(&mut self) {
        if !self.echo_ram_initialized || self.echo_left.is_empty() {
            return;
        }
        let start = usize::from(self.echo_start_page) << 8;
        self.echo_preserved_regions
            .retain(|region| region.start != start);
        self.echo_preserved_regions.push(EchoRamRegion {
            start,
            left: self.echo_left.clone(),
            right: self.echo_right.clone(),
        });
        if self.echo_preserved_regions.len() > 8 {
            self.echo_preserved_regions.remove(0);
        }
    }

    fn preserved_echo_value(&self, address: usize) -> Option<(i16, i16)> {
        self.echo_preserved_regions.iter().rev().find_map(|region| {
            let index = address.checked_sub(region.start)? / 4;
            Some((*region.left.get(index)?, *region.right.get(index)?))
        })
    }

    fn resize_echo_ring_from_ram(&mut self, sample_ram: Option<&[u8]>) {
        if !self.echo_ram_initialized {
            let ring_index = self.echo_ring_index;
            let remaining = self.echo_remaining_samples;
            let fir_index = self.fir_history_index;
            let fir_left = self.fir_history_left;
            let fir_right = self.fir_history_right;
            self.initialize_echo_ring_from_source(sample_ram);
            self.echo_ring_index = ring_index % self.echo_left.len().max(1);
            self.echo_remaining_samples = remaining.max(1);
            self.fir_history_index = fir_index;
            self.fir_history_left = fir_left;
            self.fir_history_right = fir_right;
        }
        let echo_delay = usize::from(self.echo_delay_samples.max(1));
        if self.echo_left.len() == echo_delay {
            return;
        }
        let previous_len = self.echo_left.len();
        self.echo_left.resize(echo_delay, 0);
        self.echo_right.resize(echo_delay, 0);
        if echo_delay > previous_len {
            let start = usize::from(self.echo_start_page) << 8;
            for index in previous_len..echo_delay {
                let address = start + index * 4;
                if let Some((left, right)) = self.preserved_echo_value(address) {
                    self.echo_left[index] = left;
                    self.echo_right[index] = right;
                } else if let Some(bytes) =
                    sample_source_bytes(self.sample_bank_id, sample_ram, address)
                {
                    self.echo_left[index] = i16::from_le_bytes([bytes[0], bytes[1]]);
                    self.echo_right[index] = i16::from_le_bytes([bytes[2], bytes[3]]);
                }
            }
        }
        self.echo_ring_index %= echo_delay;
    }

    fn apply_deferred_voice_event(
        &mut self,
        event: &crate::game_output::AudioEvent,
        sample_ram: Option<&[u8]>,
    ) {
        match &event.kind {
            AudioEventKind::SetNoteOrigin { voice, origin } => {
                if let Some(voice) = self.voices.get_mut(*voice as usize) {
                    voice.note_origin = Some(*origin);
                }
            }
            AudioEventKind::VoiceParameter {
                voice,
                parameter,
                value,
            } => self.handle_voice_parameter(*voice, *parameter, *value),
            AudioEventKind::SetPitchWord { voice, pitch_word } => {
                if let Some(voice) = self.voices.get_mut(*voice as usize) {
                    voice.exact_pitch_word = *pitch_word;
                    voice.dsp_pitch_configured = true;
                    voice.pitch_register_only = false;
                }
            }
            AudioEventKind::SetPitchRegisterWord { voice, pitch_word } => {
                if let Some(voice) = self.voices.get_mut(*voice as usize) {
                    voice.exact_pitch_word = *pitch_word;
                    voice.dsp_pitch_configured = true;
                    voice.pitch_register_only = true;
                }
            }
            AudioEventKind::SetStereoVolume { voice, left, right } => {
                if let Some(voice) = self.voices.get_mut(*voice as usize) {
                    voice.volume_left = *left;
                    voice.volume_right = *right;
                    voice.stereo_volume_configured = true;
                }
            }
            AudioEventKind::SetDspEnvelope {
                voice,
                adsr1,
                adsr2,
                gain,
            } => {
                if let Some(voice) = self.voices.get_mut(*voice as usize) {
                    voice.dsp_adsr1 = *adsr1;
                    voice.dsp_adsr2 = *adsr2;
                    voice.dsp_gain = *gain;
                    voice.dsp_envelope_configured = true;
                    voice.exact_parameters_pending = true;
                }
            }
            AudioEventKind::SetEnvelopeRateCounter {
                voice,
                rate_counter,
            } => {
                if let Some(voice) = self.voices.get_mut(*voice as usize) {
                    voice.dsp_rate_counter = *rate_counter;
                }
            }
            AudioEventKind::SetEchoSend { voice, enabled } => {
                if let Some(voice) = self.voices.get_mut(*voice as usize) {
                    voice.echo_send = *enabled;
                }
            }
            AudioEventKind::SetNoise { voice, enabled } => {
                if let Some(voice) = self.voices.get_mut(*voice as usize) {
                    voice.noise_enabled = *enabled;
                    voice.timbre = if *enabled {
                        3
                    } else {
                        voice.instrument_timbre % 3
                    };
                }
            }
            AudioEventKind::SetEnvelope {
                voice,
                attack,
                decay,
                sustain,
                release,
            } => {
                if let Some(voice) = self.voices.get_mut(*voice as usize) {
                    voice.envelope_configured = true;
                    voice.envelope_attack_frames = *attack;
                    voice.envelope_decay_frames = *decay;
                    voice.envelope_sustain = (*sustain).min(15);
                    voice.envelope_release_frames = *release;
                }
            }
            AudioEventKind::PitchSlide {
                voice,
                target_pitch,
                frames,
            } => {
                if let Some(voice) = self.voices.get_mut(*voice as usize) {
                    let target = phase_step_for_code(*target_pitch);
                    if *frames == 0 {
                        voice.base_phase_step = target;
                        voice.phase_step = target;
                        voice.pitch_slide_frames = 0;
                    } else {
                        voice.pitch_slide_target = target;
                        voice.pitch_slide_frames = *frames;
                    }
                }
            }
            AudioEventKind::SetPan { voice, pan } => {
                if let Some(voice) = self.voices.get_mut(*voice as usize) {
                    voice.pan = *pan;
                }
            }
            AudioEventKind::SetDuration { voice, frames } => {
                if let Some(voice) = self.voices.get_mut(*voice as usize) {
                    voice.remaining_frames = *frames;
                }
            }
            AudioEventKind::NoteOn {
                voice,
                pitch,
                instrument,
                volume,
            } => {
                self.trigger_voice_with_params(*voice as usize, *pitch, *instrument, *volume);
                self.load_voice_sample(*voice as usize, *instrument, *pitch, sample_ram);
            }
            AudioEventKind::DspKeyOn {
                voice,
                pitch,
                instrument,
                volume,
            } => self.schedule_dsp_key_on(
                *voice as usize,
                *pitch,
                *instrument,
                *volume,
                event.timer_cycles,
            ),
            AudioEventKind::DspKeyOff { voice } => {
                self.schedule_dsp_key_off(*voice as usize, event.timer_cycles);
            }
            AudioEventKind::RetriggerVoice { voice } => {
                self.retrigger_voice(*voice as usize);
            }
            AudioEventKind::VoiceKeyOn { mask } => {
                for voice in 0..MODERN_AUDIO_VOICES {
                    if mask & (1 << voice) != 0 {
                        self.schedule_staged_dsp_key_on(voice, event.timer_cycles);
                    }
                }
            }
            AudioEventKind::VoiceKeyOff { mask } => {
                for voice in 0..MODERN_AUDIO_VOICES {
                    if mask & (1 << voice) != 0 {
                        self.schedule_dsp_key_off(voice, event.timer_cycles);
                    }
                }
            }
            AudioEventKind::KeyOnVoice {
                voice,
                source,
                adsr1,
                adsr2,
                gain,
                volume_left,
                volume_right,
                rate_counter,
            } => {
                self.key_on_voice(
                    *voice as usize,
                    *source,
                    *adsr1,
                    *adsr2,
                    *gain,
                    *volume_left,
                    *volume_right,
                    *rate_counter,
                    sample_ram,
                );
            }
            AudioEventKind::NoteOff { voice } => {
                if let Some(voice) = self.voices.get_mut(*voice as usize) {
                    voice.begin_release();
                }
            }
            _ => {}
        }
    }

    fn trigger_voice(&mut self, voice: usize, code: u8, amplitude: i32) {
        self.trigger_voice_with_params(voice, code, code >> 4, amplitude.saturating_div(12) as u8);
    }

    fn trigger_voice_with_params(&mut self, voice: usize, pitch: u8, instrument: u8, volume: u8) {
        let Some(voice) = self.voices.get_mut(voice) else {
            return;
        };
        voice.dsp_key_on_timed = false;
        let exact_parameters = voice.exact_parameters_pending;
        voice.exact_parameters_pending = false;
        if !exact_parameters {
            voice.dsp_envelope_configured = false;
            voice.stereo_volume_configured = false;
            voice.exact_pitch_word = 0;
            voice.dsp_pitch_configured = false;
        }
        voice.active = true;
        voice.base_phase_step = phase_step_for_code(pitch);
        voice.phase_step = voice.base_phase_step;
        voice.peak_amplitude = i32::from(volume).saturating_mul(12).min(1800);
        if voice.dsp_envelope_configured {
            voice.initialize_dsp_envelope();
            voice.amplitude = 0;
        } else if voice.envelope_configured && voice.envelope_attack_frames != 0 {
            voice.amplitude = 0;
            voice.envelope_stage = ENVELOPE_ATTACK;
            voice.envelope_frames_remaining = voice.envelope_attack_frames;
        } else {
            voice.amplitude = voice.peak_amplitude;
            voice.begin_decay_or_sustain();
        }
        voice.decay = 3 + (instrument & 3);
        // Keep the raw SRCN register value. A later KON can legally reuse it
        // without another SRCN write; reducing it to the three synthetic
        // timbres here made those retriggers decode an unrelated BRR sample.
        voice.instrument_timbre = instrument;
        voice.timbre = if voice.noise_enabled {
            3
        } else {
            voice.instrument_timbre % 3
        };
        voice.pitch_slide_frames = 0;
        voice.sample_position = 0;
        voice.dsp_sample_position = 0;
        voice.sample_backed = false;
        voice.brr_block_start = 0;
        voice.brr_started = false;
        voice.checkpoint_brr_decoder = None;
        voice.dsp_terminal_block_start = None;
        voice.dsp_end_pipeline = 0;
    }

    fn key_on_voice(
        &mut self,
        voice: usize,
        source: u8,
        adsr1: u8,
        adsr2: u8,
        gain: u8,
        volume_left: i8,
        volume_right: i8,
        rate_counter: u16,
        sample_ram: Option<&[u8]>,
    ) {
        let Some(state) = self.voices.get_mut(voice) else {
            return;
        };
        state.exact_parameters_pending = false;
        state.dsp_adsr1 = adsr1;
        state.dsp_adsr2 = adsr2;
        state.dsp_gain = gain;
        if rate_counter != u16::MAX {
            state.dsp_rate_counter = rate_counter;
        }
        state.dsp_envelope_configured = true;
        state.volume_left = volume_left;
        state.volume_right = volume_right;
        state.stereo_volume_configured = true;
        state.active = true;
        state.instrument_timbre = source;
        if !state.noise_enabled {
            state.timbre = state.instrument_timbre % 3;
        }
        state.pitch_slide_frames = 0;
        state.sample_position = 0;
        state.dsp_sample_position = 0;
        state.sample_backed = false;
        state.brr_block_start = 0;
        state.brr_started = false;
        state.checkpoint_brr_decoder = None;
        state.dsp_terminal_block_start = None;
        state.dsp_end_pipeline = 0;
        if state.dsp_envelope_configured {
            state.initialize_dsp_envelope();
            state.amplitude = 0;
        } else {
            state.amplitude = state.peak_amplitude;
            state.begin_decay_or_sustain();
        }
        self.load_voice_sample(voice, source, 0, sample_ram);
    }

    fn retrigger_voice(&mut self, voice: usize) {
        let Some(state) = self.voices.get_mut(voice) else {
            return;
        };
        state.active = true;
        state.remaining_frames = 0;
        state.pitch_slide_frames = 0;
        state.sample_position = 0;
        state.dsp_sample_position = 0;
        state.brr_block_start = 0;
        state.brr_started = false;
        state.checkpoint_brr_decoder = None;
        state.dsp_terminal_block_start = None;
        state.dsp_end_pipeline = 0;
        if state.dsp_envelope_configured {
            // KON resets the envelope and BRR decoder, but the DSP rate and
            // pitch counters are hardware state and intentionally survive.
            state.initialize_dsp_envelope();
            state.amplitude = 0;
        }
    }

    fn schedule_dsp_key_on(
        &mut self,
        voice: usize,
        pitch: u8,
        instrument: u8,
        volume: u8,
        write_phase: u8,
    ) {
        if let Some(voice) = self.voices.get_mut(voice) {
            voice.pending_dsp_key_on = Some(PendingDspKeyOn {
                pitch,
                instrument,
                volume,
                write_phase,
            });
        }
    }

    fn schedule_staged_dsp_key_on(&mut self, voice: usize, write_phase: u8) {
        let Some(state) = self.voices.get_mut(voice) else {
            return;
        };
        let instrument = state.instrument_timbre;
        let volume = state
            .volume_left
            .unsigned_abs()
            .max(state.volume_right.unsigned_abs());
        // Raw DSP parameter writes have already staged the exact pitch,
        // envelope, and stereo gains on the voice. Preserve them when the
        // hardware KON polling pipeline eventually starts the voice.
        state.exact_parameters_pending = true;
        self.schedule_dsp_key_on(voice, 0, instrument, volume, write_phase);
    }

    fn schedule_dsp_key_off(&mut self, voice: usize, write_phase: u8) {
        if voice < MODERN_AUDIO_VOICES {
            self.pending_dsp_key_off_mask |= 1 << voice;
            let missed_current_poll = self.dsp_even_cycle && write_phase > 30;
            self.pending_dsp_key_off_delays[voice] = if self.dsp_even_cycle {
                u8::from(missed_current_poll) * 2
            } else {
                1
            };
        }
    }

    fn latch_dsp_key_off_register(&mut self) {
        let mask = self.pending_dsp_key_off_mask;
        for voice in 0..MODERN_AUDIO_VOICES {
            if mask & (1 << voice) != 0 {
                if self.pending_dsp_key_off_delays[voice] == 0 {
                    self.voices[voice].begin_release();
                    self.pending_dsp_key_off_mask &= !(1 << voice);
                } else {
                    self.pending_dsp_key_off_delays[voice] -= 1;
                }
            }
        }
    }

    fn advance_dsp_key_on_pipelines(&mut self, sample_ram: Option<&[u8]>) {
        for voice_index in 0..MODERN_AUDIO_VOICES {
            let starting = {
                let voice = &mut self.voices[voice_index];
                (voice.dsp_key_on_pipeline == 5)
                    .then(|| voice.latched_dsp_key_on.take())
                    .flatten()
            };
            if let Some(key_on) = starting {
                self.trigger_voice_with_params(
                    voice_index,
                    key_on.pitch,
                    key_on.instrument,
                    key_on.volume,
                );
                self.voices[voice_index].dsp_key_on_timed = true;
                self.voices[voice_index].dsp_key_on_pipeline = 5;
                self.load_voice_sample(voice_index, key_on.instrument, key_on.pitch, sample_ram);
            }
        }
    }

    fn poll_dsp_key_on_register(&mut self) {
        if self.dsp_even_cycle {
            for voice in &mut self.voices {
                if voice
                    .pending_dsp_key_on
                    .is_some_and(|key_on| key_on.write_phase > 30)
                {
                    // A phase-31 write occurs after misc_30 sampled KON. Keep
                    // it pending for the next every-other-sample poll.
                    if let Some(key_on) = &mut voice.pending_dsp_key_on {
                        key_on.write_phase = 0;
                    }
                } else if let Some(key_on) = voice.pending_dsp_key_on.take() {
                    voice.latched_dsp_key_on = Some(key_on);
                    voice.dsp_key_on_pipeline = 5;
                }
            }
        } else {
            // No KON poll occurs in this output sample. Any pending write has
            // crossed the sample boundary before the next active phase-30 poll,
            // so its original within-sample phase can no longer miss that poll.
            for voice in &mut self.voices {
                if let Some(key_on) = &mut voice.pending_dsp_key_on {
                    key_on.write_phase = 0;
                }
            }
        }
        self.dsp_even_cycle = !self.dsp_even_cycle;
    }

    fn load_voice_sample(
        &mut self,
        voice: usize,
        instrument: u8,
        pitch: u8,
        sample_ram: Option<&[u8]>,
    ) {
        let voice_index = voice;
        let Some(voice) = self.voices.get_mut(voice) else {
            return;
        };
        let sample = sample_ram
            .and_then(|ram| decode_brr_sample(ram, instrument))
            .or_else(|| decode_brr_bank_sample(self.sample_bank_id, instrument));
        let Some(sample) = sample else {
            return;
        };
        if sample
            .pcm
            .iter()
            .map(|value| value.unsigned_abs())
            .max()
            .unwrap_or(0)
            < 64
        {
            return;
        }
        voice.sample_data = sample.pcm;
        voice.sample_loop_start = sample.loop_start;
        voice.sample_loops = sample.loops;
        voice.dsp_terminal_block_start = sample.terminal_block_start;
        voice.dsp_end_pipeline = 0;
        voice.sample_position = 0;
        voice.sample_step = if voice.dsp_pitch_configured {
            sample_step_for_pitch_word(voice.exact_pitch_word, 32_000)
        } else {
            sample_step_for_pitch(pitch, 32_000)
        };
        voice.sample_backed = true;
        let reused_music_voice = voice.key_on_count != 0
            && voice.note_origin == Some(crate::game_output::AudioNoteOrigin::Music);
        voice.mix_uses_previous_sample = if voice.dsp_key_on_timed {
            // S-DSP voice output reaches the host callback through the final
            // one-sample DAC staging register.
            true
        } else {
            matches!(voice_index, 0 | 2) || reused_music_voice
        };
        voice.key_on_count = voice.key_on_count.saturating_add(1);
        if voice.dsp_pitch_configured {
            if voice.dsp_key_on_timed {
                // The DSP forces interpolation phase through its five KON
                // stages. Decoded sample data is ready for the first pitched
                // sample after that pipeline completes.
                voice.brr_block_start = 0;
                voice.brr_started = true;
                voice.dsp_sample_position = 0;
                voice.dsp_pitch_counter = 0;
                voice.start_delay_samples = 0;
                voice.dsp_gain_level = 0;
                voice.dsp_hidden_gain_level = 0;
                return;
            }

            // Legacy semantic NoteOn compatibility. Raw DSP-timed music uses
            // the hardware pipeline above and does not enter this path.
            voice.dsp_sample_position =
                u64::from(voice.exact_pitch_word.saturating_add(0x1000)) * 3;
            voice.dsp_pitch_counter = voice.dsp_sample_position as u16;
            voice.brr_started = true;
            let pipelined_music_voice_zero = voice_index == 0
                && voice.note_origin == Some(crate::game_output::AudioNoteOrigin::Music);
            voice.start_delay_samples =
                usize::from(!reused_music_voice && !pipelined_music_voice_zero);
            let attack_rate_index = usize::from((voice.dsp_adsr1 & 0x0f) * 2 + 1);
            let attack_rate = DSP_ENVELOPE_RATE_VALUES[attack_rate_index];
            let completed_fast_attack_preroll = voice.note_origin
                == Some(crate::game_output::AudioNoteOrigin::Music)
                && voice.dsp_adsr1 & 0x8f == 0x8f
                && voice.dsp_adsr2 >> 5 == 7;
            if completed_fast_attack_preroll {
                voice.dsp_gain_level = 0x7ff;
                voice.dsp_hidden_gain_level = 0x7f7;
                voice.dsp_envelope_state = 2;
            } else {
                voice.dsp_gain_level = 32;
                voice.dsp_hidden_gain_level = 32;
            }
            voice.dsp_rate_counter = attack_rate.saturating_sub(2);
        }
    }

    fn mix(
        &mut self,
        audio_buffer: &mut [i16],
        sample_start: usize,
        samples_per_channel: usize,
        channels: usize,
        deferred_globals: &[(usize, u8, u8)],
        deferred_music_volumes: &[(usize, u8)],
        deferred_voice_events: &[crate::game_output::AudioEvent],
        sample_ram: Option<&[u8]>,
    ) {
        for samples in &mut self.debug_voice_samples.0 {
            samples.clear();
        }
        for gains in &mut self.debug_voice_gains.0 {
            gains.clear();
        }
        for positions in &mut self.debug_voice_positions.0 {
            positions.clear();
        }
        for pitches in &mut self.debug_voice_pitch_words.0 {
            pitches.clear();
        }
        self.debug_mix_samples.0.clear();
        let frame_rate = samples_per_channel
            .saturating_mul(DEFAULT_FRAME_RATE)
            .max(1);
        for voice in &mut self.voices {
            if voice.active {
                voice.rescale_phase_step(frame_rate);
            }
        }

        self.resize_echo_ring_from_ram(sample_ram);

        let mut deferred_index = 0;
        let mut deferred_music_volume_index = 0;
        let mut deferred_voice_index = 0;
        for sample_index in sample_start..samples_per_channel {
            while deferred_globals
                .get(deferred_index)
                .is_some_and(|event| event.0 <= sample_index)
            {
                let (_, register, value) = deferred_globals[deferred_index];
                self.handle_global_parameter(register, value);
                deferred_index += 1;
            }
            while deferred_music_volumes
                .get(deferred_music_volume_index)
                .is_some_and(|event| event.0 <= sample_index)
            {
                self.music_volume = deferred_music_volumes[deferred_music_volume_index].1;
                deferred_music_volume_index += 1;
            }
            if self.echo_delay_register_samples == 0 {
                self.echo_delay_register_samples = self.echo_delay_samples.max(1);
            }
            if self.echo_ring_index == 0
                && self.echo_delay_samples != self.echo_delay_register_samples
            {
                self.echo_delay_samples = self.echo_delay_register_samples;
                self.echo_remaining_samples = self.echo_delay_samples.max(1);
            }
            self.resize_echo_ring_from_ram(sample_ram);
            while deferred_voice_events
                .get(deferred_voice_index)
                .is_some_and(|event| event.sample_offset.max(0) as usize <= sample_index)
            {
                self.apply_deferred_voice_event(
                    &deferred_voice_events[deferred_voice_index],
                    sample_ram,
                );
                deferred_voice_index += 1;
            }
            self.latch_dsp_key_off_register();
            self.advance_dsp_key_on_pipelines(sample_ram);
            let mut mixed_left = 0i32;
            let mut mixed_right = 0i32;
            let mut echo_input_left = 0i32;
            let mut echo_input_right = 0i32;
            let mut semantic_dac_delta_left = 0i32;
            let mut semantic_dac_delta_right = 0i32;
            let mut previous_voice_sample = 0i32;
            let dsp_global_counter = self.dsp_global_counter;
            for voice_index in 0..self.voices.len() {
                let voice = &mut self.voices[voice_index];
                let was_active = voice.active;
                let previous_output_sample = i32::from(voice.last_output_sample);
                let mut debug_position = voice.dsp_sample_position;
                let mut debug_pitch = voice.render_pitch_word;
                let sample = if was_active {
                    let unmodulated_step = voice.sample_step;
                    voice.render_pitch_word = voice.exact_pitch_word;
                    if voice_index != 0
                        && self.pitch_modulation_mask & (1 << voice_index) != 0
                        && voice.exact_pitch_word != 0
                    {
                        let factor = (previous_voice_sample >> 4) + 0x400;
                        let modulated = ((i32::from(voice.exact_pitch_word) * factor) >> 10)
                            .clamp(0, 0x3fff) as u16;
                        voice.sample_step = sample_step_for_pitch_word(modulated, 32_000);
                        voice.render_pitch_word = modulated;
                    }
                    debug_position = voice.dsp_sample_position;
                    debug_pitch = voice.render_pitch_word;
                    let envelope_counter = if voice.dsp_key_on_timed {
                        dsp_counter_for_current_sample(dsp_global_counter)
                    } else {
                        envelope_counter_for_voice(
                            dsp_global_counter,
                            voice.mix_uses_previous_sample,
                        )
                    };
                    let sample = if voice.noise_enabled {
                        voice
                            .next_noise_sample_at_counter(self.noise_sample, Some(envelope_counter))
                    } else {
                        voice.next_sample_with_ram_at_counter(sample_ram, Some(envelope_counter))
                    };
                    voice.sample_step = unmodulated_step;
                    sample
                } else {
                    voice.advance_inactive_pitch_counter();
                    0
                };
                // Voices, echo input, and echo feedback share one internal DSP
                // sample clock. Presentation latency belongs at the final DAC
                // boundary, not on each voice independently.
                let mix_sample = sample;
                voice.last_output_sample = sample as i16;
                self.debug_voice_samples.0[voice_index].push(sample as i16);
                self.debug_voice_gains.0[voice_index].push(voice.dsp_gain_level as i16);
                self.debug_voice_positions.0[voice_index].push(debug_position);
                self.debug_voice_pitch_words.0[voice_index].push(debug_pitch);
                previous_voice_sample = sample;
                if !was_active && mix_sample == 0 {
                    continue;
                }
                let (mut voice_left, mut voice_right) = if voice.stereo_volume_configured {
                    (
                        (mix_sample * i32::from(voice.volume_left)) >> 7,
                        (mix_sample * i32::from(voice.volume_right)) >> 7,
                    )
                } else {
                    let pan = i32::from(voice.pan);
                    let left_gain = 127 - pan.max(0);
                    let right_gain = 127 + pan.min(0);
                    (mix_sample * left_gain / 127, mix_sample * right_gain / 127)
                };
                if voice.note_origin == Some(crate::game_output::AudioNoteOrigin::Music) {
                    voice_left = voice_left * i32::from(self.music_volume) / 96;
                    voice_right = voice_right * i32::from(self.music_volume) / 96;
                }
                if !voice.dsp_key_on_timed {
                    let (mut previous_left, mut previous_right) = if voice.stereo_volume_configured
                    {
                        (
                            (previous_output_sample * i32::from(voice.volume_left)) >> 7,
                            (previous_output_sample * i32::from(voice.volume_right)) >> 7,
                        )
                    } else {
                        let pan = i32::from(voice.pan);
                        let left_gain = 127 - pan.max(0);
                        let right_gain = 127 + pan.min(0);
                        (
                            previous_output_sample * left_gain / 127,
                            previous_output_sample * right_gain / 127,
                        )
                    };
                    if voice.note_origin == Some(crate::game_output::AudioNoteOrigin::Music) {
                        previous_left = previous_left * i32::from(self.music_volume) / 96;
                        previous_right = previous_right * i32::from(self.music_volume) / 96;
                    }
                    semantic_dac_delta_left += voice_left - previous_left;
                    semantic_dac_delta_right += voice_right - previous_right;
                }
                mixed_left += voice_left;
                mixed_right += voice_right;
                mixed_left = mixed_left.clamp(i16::MIN as i32, i16::MAX as i32);
                mixed_right = mixed_right.clamp(i16::MIN as i32, i16::MAX as i32);
                if voice.echo_send {
                    echo_input_left += voice_left;
                    echo_input_right += voice_right;
                    echo_input_left = echo_input_left.clamp(i16::MIN as i32, i16::MAX as i32);
                    echo_input_right = echo_input_right.clamp(i16::MIN as i32, i16::MAX as i32);
                }
            }
            self.dsp_global_counter = if self.dsp_global_counter == 0 {
                30_719
            } else {
                self.dsp_global_counter - 1
            };
            let raw_main_left = mixed_left;
            let raw_main_right = mixed_right;
            mixed_left = ((mixed_left * i32::from(self.master_volume_left)) >> 7)
                .clamp(i16::MIN as i32, i16::MAX as i32);
            mixed_right = ((mixed_right * i32::from(self.master_volume_right)) >> 7)
                .clamp(i16::MIN as i32, i16::MAX as i32);
            let history_index = usize::from(self.fir_history_index);
            self.fir_history_left[history_index] = self.echo_left[self.echo_ring_index] >> 1;
            self.fir_history_right[history_index] = self.echo_right[self.echo_ring_index] >> 1;
            let mut filtered_left = 0i32;
            let mut filtered_right = 0i32;
            for tap in 0..8 {
                let index = (history_index + tap + 1) & 7;
                filtered_left += (i32::from(self.fir_history_left[index])
                    * i32::from(self.fir_coefficients[tap]))
                    >> 6;
                filtered_right += (i32::from(self.fir_history_right[index])
                    * i32::from(self.fir_coefficients[tap]))
                    >> 6;
                if tap == 6 {
                    filtered_left = i32::from(filtered_left as i16);
                    filtered_right = i32::from(filtered_right as i16);
                }
            }
            filtered_left = filtered_left.clamp(i16::MIN as i32, i16::MAX as i32) & !1;
            filtered_right = filtered_right.clamp(i16::MIN as i32, i16::MAX as i32) & !1;
            let dry_left = mixed_left;
            mixed_left += (filtered_left * i32::from(self.echo_mix_left)) >> 7;
            mixed_right += (filtered_right * i32::from(self.echo_mix_right)) >> 7;
            let echo_write_left = (echo_input_left
                + ((filtered_left * i32::from(self.echo_feedback)) >> 7))
                .clamp(i16::MIN as i32, i16::MAX as i32)
                & !1;
            let echo_write_right = (echo_input_right
                + ((filtered_right * i32::from(self.echo_feedback)) >> 7))
                .clamp(i16::MIN as i32, i16::MAX as i32)
                & !1;
            self.debug_mix_samples
                .0
                .push([filtered_left, mixed_left, dry_left, raw_main_left]);
            if self.dsp_flags & 0x20 == 0 {
                self.echo_left[self.echo_ring_index] = echo_write_left as i16;
                self.echo_right[self.echo_ring_index] = echo_write_right as i16;
            }
            self.fir_history_index = (self.fir_history_index + 1) & 7;
            self.echo_ring_index += 1;
            self.echo_remaining_samples = self.echo_remaining_samples.saturating_sub(1);
            if self.echo_remaining_samples == 0 {
                self.echo_remaining_samples = self.echo_delay_samples.max(1);
                self.echo_ring_index = 0;
            } else if self.echo_ring_index >= self.echo_left.len() {
                self.echo_ring_index = 0;
            }
            if self.dsp_flags & 0x40 != 0 {
                mixed_left = 0;
                mixed_right = 0;
            }
            self.advance_noise();
            self.dsp_rendered_samples = self.dsp_rendered_samples.saturating_add(1);
            let current_left = mixed_left.clamp(i16::MIN as i32, i16::MAX as i32) as i16;
            let current_right = mixed_right.clamp(i16::MIN as i32, i16::MAX as i32) as i16;
            let mixed_left = (i32::from(self.dsp_output_left)
                + ((semantic_dac_delta_left * i32::from(self.master_volume_left)) >> 7))
                .clamp(i16::MIN as i32, i16::MAX as i32) as i16;
            let mixed_right = (i32::from(self.dsp_output_right)
                + ((semantic_dac_delta_right * i32::from(self.master_volume_right)) >> 7))
                .clamp(i16::MIN as i32, i16::MAX as i32) as i16;
            self.dsp_output_left = current_left;
            self.dsp_output_right = current_right;
            self.dsp_output_raw_main_left = raw_main_left as i16;
            self.dsp_output_raw_main_right = raw_main_right as i16;
            self.dsp_output_filtered_left = filtered_left as i16;
            self.dsp_output_filtered_right = filtered_right as i16;
            self.dsp_output_echo_input_left = echo_input_left as i16;
            self.dsp_output_echo_input_right = echo_input_right as i16;
            for channel in 0..channels {
                let index = sample_index * channels + channel;
                if let Some(slot) = audio_buffer.get_mut(index) {
                    *slot = if channels == 1 {
                        ((i32::from(mixed_left) + i32::from(mixed_right)) / 2) as i16
                    } else if channel & 1 == 0 {
                        mixed_left
                    } else {
                        mixed_right
                    };
                }
            }
            self.poll_dsp_key_on_register();
        }

        // A hardware consumer can fall in the partial DSP cycle immediately
        // after this host buffer's final output sample. The audio for this
        // frame is complete, but those register latches are persistent state
        // for sample zero of the next callback and must not be discarded.
        while let Some(&(_, register, value)) = deferred_globals.get(deferred_index) {
            self.handle_global_parameter(register, value);
            deferred_index += 1;
        }
        while let Some(&(_, value)) = deferred_music_volumes.get(deferred_music_volume_index) {
            self.music_volume = value;
            deferred_music_volume_index += 1;
        }
        while let Some(event) = deferred_voice_events.get(deferred_voice_index) {
            self.apply_deferred_voice_event(event, sample_ram);
            deferred_voice_index += 1;
        }
    }

    fn advance_noise(&mut self) {
        let rate = DSP_ENVELOPE_RATE_VALUES[usize::from(self.dsp_flags & 0x1f)];
        if rate == 0 {
            return;
        }
        self.noise_counter = self.noise_counter.wrapping_add(1);
        if self.noise_counter >= rate {
            let sample = i32::from(self.noise_sample);
            let bit = (sample & 1) ^ ((sample >> 1) & 1);
            let shifted = ((sample >> 1) & 0x3fff) | (bit << 14);
            self.noise_sample = (((shifted & 0x7fff) << 1) as i16) >> 1;
            self.noise_counter = 0;
        }
    }

    fn advance_voice_durations(&mut self) {
        for voice in &mut self.voices {
            if !voice.active {
                continue;
            }
            if voice.remaining_frames != 0 {
                voice.remaining_frames = voice.remaining_frames.saturating_sub(1);
                if voice.remaining_frames == 0 {
                    voice.begin_release();
                }
            }
        }
    }

    fn advance_envelopes(&mut self) {
        for voice in &mut self.voices {
            voice.advance_envelope();
        }
    }

    fn advance_pitch_slides(&mut self) {
        for voice in &mut self.voices {
            if !voice.active || voice.pitch_slide_frames == 0 {
                continue;
            }
            if voice.pitch_slide_frames == 1 {
                voice.base_phase_step = voice.pitch_slide_target;
            } else {
                let current = i64::from(voice.base_phase_step);
                let target = i64::from(voice.pitch_slide_target);
                let delta = (target - current) / i64::from(voice.pitch_slide_frames);
                voice.base_phase_step = (current + delta).clamp(0, i64::from(u32::MAX)) as u32;
            }
            voice.phase_step = voice.base_phase_step;
            voice.pitch_slide_frames -= 1;
        }
    }
}

const ENVELOPE_SUSTAIN: u8 = 0;
const ENVELOPE_ATTACK: u8 = 1;
const ENVELOPE_DECAY: u8 = 2;
const ENVELOPE_RELEASE: u8 = 3;

#[path = "modern_audio/voice.rs"]
mod voice;
#[path = "modern_audio/brr_and_timing.rs"]
mod brr_and_timing;
use brr_and_timing::*;
use voice::*;

#[cfg(test)]
#[path = "modern_audio_tests.rs"]
mod tests;
