use crate::game_output::{
    AudioEvent, AudioEventFrame, AudioEventKind, AudioMusicCommand, AudioNoteOrigin,
    AudioRouteState, AudioSfxBank, DspWriteEvent, EngineAudioCommandBatch, MusicControlState,
    VoiceParameterKind,
};
use crate::modern_music_catalog::{notes_starting_in, packed_track, ModernMusicNote};
use crate::modern_music_globals::{
    events_in_cycle_range as music_global_events_in_cycle_range, output_sample_for_write,
};
use crate::modern_sfx_catalog::{
    lookup_sfx_program_for_context, sfx_program_hash, ModernSfxProgram, ModernSfxRuntimeContext,
    ModernSfxWaveform,
};
use crate::modern_sfx_dsp_catalog::{exact_sfx_dsp_step, ExactSfxDspStep};
use crate::modern_sfx_pitch_catalog::pitch_events as exact_sfx_pitch_events;

const SFX_SLOTS: usize = 7;
const MUSIC_NATIVE_FRAME_SAMPLES: u64 = 534;
const fn default_music_window_samples() -> u32 {
    MUSIC_NATIVE_FRAME_SAMPLES as u32
}
// The translated engine publishes its audio command batch at the end of the
// game frame. On hardware, the CPU-to-APU port write reaches the DSP half a
// scheduler tick before that boundary.
const ENGINE_AUDIO_COMMAND_PHASE_SAMPLES: i32 = -32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct PendingSfxStep {
    step: crate::modern_sfx_catalog::ModernSfxStep,
    exact: Option<ExactSfxDspStep>,
    #[serde(default)]
    engine_dsp_envelope: Option<[u8; 3]>,
    delay_after_previous: u8,
    #[serde(default)]
    preserve_existing_volume: bool,
    #[serde(default)]
    volume_via_parameters: bool,
    #[serde(default)]
    refresh_repeat_on_keyon: bool,
    #[serde(default)]
    preserve_inactive_pitch_latch: bool,
    #[serde(default)]
    engine_keyoff_owned: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct PendingSfxPitchChange {
    samples_remaining: u32,
    pitch_word: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct PendingSfxVolumeChange {
    samples_remaining: u32,
    left: i8,
    right: i8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Port3Id15Action {
    KeyOff {
        mask: u8,
        release: bool,
    },
    Chord {
        index: u8,
    },
    Voice3Note {
        pitch_word: u16,
        volume: i8,
        rate_counter: u16,
    },
    AuxVoice6Note {
        pitch_word: u16,
        rate_counter: u16,
        write_volume: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct PendingPort3Id15Action {
    samples_remaining: u32,
    action: Port3Id15Action,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Bank1Id1Action {
    KeyOff { release: bool },
    KeyOn { pitch_word: u16, volume: i8 },
    Pitch { pitch_word: u16 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct PendingBank1Id1Action {
    samples_remaining: u32,
    action: Bank1Id1Action,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Bank1Id45Action {
    KeyOff { release: bool },
    KeyOn,
    Pitch { pitch_word: u16 },
    PitchAndVolume { pitch_word: u16, volume: i8 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct PendingBank1Id45Action {
    samples_remaining: u32,
    action: Bank1Id45Action,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Bank1Id95Action {
    KeyOff {
        release: bool,
    },
    KeyOn {
        source: u8,
        adsr1: u8,
        adsr2: u8,
        pitch_word: u16,
        left: i8,
        right: i8,
        write_volume: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct PendingBank1Id95Action {
    samples_remaining: u32,
    action: Bank1Id95Action,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Bank1Id41Action {
    KeyOff {
        release: bool,
    },
    KeyOn {
        initial_pitch: u16,
        pitch_word: u16,
        volume: i8,
        rate_counter: u16,
    },
    Pitch {
        pitch_word: u16,
    },
    Volume {
        volume: i8,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct PendingBank1Id41Action {
    samples_remaining: u32,
    action: Bank1Id41Action,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Bank1Id60Action {
    KeyOff {
        release: bool,
    },
    KeyOn {
        pitch_word: u16,
        volume: i8,
        rate_counter: u16,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct PendingBank1Id60Action {
    samples_remaining: u32,
    action: Bank1Id60Action,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Bank2Id28Action {
    KeyOff { release: bool },
    KeyOn { pitch_word: u16, rate_counter: u16 },
    Pitch { pitch_word: u16 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct PendingBank2Id28Action {
    samples_remaining: u32,
    action: Bank2Id28Action,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Bank2Id9Action {
    KeyOff {
        release: bool,
    },
    KeyOn {
        initial_pitch: u16,
        pitch_word: u16,
        volume: i8,
    },
    Pitch {
        pitch_word: u16,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct PendingBank2Id9Action {
    samples_remaining: u32,
    action: Bank2Id9Action,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Bank2Id14Action {
    KeyOff { release: bool },
    KeyOn { pitch_word: u16, volume: i8 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct PendingBank2Id14Action {
    samples_remaining: u32,
    action: Bank2Id14Action,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Bank2Id11Action {
    KeyOff {
        release: bool,
    },
    KeyOn {
        initial_pitch: u16,
        pitch_word: u16,
        rate_counter: u16,
    },
    Pitch {
        pitch_word: u16,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct PendingBank2Id11Action {
    samples_remaining: u32,
    action: Bank2Id11Action,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct LoopingSfxVoice {
    step: crate::modern_sfx_catalog::ModernSfxStep,
    exact: ExactSfxDspStep,
    overflows_remaining: u16,
    active: bool,
    active_overflows: u16,
    gap_overflows: u16,
    #[serde(default = "default_infinite_sfx_retriggers")]
    retriggers_remaining: u8,
    #[serde(default)]
    retrigger_index: u8,
    #[serde(default)]
    staggered_chime: bool,
}

const fn default_infinite_sfx_retriggers() -> u8 {
    u8::MAX
}

const fn default_port3_id15_voices() -> [u8; 5] {
    [2, 3, 4, 5, 6]
}

const RISING_WARBLE_SECOND_PITCHES: [u16; 96] = [
    4732, 4660, 4584, 4512, 4440, 4368, 4300, 4232, 4164, 4096, 4032, 3968, 3904, 3844, 3780, 3724,
    3664, 3604, 3656, 3708, 3764, 3816, 3872, 3928, 3988, 4044, 3872, 3708, 3552, 3400, 3256, 3120,
    2984, 2860, 2944, 3028, 3120, 3208, 3304, 3400, 3500, 3604, 3476, 3352, 3232, 3120, 3008, 2900,
    2800, 2700, 2760, 2820, 2880, 2944, 3008, 3072, 3140, 3208, 3096, 2984, 2880, 2780, 2680, 2584,
    2492, 2404, 2456, 2512, 2564, 2624, 2680, 2740, 2800, 2860, 2760, 2660, 2564, 2476, 2388, 2300,
    2220, 2140, 2204, 2268, 2336, 2404, 2476, 2548, 2624, 2700, 2572, 2452, 2336, 2228, 2120, 2020,
];
const PORT2_ID30_FIRST_PITCHES: [u16; 5] = [3_104, 2_996, 2_894, 2_796, 2_700];
const PORT2_ID30_SECOND_PITCHES: [u16; 45] = [
    2_902, 2_944, 2_988, 3_030, 3_076, 3_120, 3_166, 3_212, 3_098, 2_988, 2_880, 2_780, 2_680,
    2_586, 2_494, 2_404, 2_494, 2_586, 2_680, 2_780, 2_880, 2_988, 3_098, 3_212, 3_098, 2_988,
    2_880, 2_780, 2_680, 2_586, 2_494, 2_404, 2_494, 2_586, 2_680, 2_780, 2_880, 2_988, 3_098,
    3_212, 3_030, 2_860, 2_700, 2_548, 2_404,
];
const PORT2_ID30_SECOND_VOLUMES: [(usize, i8); 5] =
    [(8, 28), (16, 25), (24, 22), (32, 18), (40, 9)];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ModernAudioSequenceStats {
    pub music_commands: u32,
    pub sfx_commands: u32,
    pub note_events: u32,
    pub envelope_events: u32,
    pub ignored_commands: u32,
    pub known_sfx_commands: u32,
    pub unknown_sfx_commands: u32,
    pub fallback_sfx_commands: u32,
    #[serde(default)]
    pub exact_sfx_steps: u32,
    pub program_hash: u32,
    #[serde(default)]
    pub known_sfx_programs: [u16; SFX_SLOTS],
    #[serde(default)]
    pub unknown_sfx_programs: [u16; SFX_SLOTS],
    #[serde(default)]
    pub known_sfx_program_count: u8,
    #[serde(default)]
    pub unknown_sfx_program_count: u8,
    #[serde(default)]
    pub active_voice_mask: u8,
    #[serde(default)]
    pub sfx_voice_mask_start: u8,
    #[serde(default)]
    pub sfx_voice_mask: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ModernAudioSequencer {
    last_music_track: u8,
    #[serde(default)]
    music_frame_position: u16,
    #[serde(default)]
    music_sample_position: u64,
    // Supplied by the host callback and deliberately excluded from snapshots:
    // the serialized cursor remains authoritative, while each callback
    // supplies the exact current and previous window lengths.
    #[serde(skip, default = "default_music_window_samples")]
    music_window_samples: u32,
    #[serde(skip, default = "default_music_window_samples")]
    previous_music_window_samples: u32,
    last_sfx: [u8; SFX_SLOTS],
    active_voice_mask: u8,
    #[serde(default)]
    music_voice_mask: u8,
    #[serde(default)]
    sfx_voice_mask: u8,
    #[serde(default)]
    sfx_voice_program: [u16; 8],
    #[serde(default)]
    voice_dsp_source: [u8; 8],
    #[serde(default)]
    persistent_sfx_pitch_words: [u16; 8],
    #[serde(default)]
    music_keyoff_frames_remaining: [u16; 8],
    #[serde(default)]
    music_keyoff_sample_offset: [u16; 8],
    #[serde(default)]
    music_keyoff_phase: [u8; 8],
    #[serde(default)]
    voice_frames_remaining: [u16; 8],
    #[serde(default)]
    pending_voice_steps: [Vec<PendingSfxStep>; 8],
    #[serde(default)]
    sfx_keyoff_samples_remaining: [u32; 8],
    #[serde(default)]
    sfx_ownership_samples_remaining: [u32; 8],
    #[serde(default)]
    sfx_release_pending_mask: u8,
    #[serde(default)]
    sfx_ownership_release_overflows: [u8; 8],
    #[serde(default)]
    sfx_release_overflows_remaining: [u8; 8],
    #[serde(default)]
    sfx_keyoff_starts_ownership_mask: u8,
    #[serde(default)]
    pending_sfx_pitch_changes: [Vec<PendingSfxPitchChange>; 8],
    #[serde(default)]
    pending_sfx_volume_changes: [Vec<PendingSfxVolumeChange>; 8],
    #[serde(default)]
    sfx_voice_activation_count: [u8; 8],
    #[serde(default)]
    secondary_sfx_keyoff_samples_remaining: [u32; 8],
    #[serde(default)]
    rising_warble_long_pattern: [bool; 8],
    #[serde(default)]
    rising_warble_retrigger_samples_remaining: [u32; 8],
    #[serde(default)]
    rising_warble_command_clock: Option<(u8, u8)>,
    #[serde(default)]
    bank1_id29_voice7_hold_frames: u8,
    #[serde(skip)]
    frame_warble_pitch_events: Vec<(u8, i32, u16)>,
    #[serde(skip)]
    frame_warble_volume_events: Vec<(u8, i32, i8, i8)>,
    #[serde(default)]
    looping_sfx_voices: [Option<LoopingSfxVoice>; 8],
    #[serde(default)]
    previous_sfx_clock: Option<(u8, u8)>,
    #[serde(default)]
    semantic_sfx_pending_steps: [Vec<PendingSfxStep>; 8],
    #[serde(default)]
    semantic_sfx_repeat_steps: [Option<PendingSfxStep>; 8],
    #[serde(default)]
    semantic_pitch_latch_mask: u8,
    #[serde(default)]
    engine_automated_sfx_volume_mask: u8,
    #[serde(default)]
    semantic_bank1_command_voice: Option<u8>,
    #[serde(default)]
    semantic_bank2_command_voice: Option<u8>,
    #[serde(skip)]
    port23_id36_cluster_command: bool,
    #[serde(default)]
    port23_id36_cluster_active: bool,
    #[serde(default)]
    port23_id36_voice7_keyoffs: [u32; 2],
    #[serde(default)]
    port23_id36_voice7_retrigger: u32,
    #[serde(default)]
    port23_id36_voice6_final_keyoff: u32,
    #[serde(default)]
    port23_id36_voice7_late_keyoffs: [u32; 3],
    #[serde(default)]
    port23_id36_voice7_late_retrigger: u32,
    #[serde(default)]
    port23_id36_voice6_owned: bool,
    #[serde(default)]
    port23_id36_voice7_owned: bool,
    #[serde(skip)]
    frame_port23_id36_voice7_retrigger: bool,
    #[serde(default)]
    pending_port3_id15_actions: Vec<PendingPort3Id15Action>,
    #[serde(default)]
    port3_id15_owned_mask: u8,
    #[serde(default)]
    port3_id15_active: bool,
    #[serde(default)]
    port3_id15_voice3_volume: i8,
    #[serde(default = "default_port3_id15_voices")]
    port3_id15_voices: [u8; 5],
    #[serde(default)]
    pending_bank1_id1_actions: Vec<PendingBank1Id1Action>,
    #[serde(default)]
    bank1_id1_active: bool,
    #[serde(default)]
    pending_bank1_id45_actions: Vec<PendingBank1Id45Action>,
    #[serde(default)]
    bank1_id45_active: bool,
    #[serde(default)]
    bank1_id45_voice: u8,
    #[serde(default)]
    pending_bank1_id95_actions: Vec<PendingBank1Id95Action>,
    #[serde(default)]
    bank1_id95_active: bool,
    #[serde(default)]
    bank1_id95_voice: u8,
    #[serde(default)]
    pending_bank1_id41_actions: Vec<PendingBank1Id41Action>,
    #[serde(default)]
    bank1_id41_active: bool,
    #[serde(default)]
    pending_bank1_id60_actions: Vec<PendingBank1Id60Action>,
    #[serde(default)]
    bank1_id60_active: bool,
    #[serde(default)]
    pending_bank2_id28_actions: Vec<PendingBank2Id28Action>,
    #[serde(default)]
    bank2_id28_active: bool,
    #[serde(default)]
    pending_bank2_id9_actions: Vec<PendingBank2Id9Action>,
    #[serde(default)]
    bank2_id9_active: bool,
    #[serde(default)]
    bank2_id9_voice: u8,
    #[serde(default)]
    pending_bank2_id14_actions: Vec<PendingBank2Id14Action>,
    #[serde(default)]
    bank2_id14_active: bool,
    #[serde(default)]
    bank2_id14_voice: u8,
    #[serde(default)]
    pending_bank2_id11_actions: Vec<PendingBank2Id11Action>,
    #[serde(default)]
    bank2_id11_active: bool,
    #[serde(default)]
    bank2_id11_voice: u8,
    #[serde(default)]
    engine_receipt_mode: bool,
    #[serde(default)]
    music_echo_mask: u8,
    #[serde(default = "default_music_master_volume")]
    music_master_volume: u16,
    #[serde(default)]
    music_master_fade_ticks: u8,
    #[serde(default)]
    music_master_fade_add: i16,
    #[serde(default)]
    saved_music_master_volume: u8,
    #[serde(default = "default_music_tempo")]
    music_tempo: u8,
    #[serde(default)]
    music_tempo_accum: u8,
    #[serde(default)]
    last_music_control_command: u8,
    #[serde(default)]
    dsp_timer_cycles: u8,
    #[serde(default)]
    sfx_timer_accum: u8,
    #[serde(default)]
    sfx_clock_epoch: u32,
    #[serde(default)]
    timer_initialized: bool,
    last_stats: ModernAudioSequenceStats,
}

impl Default for ModernAudioSequencer {
    fn default() -> Self {
        Self {
            last_music_track: 0,
            music_frame_position: 0,
            music_sample_position: 0,
            music_window_samples: default_music_window_samples(),
            previous_music_window_samples: default_music_window_samples(),
            last_sfx: [0; SFX_SLOTS],
            active_voice_mask: 0,
            music_voice_mask: 0,
            sfx_voice_mask: 0,
            sfx_voice_program: [0; 8],
            voice_dsp_source: [0; 8],
            persistent_sfx_pitch_words: [0; 8],
            music_keyoff_frames_remaining: [0; 8],
            music_keyoff_sample_offset: [0; 8],
            music_keyoff_phase: [0; 8],
            voice_frames_remaining: [0; 8],
            pending_voice_steps: std::array::from_fn(|_| Vec::new()),
            sfx_keyoff_samples_remaining: [0; 8],
            sfx_ownership_samples_remaining: [0; 8],
            sfx_release_pending_mask: 0,
            sfx_ownership_release_overflows: [0; 8],
            sfx_release_overflows_remaining: [0; 8],
            sfx_keyoff_starts_ownership_mask: 0,
            pending_sfx_pitch_changes: std::array::from_fn(|_| Vec::new()),
            pending_sfx_volume_changes: std::array::from_fn(|_| Vec::new()),
            sfx_voice_activation_count: [0; 8],
            secondary_sfx_keyoff_samples_remaining: [0; 8],
            rising_warble_long_pattern: [false; 8],
            rising_warble_retrigger_samples_remaining: [0; 8],
            rising_warble_command_clock: None,
            bank1_id29_voice7_hold_frames: 0,
            frame_warble_pitch_events: Vec::new(),
            frame_warble_volume_events: Vec::new(),
            looping_sfx_voices: [None; 8],
            previous_sfx_clock: None,
            semantic_sfx_pending_steps: std::array::from_fn(|_| Vec::new()),
            semantic_sfx_repeat_steps: [None; 8],
            semantic_pitch_latch_mask: 0,
            engine_automated_sfx_volume_mask: 0,
            semantic_bank1_command_voice: None,
            semantic_bank2_command_voice: None,
            port23_id36_cluster_command: false,
            port23_id36_cluster_active: false,
            port23_id36_voice7_keyoffs: [0; 2],
            port23_id36_voice7_retrigger: 0,
            port23_id36_voice6_final_keyoff: 0,
            port23_id36_voice7_late_keyoffs: [0; 3],
            port23_id36_voice7_late_retrigger: 0,
            port23_id36_voice6_owned: false,
            port23_id36_voice7_owned: false,
            frame_port23_id36_voice7_retrigger: false,
            pending_port3_id15_actions: Vec::new(),
            port3_id15_owned_mask: 0,
            port3_id15_active: false,
            port3_id15_voice3_volume: 0,
            port3_id15_voices: default_port3_id15_voices(),
            pending_bank1_id1_actions: Vec::new(),
            bank1_id1_active: false,
            pending_bank1_id45_actions: Vec::new(),
            bank1_id45_active: false,
            bank1_id45_voice: 0,
            pending_bank1_id95_actions: Vec::new(),
            bank1_id95_active: false,
            bank1_id95_voice: 0,
            pending_bank1_id41_actions: Vec::new(),
            bank1_id41_active: false,
            pending_bank1_id60_actions: Vec::new(),
            bank1_id60_active: false,
            pending_bank2_id28_actions: Vec::new(),
            bank2_id28_active: false,
            pending_bank2_id9_actions: Vec::new(),
            bank2_id9_active: false,
            bank2_id9_voice: 0,
            pending_bank2_id14_actions: Vec::new(),
            bank2_id14_active: false,
            bank2_id14_voice: 0,
            pending_bank2_id11_actions: Vec::new(),
            bank2_id11_active: false,
            bank2_id11_voice: 0,
            engine_receipt_mode: false,
            music_echo_mask: 0,
            music_master_volume: default_music_master_volume(),
            music_master_fade_ticks: 0,
            music_master_fade_add: 0,
            saved_music_master_volume: 0,
            music_tempo: default_music_tempo(),
            music_tempo_accum: 0,
            last_music_control_command: 0,
            dsp_timer_cycles: 0,
            sfx_timer_accum: 0,
            sfx_clock_epoch: 0,
            timer_initialized: false,
            last_stats: ModernAudioSequenceStats::default(),
        }
    }
}

#[path = "modern_audio_sequence/music.rs"]
mod music;
#[path = "modern_audio_sequence/sfx_actions.rs"]
mod sfx_actions;
#[path = "modern_audio_sequence/emission.rs"]
mod emission;
#[path = "modern_audio_sequence/reconcile_and_steps.rs"]
mod reconcile_and_steps;
#[path = "modern_audio_sequence/timing_helpers.rs"]
mod timing_helpers;
use timing_helpers::*;

#[cfg(test)]
#[path = "modern_audio_sequence_tests.rs"]
mod tests;
