//! Hardware data structures for the native Zelda 3 port (PPU, DMA/HDMA, and SPC700 APU).

#![cfg_attr(not(test), allow(dead_code))]

pub use zelda3_debug_env as debug_env;

pub const WRAM_SIZE: usize = 0x20000;

pub mod apu;
pub mod consts;
mod cycle_spc700;
pub mod dma;
pub mod ppu;
pub mod snes9x_apu_clock;
pub mod snes9x_apu_timing;
pub mod snes9x_dsp_phase;

#[cfg(test)]
mod test_bootstrap_fixture;
#[cfg(test)]
pub(crate) mod test_util;

pub use apu::{ApuHostPortProbe, ApuHostPortProbeError, ApuHostPortTiming, ApuHostPortTimingError};
pub use dma::{DmaChannel, DmaState};
pub use ppu::PpuState;
pub use snes9x_apu_clock::{
    Snes9xApuClockCheckpoint, Snes9xApuClockError, Snes9xApuClockState,
    SNES9X_NTSC_APU_CLOCK_DENOMINATOR, SNES9X_NTSC_APU_CLOCK_NUMERATOR,
};
pub use snes9x_apu_timing::{Snes9xApuTiming, Snes9xApuTimingCheckpoint, Snes9xApuTimingError};
pub use snes9x_dsp_phase::{
    Snes9xDspCheckpointError, Snes9xDspClockReceipt, Snes9xDspCompositeCheckpoint,
    Snes9xDspEnvelopeMode, Snes9xDspInterpolationMode, Snes9xDspPhaseMachine, Snes9xDspPhaseState,
    Snes9xDspSuboperation, Snes9xDspVoiceState,
};
