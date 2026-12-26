//! APU/SPC/DSP register surface. Port of `zelda3/snes/apu.c`,
//! `zelda3/snes/spc.c`, and the Rust-side `zelda3/snes/dsp.c` audio core.

use crate::cycle_spc700::{Smp, SmpBus, SmpCoroutineState, SmpState};
pub use crate::cycle_spc700::{
    SmpMicroStepResult, Snes9xSmpCoroutineCheckpoint, Snes9xSmpCoroutineCheckpointError,
    UnsupportedSmpMicroStep,
};
use crate::snes9x_dsp_phase::{
    Snes9xDspCheckpointError, Snes9xDspPhaseMachine, Snes9xDspPhaseState,
};

mod host_port_probe;
pub use host_port_probe::{
    ApuHostPortProbe, ApuHostPortProbeError, ApuHostPortTiming, ApuHostPortTimingError,
};

const BOOT_ROM: [u8; 0x40] = [
    0xcd, 0xef, 0xbd, 0xe8, 0x00, 0xc6, 0x1d, 0xd0, 0xfc, 0x8f, 0xaa, 0xf4, 0x8f, 0xbb, 0xf5, 0x78,
    0xcc, 0xf4, 0xd0, 0xfb, 0x2f, 0x19, 0xeb, 0xf4, 0xd0, 0xfc, 0x7e, 0xf4, 0xd0, 0x0b, 0xe4, 0xf5,
    0xcb, 0xf4, 0xd7, 0x00, 0xfc, 0xd0, 0xf3, 0xab, 0x01, 0x10, 0xef, 0x7e, 0xf4, 0x10, 0xeb, 0xba,
    0xf6, 0xda, 0x00, 0xba, 0xf4, 0xc4, 0xf4, 0xdd, 0x5d, 0xd0, 0xdb, 0x1f, 0x00, 0x00, 0xc0, 0xff,
];

const SPC_CYCLES_PER_OPCODE: [u8; 256] = [
    2, 8, 4, 5, 3, 4, 3, 6, 2, 6, 5, 4, 5, 4, 6, 8, 2, 8, 4, 5, 4, 5, 5, 6, 5, 5, 6, 5, 2, 2, 4, 6,
    2, 8, 4, 5, 3, 4, 3, 6, 2, 6, 5, 4, 5, 4, 5, 4, 2, 8, 4, 5, 4, 5, 5, 6, 5, 5, 6, 5, 2, 2, 3, 8,
    2, 8, 4, 5, 3, 4, 3, 6, 2, 6, 4, 4, 5, 4, 6, 6, 2, 8, 4, 5, 4, 5, 5, 6, 5, 5, 4, 5, 2, 2, 4, 3,
    2, 8, 4, 5, 3, 4, 3, 6, 2, 6, 4, 4, 5, 4, 5, 5, 2, 8, 4, 5, 4, 5, 5, 6, 5, 5, 5, 5, 2, 2, 3, 6,
    2, 8, 4, 5, 3, 4, 3, 6, 2, 6, 5, 4, 5, 2, 4, 5, 2, 8, 4, 5, 4, 5, 5, 6, 5, 5, 5, 5, 2, 2, 12,
    5, 2, 8, 4, 5, 3, 4, 3, 6, 2, 6, 4, 4, 5, 2, 4, 4, 2, 8, 4, 5, 4, 5, 5, 6, 5, 5, 5, 5, 2, 2, 3,
    4, 2, 8, 4, 5, 4, 5, 4, 7, 2, 5, 6, 4, 5, 2, 4, 9, 2, 8, 4, 5, 5, 6, 6, 7, 4, 5, 5, 5, 2, 2, 6,
    3, 2, 8, 4, 5, 3, 4, 3, 6, 2, 4, 5, 3, 4, 3, 4, 3, 2, 8, 4, 5, 4, 5, 5, 6, 3, 4, 5, 4, 2, 2, 4,
    3,
];

mod dsp;
pub use dsp::{dsp_gaussian_interpolate, DspChannel, DspState, DSP_SAVELOAD_SIZE};
use dsp::{get_u32, put_u32};

pub const SPC_SAVELOAD_SIZE: usize = 15;
pub const APU_SAVELOAD_PREFIX_SIZE: usize = 65_576;

#[derive(Debug, Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub struct ApuTimer {
    pub cycles: u8,
    pub divider: u8,
    pub target: u8,
    pub counter: u8,
    pub enabled: bool,
}

#[derive(Debug, Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub struct SpcState {
    pub a: u8,
    pub x: u8,
    pub y: u8,
    pub sp: u8,
    pub pc: u16,
    pub c: bool,
    pub z: bool,
    pub v: bool,
    pub n: bool,
    pub i: bool,
    pub h: bool,
    pub p: bool,
    pub b: bool,
    pub stopped: bool,
    pub cycles_used: u8,
}

impl SpcState {
    /// Byte layout used by C `spc_saveload`.
    pub fn save_c_saveload(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(SPC_SAVELOAD_SIZE);
        out.push(self.a);
        out.push(self.x);
        out.push(self.y);
        out.push(self.sp);
        out.extend_from_slice(&self.pc.to_le_bytes());
        out.push(self.c as u8);
        out.push(self.z as u8);
        out.push(self.v as u8);
        out.push(self.n as u8);
        out.push(self.i as u8);
        out.push(self.h as u8);
        out.push(self.p as u8);
        out.push(self.b as u8);
        out.push(self.stopped as u8);
        debug_assert_eq!(out.len(), SPC_SAVELOAD_SIZE);
        out
    }

    pub fn load_c_saveload(&mut self, data: &[u8]) -> Result<(), String> {
        if data.len() != SPC_SAVELOAD_SIZE {
            return Err(format!(
                "invalid SPC saveload size {}, expected {}",
                data.len(),
                SPC_SAVELOAD_SIZE
            ));
        }
        self.a = data[0];
        self.x = data[1];
        self.y = data[2];
        self.sp = data[3];
        self.pc = u16::from_le_bytes([data[4], data[5]]);
        self.c = data[6] != 0;
        self.z = data[7] != 0;
        self.v = data[8] != 0;
        self.n = data[9] != 0;
        self.i = data[10] != 0;
        self.h = data[11] != 0;
        self.p = data[12] != 0;
        self.b = data[13] != 0;
        self.stopped = data[14] != 0;
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, serde::Serialize)]
pub struct SpcInstructionTrace {
    pub cycle: u32,
    pub pc: u16,
    pub opcode: u8,
    pub operands: [u8; 2],
    pub a: u8,
    pub x: u8,
    pub y: u8,
    pub sp: u8,
    pub p: bool,
    pub direct_page_0_3: [u8; 4],
    pub direct_page_4_7: [u8; 4],
    pub direct_page_8_11: [u8; 4],
    pub input_ports: [u8; 4],
    pub timer0_cycles: u8,
    pub timer0_divider: u8,
    pub timer0_counter: u8,
    pub timers: [ApuTimer; 3],
    pub driver_40_5f: [u8; 32],
    /// (local cycle, write flag, address, value), in bus order.
    pub mmio: [[u32; 4]; 4],
    pub mmio_count: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SpcBusTraceEvent {
    kind: u8,
    address: i32,
    value: i32,
    clocks: u8,
    clock_before: u32,
    clock_after: u32,
}

/// Samples produced while an opt-in Snes9x DSP synchronization drains its
/// pending clocks. Taking a receipt transfers publication ownership: a second
/// take cannot return the same sample again.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Snes9xDspSampleReceipt {
    pub samples: Vec<[i16; 2]>,
}

#[derive(Clone, Debug)]
struct Snes9xDspSidecar {
    machine: Snes9xDspPhaseMachine,
    pending_clocks: i32,
    unpublished_samples: Vec<[i16; 2]>,
}

impl Snes9xDspSidecar {
    fn power_on() -> Self {
        Self {
            machine: Snes9xDspPhaseMachine::power_on(),
            pending_clocks: 0,
            unpublished_samples: Vec::new(),
        }
    }
}

/// Versioned opt-in continuation for the source-exact SMP/DSP path.
///
/// `ApuState` remains the stable legacy machine serialization. This sidecar
/// carries the Snes9x coroutine, exact DSP pipeline, its shared RAM image, and
/// samples not yet transferred to an audio sink.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Snes9xApuCoroutineCheckpoint {
    version: u8,
    smp: Snes9xSmpCoroutineCheckpoint,
    dsp: Snes9xDspPhaseState,
    shared_apu_ram: Vec<u8>,
    machine_identity: Vec<u8>,
    scheduled_input_port_writes: Vec<(u32, u8, u8)>,
    unpublished_samples: Vec<[i16; 2]>,
}

impl Snes9xApuCoroutineCheckpoint {
    pub const fn pending_dsp_clocks(&self) -> i32 {
        self.smp.dsp_clock
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Snes9xApuCoroutineCheckpointError {
    #[error("unsupported Snes9x APU coroutine checkpoint version {version}")]
    Version { version: u8 },
    #[error("Snes9x APU coroutine checkpoint RAM has length {actual}, expected 65536")]
    SharedApuRamLength { actual: usize },
    #[error("Snes9x DSP clock debt {clocks} is negative")]
    NegativeDspClock { clocks: i32 },
    #[error("Snes9x APU sidecar does not belong to this serialized APU machine")]
    MachineIdentityMismatch,
    #[error("scheduled Snes9x APU input event {index} is earlier than its predecessor")]
    ScheduledInputPortOrder { index: usize },
    #[error("scheduled Snes9x APU input event {index} uses invalid port {port}")]
    ScheduledInputPort { index: usize, port: u8 },
    #[error("bootstrap-only SMP checkpoint cannot capture or replace progressed DSP state")]
    BootstrapCheckpointAfterDspSync,
    #[error(transparent)]
    Smp(#[from] Snes9xSmpCoroutineCheckpointError),
    #[error(transparent)]
    Dsp(#[from] Snes9xDspCheckpointError),
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ApuState {
    pub ram: Vec<u8>,
    pub dsp_regs: Vec<u8>,
    pub dsp: DspState,
    pub out_ports: [u8; 4],
    pub in_ports: [u8; 6],
    pub rom_readable: bool,
    pub dsp_adr: u8,
    pub cycles: u32,
    pub timer: [ApuTimer; 3],
    pub spc: SpcState,
    #[serde(skip)]
    smp_coroutine: SmpCoroutineState,
    #[serde(skip)]
    snes9x_dsp: Option<Snes9xDspSidecar>,
    pub cpu_cycles_left: u8,
    pub dsp_write_history: Vec<(u8, u8)>,
    #[serde(skip)]
    pub debug_dsp_write_trace: Option<Vec<(u32, u8, u8)>>,
    #[serde(skip)]
    pub debug_spc_instruction_trace: Option<Vec<SpcInstructionTrace>>,
    #[serde(skip)]
    debug_spc_bus_trace: Option<Vec<SpcBusTraceEvent>>,
    #[serde(skip)]
    scheduled_input_port_writes: Vec<(u32, u8, u8)>,
}

impl Default for ApuState {
    fn default() -> Self {
        Self {
            ram: vec![0; 0x10000],
            dsp_regs: vec![0; 0x80],
            dsp: DspState::default(),
            out_ports: [0; 4],
            in_ports: [0; 6],
            rom_readable: true,
            dsp_adr: 0,
            cycles: 0,
            timer: [ApuTimer::default(); 3],
            spc: SpcState::default(),
            smp_coroutine: SmpCoroutineState::default(),
            snes9x_dsp: None,
            cpu_cycles_left: 7,
            dsp_write_history: Vec::new(),
            debug_dsp_write_trace: None,
            debug_spc_instruction_trace: None,
            debug_spc_bus_trace: None,
            scheduled_input_port_writes: Vec::new(),
        }
    }
}

impl ApuState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self) {
        self.rom_readable = true;
        self.spc_reset();
        self.dsp.reset();
        self.ram.fill(0);
        self.dsp_regs.clone_from(&self.dsp.ram);
        self.dsp_adr = 0;
        self.cycles = 0;
        self.in_ports = [0; 6];
        self.out_ports = [0; 4];
        self.timer = [ApuTimer::default(); 3];
        self.smp_coroutine = SmpCoroutineState::default();
        self.snes9x_dsp = None;
        self.cpu_cycles_left = 7;
        self.dsp_write_history.clear();
        if let Some(trace) = self.debug_dsp_write_trace.as_mut() {
            trace.clear();
        }
        if let Some(trace) = self.debug_spc_instruction_trace.as_mut() {
            trace.clear();
        }
        if let Some(trace) = self.debug_spc_bus_trace.as_mut() {
            trace.clear();
        }
        self.scheduled_input_port_writes.clear();
    }

    /// Reset into pinned Snes9x's SMP coroutine state for an isolated timing
    /// shadow. The normal C-port `reset` remains unchanged.
    pub fn reset_snes9x_coroutine(&mut self) {
        self.reset();
        self.spc.sp = 0xef;
        self.spc.z = true;
        self.cpu_cycles_left = 0;
        self.smp_coroutine = SmpCoroutineState::enabled();
        self.snes9x_dsp = Some(Snes9xDspSidecar::power_on());
    }

    /// Capture the opt-in SMP continuation as a timing sidecar, separate from
    /// the stable `ApuState`/`Snes` machine serialization layout.
    pub(crate) fn capture_snes9x_coroutine_checkpoint(
        &self,
    ) -> Option<Snes9xSmpCoroutineCheckpoint> {
        if self.snes9x_dsp.as_ref().is_some_and(|sidecar| {
            sidecar.machine != Snes9xDspPhaseMachine::power_on()
                || !sidecar.unpublished_samples.is_empty()
        }) {
            return None;
        }
        self.smp_coroutine.checkpoint().map(|mut checkpoint| {
            checkpoint.dsp_clock = self
                .snes9x_dsp
                .as_ref()
                .map_or(0, |sidecar| sidecar.pending_clocks);
            checkpoint
        })
    }

    /// Restore the legacy bootstrap-only SMP continuation. This is exact only
    /// before the first DSP synchronization; post-DSP persistence must use
    /// `restore_snes9x_apu_coroutine_checkpoint`.
    pub(crate) fn restore_snes9x_coroutine_checkpoint(
        &mut self,
        checkpoint: Snes9xSmpCoroutineCheckpoint,
    ) -> Result<(), Snes9xApuCoroutineCheckpointError> {
        SmpCoroutineState::validate_checkpoint(&checkpoint)?;
        if checkpoint.dsp_clock < 0 {
            return Err(Snes9xApuCoroutineCheckpointError::NegativeDspClock {
                clocks: checkpoint.dsp_clock,
            });
        }
        if self.snes9x_dsp.as_ref().is_some_and(|sidecar| {
            sidecar.machine != Snes9xDspPhaseMachine::power_on()
                || !sidecar.unpublished_samples.is_empty()
        }) {
            return Err(Snes9xApuCoroutineCheckpointError::BootstrapCheckpointAfterDspSync);
        }
        let sidecar = self
            .snes9x_dsp
            .get_or_insert_with(Snes9xDspSidecar::power_on);
        sidecar.pending_clocks = checkpoint.dsp_clock;
        self.smp_coroutine =
            SmpCoroutineState::restore(checkpoint).expect("SMP checkpoint was validated");
        Ok(())
    }

    /// Capture the complete source-exact sidecar together with the sole shared
    /// APU RAM image. Unlike the legacy coroutine checkpoint, this can resume
    /// after the DSP pipeline has already synchronized.
    pub fn capture_snes9x_apu_coroutine_checkpoint(&self) -> Option<Snes9xApuCoroutineCheckpoint> {
        let sidecar = self.snes9x_dsp.as_ref()?;
        let mut smp = self.smp_coroutine.checkpoint()?;
        smp.dsp_clock = sidecar.pending_clocks;
        Some(Snes9xApuCoroutineCheckpoint {
            version: 1,
            smp,
            dsp: sidecar.machine.checkpoint(),
            shared_apu_ram: self.ram.clone(),
            machine_identity: self.snes9x_machine_identity(),
            scheduled_input_port_writes: self.scheduled_input_port_writes.clone(),
            unpublished_samples: sidecar.unpublished_samples.clone(),
        })
    }

    /// Restore a complete source-exact continuation without changing the
    /// legacy `ApuState` serialization layout.
    pub fn restore_snes9x_apu_coroutine_checkpoint(
        &mut self,
        checkpoint: Snes9xApuCoroutineCheckpoint,
    ) -> Result<(), Snes9xApuCoroutineCheckpointError> {
        SmpCoroutineState::validate_checkpoint(&checkpoint.smp)?;
        if checkpoint.version != 1 {
            return Err(Snes9xApuCoroutineCheckpointError::Version {
                version: checkpoint.version,
            });
        }
        if checkpoint.shared_apu_ram.len() != 0x10000 {
            return Err(Snes9xApuCoroutineCheckpointError::SharedApuRamLength {
                actual: checkpoint.shared_apu_ram.len(),
            });
        }
        if checkpoint.smp.dsp_clock < 0 {
            return Err(Snes9xApuCoroutineCheckpointError::NegativeDspClock {
                clocks: checkpoint.smp.dsp_clock,
            });
        }
        for (index, event) in checkpoint.scheduled_input_port_writes.iter().enumerate() {
            if event.1 > 3 {
                return Err(Snes9xApuCoroutineCheckpointError::ScheduledInputPort {
                    index,
                    port: event.1,
                });
            }
            if index != 0 && checkpoint.scheduled_input_port_writes[index - 1].0 > event.0 {
                return Err(Snes9xApuCoroutineCheckpointError::ScheduledInputPortOrder { index });
            }
        }
        if self.ram != checkpoint.shared_apu_ram
            || self.snes9x_machine_identity() != checkpoint.machine_identity
        {
            return Err(Snes9xApuCoroutineCheckpointError::MachineIdentityMismatch);
        }
        let machine = Snes9xDspPhaseMachine::from_checkpoint(checkpoint.dsp)?;
        let coroutine =
            SmpCoroutineState::restore(checkpoint.smp).expect("SMP checkpoint was validated");
        self.ram = checkpoint.shared_apu_ram;
        self.scheduled_input_port_writes = checkpoint.scheduled_input_port_writes;
        self.smp_coroutine = coroutine;
        self.snes9x_dsp = Some(Snes9xDspSidecar {
            machine,
            pending_clocks: checkpoint.smp.dsp_clock,
            unpublished_samples: checkpoint.unpublished_samples,
        });
        Ok(())
    }

    fn snes9x_machine_identity(&self) -> Vec<u8> {
        let mut identity = Vec::with_capacity(64);
        identity.extend_from_slice(&self.out_ports);
        identity.extend_from_slice(&self.in_ports);
        identity.push(self.rom_readable as u8);
        identity.push(self.dsp_adr);
        identity.extend_from_slice(&self.cycles.to_le_bytes());
        for timer in self.timer {
            identity.extend_from_slice(&[
                timer.cycles,
                timer.divider,
                timer.target,
                timer.counter,
                timer.enabled as u8,
            ]);
        }
        identity.extend_from_slice(&[self.spc.a, self.spc.x, self.spc.y, self.spc.sp]);
        identity.extend_from_slice(&self.spc.pc.to_le_bytes());
        identity.extend_from_slice(&[
            self.spc.c as u8,
            self.spc.z as u8,
            self.spc.v as u8,
            self.spc.n as u8,
            self.spc.i as u8,
            self.spc.h as u8,
            self.spc.p as u8,
            self.spc.b as u8,
            self.spc.stopped as u8,
            self.spc.cycles_used,
            self.cpu_cycles_left,
        ]);
        identity
    }

    /// Transfer every sample emitted by prior exact DSP synchronizations.
    pub fn take_snes9x_dsp_samples(&mut self) -> Snes9xDspSampleReceipt {
        Snes9xDspSampleReceipt {
            samples: self.snes9x_dsp.as_mut().map_or_else(Vec::new, |sidecar| {
                std::mem::take(&mut sidecar.unpublished_samples)
            }),
        }
    }

    /// Import the instruction-boundary SMP portion of a Snes9x 1.63 `SND`
    /// snapshot block. This is an offline parity diagnostic: it lets the Rust
    /// SPC700/timer core and Snes9x continue from identical state without
    /// importing Snes9x's DSP renderer.
    pub fn load_snes9x_1_63_smp_state(&mut self, snd: &[u8]) -> Result<(), String> {
        const RAM_BYTES: usize = 0x10000;
        const SMP_INT_COUNT: usize = 41;
        const SMP_BYTES: usize = RAM_BYTES + SMP_INT_COUNT * 4;
        if snd.len() < SMP_BYTES {
            return Err(format!(
                "Snes9x SND block has {} bytes, expected at least {SMP_BYTES}",
                snd.len()
            ));
        }

        self.ram[..RAM_BYTES].copy_from_slice(&snd[..RAM_BYTES]);
        let mut cursor = RAM_BYTES;
        let next = |cursor: &mut usize| {
            let value = u32::from_le_bytes(snd[*cursor..*cursor + 4].try_into().unwrap());
            *cursor += 4;
            value
        };

        let _clock = next(&mut cursor);
        let _opcode_number = next(&mut cursor);
        let opcode_cycle = next(&mut cursor);
        if opcode_cycle != 0 {
            return Err(format!(
                "Snes9x SMP snapshot is mid-instruction at opcode cycle {opcode_cycle}"
            ));
        }
        self.spc.pc = next(&mut cursor) as u16;
        self.spc.sp = next(&mut cursor) as u8;
        self.spc.a = next(&mut cursor) as u8;
        self.spc.x = next(&mut cursor) as u8;
        self.spc.y = next(&mut cursor) as u8;
        self.spc.n = next(&mut cursor) != 0;
        self.spc.v = next(&mut cursor) != 0;
        self.spc.p = next(&mut cursor) != 0;
        self.spc.b = next(&mut cursor) != 0;
        self.spc.h = next(&mut cursor) != 0;
        self.spc.i = next(&mut cursor) != 0;
        self.spc.z = next(&mut cursor) != 0;
        self.spc.c = next(&mut cursor) != 0;
        self.spc.stopped = false;
        self.spc.cycles_used = 0;
        self.smp_coroutine = SmpCoroutineState::default();
        self.snes9x_dsp = None;
        self.rom_readable = next(&mut cursor) != 0;
        self.dsp_adr = next(&mut cursor) as u8;
        self.in_ports[4] = next(&mut cursor) as u8;
        self.in_ports[5] = next(&mut cursor) as u8;

        for (timer_index, frequency) in [128u8, 128, 16].into_iter().enumerate() {
            let enabled = next(&mut cursor) != 0;
            let target = next(&mut cursor) as u8;
            let stage1_ticks = next(&mut cursor) as u8;
            let stage2_ticks = next(&mut cursor) as u8;
            let stage3_ticks = next(&mut cursor) as u8;
            self.timer[timer_index] = ApuTimer {
                cycles: frequency.wrapping_sub(stage1_ticks),
                divider: stage2_ticks,
                target,
                counter: stage3_ticks,
                enabled,
            };
        }

        // Skip Snes9x's six opcode scratch registers. At an instruction
        // boundary they do not feed the next opcode.
        for _ in 0..6 {
            let _ = next(&mut cursor);
        }
        debug_assert_eq!(cursor, SMP_BYTES);

        self.out_ports.copy_from_slice(&self.ram[0xf4..0xf8]);
        self.in_ports[..4].fill(0);
        self.cycles = 0;
        self.cpu_cycles_left = 0;
        self.dsp_write_history.clear();
        self.debug_dsp_write_trace = Some(Vec::new());
        self.scheduled_input_port_writes.clear();
        if snd.len() >= SMP_BYTES + 0x80 {
            self.dsp_regs
                .copy_from_slice(&snd[SMP_BYTES..SMP_BYTES + 0x80]);
        }
        Ok(())
    }

    /// Byte layout used by C `apu_saveload` before nested DSP/SPC blocks.
    ///
    /// C serializes from `Apu.ram` through `cpuCyclesLeft`, including native
    /// struct padding before `cycles` and before the trailing history union.
    pub fn save_c_saveload_prefix(&self) -> Vec<u8> {
        let mut out = vec![0; APU_SAVELOAD_PREFIX_SIZE];
        out[..0x10000].copy_from_slice(&self.ram[..0x10000]);
        out[0x10000] = self.rom_readable as u8;
        out[0x10001] = self.dsp_adr;
        put_u32(&mut out, 0x10004, self.cycles);
        out[0x10008..0x1000e].copy_from_slice(&self.in_ports);
        out[0x1000e..0x10012].copy_from_slice(&self.out_ports);
        let mut pos = 0x10012;
        for timer in &self.timer {
            out[pos] = timer.cycles;
            out[pos + 1] = timer.divider;
            out[pos + 2] = timer.target;
            out[pos + 3] = timer.counter;
            out[pos + 4] = timer.enabled as u8;
            pos += 5;
        }
        out[0x10021] = self.cpu_cycles_left;
        out
    }

    pub fn load_c_saveload_prefix(&mut self, data: &[u8]) -> Result<(), String> {
        if data.len() != APU_SAVELOAD_PREFIX_SIZE {
            return Err(format!(
                "invalid APU saveload prefix size {}, expected {}",
                data.len(),
                APU_SAVELOAD_PREFIX_SIZE
            ));
        }
        if self.ram.len() != 0x10000 {
            self.ram.resize(0x10000, 0);
        }
        self.ram[..0x10000].copy_from_slice(&data[..0x10000]);
        self.rom_readable = data[0x10000] != 0;
        self.dsp_adr = data[0x10001];
        self.cycles = get_u32(data, 0x10004);
        self.in_ports.copy_from_slice(&data[0x10008..0x1000e]);
        self.out_ports.copy_from_slice(&data[0x1000e..0x10012]);
        let mut pos = 0x10012;
        for timer in &mut self.timer {
            timer.cycles = data[pos];
            timer.divider = data[pos + 1];
            timer.target = data[pos + 2];
            timer.counter = data[pos + 3];
            timer.enabled = data[pos + 4] != 0;
            pos += 5;
        }
        self.cpu_cycles_left = data[0x10021];
        // The C save format is instruction-boundary state and has no retained
        // Snes9x `op_step` continuation.
        self.smp_coroutine = SmpCoroutineState::default();
        self.snes9x_dsp = None;
        Ok(())
    }

    pub fn cycle(&mut self) {
        self.cycle_inner(true);
    }

    /// Advance the SPC700 CPU and hardware timers without synthesizing a DSP
    /// sample. This is used by translated runtimes that need the original
    /// driver's instruction/poll cadence while a modern renderer owns audio
    /// production.
    pub fn cycle_without_dsp(&mut self) {
        self.cycle_inner(false);
    }

    /// Run one complete SPC700 instruction while advancing timers at each
    /// individual bus or internal cycle. Unlike `cycle_without_dsp`, opcode
    /// effects occur at their hardware-visible cycle within the instruction.
    pub fn run_cycle_sequenced_instruction_without_dsp(&mut self) -> u8 {
        assert!(
            self.snes9x_dsp.is_none(),
            "legacy complete-instruction execution cannot run while the exact Snes9x sidecar is enabled"
        );
        assert!(
            self.smp_coroutine.is_idle(),
            "cannot run an atomic SPC instruction while a resumable instruction is in progress"
        );
        self.record_spc_instruction_trace();
        let state = self.cycle_sequenced_smp_state();
        let (state, cycles) = {
            let mut smp = Smp::new(self, state);
            let cycles = smp.run_instruction();
            (smp.state(), cycles)
        };
        self.apply_cycle_sequenced_smp_state(state);
        self.spc.cycles_used = cycles as u8;
        self.cpu_cycles_left = 0;
        cycles as u8
    }

    fn record_spc_instruction_trace(&mut self) {
        if self.debug_spc_instruction_trace.is_none() {
            return;
        }
        let direct_page_base = if self.spc.p { 0x100 } else { 0 };
        let direct_page_0_3 = self.ram[direct_page_base..direct_page_base + 4]
            .try_into()
            .expect("SPC direct page prefix is always four bytes");
        let direct_page_4_7 = self.ram[direct_page_base + 4..direct_page_base + 8]
            .try_into()
            .expect("SPC direct page command state is always four bytes");
        let direct_page_8_11 = self.ram[direct_page_base + 8..direct_page_base + 12]
            .try_into()
            .expect("SPC direct page command latches are always four bytes");
        if let Some(trace) = self.debug_spc_instruction_trace.as_mut() {
            trace.push(SpcInstructionTrace {
                cycle: self.cycles,
                pc: self.spc.pc,
                opcode: self.ram[self.spc.pc as usize],
                operands: [
                    self.ram[self.spc.pc.wrapping_add(1) as usize],
                    self.ram[self.spc.pc.wrapping_add(2) as usize],
                ],
                a: self.spc.a,
                x: self.spc.x,
                y: self.spc.y,
                sp: self.spc.sp,
                p: self.spc.p,
                direct_page_0_3,
                direct_page_4_7,
                direct_page_8_11,
                input_ports: self.in_ports[..4]
                    .try_into()
                    .expect("SPC input port prefix is always four bytes"),
                timer0_cycles: self.timer[0].cycles,
                timer0_divider: self.timer[0].divider,
                timer0_counter: self.timer[0].counter,
                timers: self.timer,
                driver_40_5f: self.ram[0x40..0x60].try_into().expect("SPC driver state slice"),
                mmio: [[0; 4]; 4],
                mmio_count: 0,
            });
        }
    }

    /// Execute one instruction, yielding host-port access at each pinned
    /// Snes9x pseudo-op boundary. A host read must not observe a port store
    /// from the future end of the same SPC instruction.
    pub fn run_instruction_with_host_ports_without_dsp(
        &mut self,
        mut host: impl FnMut(u32, &mut [u8; 6], [u8; 4]),
    ) -> Result<u8, UnsupportedSmpMicroStep> {
        self.run_instruction_with_host_events_without_dsp(|apu| {
            host(apu.cycles, &mut apu.in_ports, apu.out_ports);
        })
    }

    /// A CPU read can select a later store while the same SPC instruction
    /// remains suspended. Let that owner enqueue the store before the next
    /// pseudo-step, so a bus access inside this instruction sees its deadline.
    pub fn run_instruction_with_host_events_without_dsp(
        &mut self,
        mut host: impl FnMut(&mut Self),
    ) -> Result<u8, UnsupportedSmpMicroStep> {
        assert!(self.snes9x_dsp.is_none());
        assert!(self.smp_coroutine.is_idle());
        self.record_spc_instruction_trace();
        let start = self.cycles;
        let mut continuation = SmpCoroutineState::enabled();
        loop {
            let state = self.cycle_sequenced_smp_state();
            let (state, result) = {
                let mut smp = Smp::new(self, state);
                let result = smp.run_resumable_micro_step(&mut continuation);
                (smp.state(), result)
            };
            self.apply_cycle_sequenced_smp_state(state);
            let result = result?;
            host(self);
            if matches!(result, SmpMicroStepResult::InstructionComplete { .. }) {
                let cycles = self.cycles.wrapping_sub(start) as u8;
                self.spc.cycles_used = cycles;
                self.cpu_cycles_left = 0;
                return Ok(cycles);
            }
        }
    }

    /// Run exactly one pinned-Snes9x SMP coroutine pseudo-op boundary.
    ///
    /// This is opt-in: the existing complete-instruction execution path is
    /// unchanged. The resumable executor owns the sole timed opcode fetch;
    /// typed errors report an invalid retained continuation state.
    pub fn run_snes9x_micro_step_without_dsp(
        &mut self,
    ) -> Result<SmpMicroStepResult, UnsupportedSmpMicroStep> {
        assert!(
            self.smp_coroutine.is_enabled(),
            "Snes9x micro-step execution requires reset_snes9x_coroutine"
        );
        let state = self.cycle_sequenced_smp_state();
        let mut coroutine = std::mem::take(&mut self.smp_coroutine);
        let start_cycles = self.cycles;
        let (state, result) = {
            let mut smp = Smp::new(self, state);
            let result = smp.run_resumable_micro_step(&mut coroutine);
            (smp.state(), result)
        };
        self.smp_coroutine = coroutine;
        self.apply_cycle_sequenced_smp_state(state);
        self.spc.cycles_used = self.cycles.wrapping_sub(start_cycles) as u8;
        self.cpu_cycles_left = 0;
        result
    }

    fn cycle_sequenced_smp_state(&self) -> SmpState {
        SmpState {
            pc: self.spc.pc,
            a: self.spc.a,
            x: self.spc.x,
            y: self.spc.y,
            sp: self.spc.sp,
            c: self.spc.c,
            z: self.spc.z,
            h: self.spc.h,
            p: self.spc.p,
            v: self.spc.v,
            n: self.spc.n,
            i: self.spc.i,
            b: self.spc.b,
            stopped: self.spc.stopped,
        }
    }

    fn apply_cycle_sequenced_smp_state(&mut self, state: SmpState) {
        self.spc.pc = state.pc;
        self.spc.a = state.a;
        self.spc.x = state.x;
        self.spc.y = state.y;
        self.spc.sp = state.sp;
        self.spc.c = state.c;
        self.spc.z = state.z;
        self.spc.h = state.h;
        self.spc.p = state.p;
        self.spc.v = state.v;
        self.spc.n = state.n;
        self.spc.i = state.i;
        self.spc.b = state.b;
        self.spc.stopped = state.stopped;
    }

    /// Latch the host's four input ports immediately before the given local
    /// SMP cycle, including when it falls inside a multi-cycle instruction.
    pub fn schedule_input_port_write(&mut self, local_cycle: u32, ports: [u8; 4]) {
        self.schedule_input_port_writes(std::array::from_fn(|port| {
            (local_cycle, port as u8, ports[port])
        }));
    }

    /// Schedule one host-port write on the SPC hardware clock.
    /// Shift the local cycle counter (and every pending input-port event
    /// scheduled against it) down by `shift` so the 32-bit counter never
    /// wraps. Callers keep the removed cycles in their own 64-bit origin.
    /// `shift` must be a multiple of 32 so the DSP sample phase (`cycles &
    /// 0x1f`) is preserved.
    pub fn rebase_cycles(&mut self, shift: u32) {
        debug_assert_eq!(
            shift & 0x1f,
            0,
            "APU cycle rebase must keep the DSP sample phase"
        );
        self.cycles = self.cycles.wrapping_sub(shift);
        for event in &mut self.scheduled_input_port_writes {
            event.0 = event.0.saturating_sub(shift);
        }
    }

    pub fn schedule_input_port_event(&mut self, local_cycle: u32, port: u8, value: u8) {
        self.scheduled_input_port_writes
            .push((local_cycle, port & 3, value));
        self.scheduled_input_port_writes
            .sort_unstable_by_key(|event| event.0);
    }

    /// Schedule independent host-port writes on the SPC hardware clock.
    /// Events are applied inside instructions before a bus access on the same
    /// cycle, matching the CPU/APU coroutine boundary used by the console.
    pub fn schedule_input_port_writes(&mut self, writes: [(u32, u8, u8); 4]) {
        for (cycle, port, value) in writes {
            self.schedule_input_port_event(cycle, port, value);
        }
    }

    fn cycle_inner(&mut self, render_dsp: bool) {
        assert!(
            self.snes9x_dsp.is_none(),
            "legacy APU cycle execution cannot run while the exact Snes9x sidecar owns DSP timing"
        );
        assert!(
            self.smp_coroutine.is_idle(),
            "cannot use the atomic SPC cycle path while a resumable instruction is in progress"
        );
        if self.cpu_cycles_left == 0 {
            self.cpu_cycles_left = self.spc_run_opcode();
        }
        self.cpu_cycles_left = self.cpu_cycles_left.wrapping_sub(1);

        self.advance_hardware_cycle(render_dsp);
    }

    fn advance_hardware_cycle(&mut self, render_dsp: bool) {
        while self
            .scheduled_input_port_writes
            .first()
            .is_some_and(|event| event.0 <= self.cycles)
        {
            let (_, port, value) = self.scheduled_input_port_writes.remove(0);
            self.in_ports[usize::from(port & 3)] = value;
        }

        if render_dsp && self.cycles & 0x1f == 0 {
            self.dsp.cycle(&mut self.ram);
        }

        for i in 0..3 {
            if self.timer[i].cycles == 0 {
                self.timer[i].cycles = if i == 2 { 16 } else { 128 };
            }
            self.timer[i].cycles = self.timer[i].cycles.wrapping_sub(1);
            if self.timer[i].cycles == 0 && self.timer[i].enabled {
                self.timer[i].divider = self.timer[i].divider.wrapping_add(1);
                if self.timer[i].divider == self.timer[i].target {
                    self.timer[i].divider = 0;
                    self.timer[i].counter = self.timer[i].counter.wrapping_add(1) & 0x0f;
                }
            }
        }

        self.cycles = self.cycles.wrapping_add(1);
        if let Some(sidecar) = self.snes9x_dsp.as_mut() {
            sidecar.pending_clocks = sidecar.pending_clocks.wrapping_add(1);
        }
    }

    fn spc_reset(&mut self) {
        self.spc = SpcState::default();
        self.spc.pc = self.spc_read_word(0xfffe, 0xffff);
    }

    fn spc_run_opcode(&mut self) -> u8 {
        self.spc.cycles_used = 0;
        if self.spc.stopped {
            return 1;
        }
        let opcode = self.spc_read_opcode();
        self.spc.cycles_used = SPC_CYCLES_PER_OPCODE[opcode as usize];
        self.spc_do_opcode(opcode);
        self.spc.cycles_used
    }

    fn spc_read_opcode(&mut self) -> u8 {
        let ret = self.cpu_read(self.spc.pc);
        self.spc.pc = self.spc.pc.wrapping_add(1);
        ret
    }

    fn spc_read_opcode_word(&mut self) -> u16 {
        let low = self.spc_read_opcode() as u16;
        low | ((self.spc_read_opcode() as u16) << 8)
    }

    fn spc_read_word(&mut self, adrl: u16, adrh: u16) -> u16 {
        self.cpu_read(adrl) as u16 | ((self.cpu_read(adrh) as u16) << 8)
    }

    fn spc_write_word(&mut self, adrl: u16, adrh: u16, value: u16) {
        self.cpu_write(adrl, value as u8);
        self.cpu_write(adrh, (value >> 8) as u8);
    }

    fn spc_get_flags(&self) -> u8 {
        ((self.spc.n as u8) << 7)
            | ((self.spc.v as u8) << 6)
            | ((self.spc.p as u8) << 5)
            | ((self.spc.b as u8) << 4)
            | ((self.spc.h as u8) << 3)
            | ((self.spc.i as u8) << 2)
            | ((self.spc.z as u8) << 1)
            | self.spc.c as u8
    }

    fn spc_set_flags(&mut self, val: u8) {
        self.spc.n = val & 0x80 != 0;
        self.spc.v = val & 0x40 != 0;
        self.spc.p = val & 0x20 != 0;
        self.spc.b = val & 0x10 != 0;
        self.spc.h = val & 0x08 != 0;
        self.spc.i = val & 0x04 != 0;
        self.spc.z = val & 0x02 != 0;
        self.spc.c = val & 0x01 != 0;
    }

    fn spc_pull_byte(&mut self) -> u8 {
        self.spc.sp = self.spc.sp.wrapping_add(1);
        self.cpu_read(0x100 | self.spc.sp as u16)
    }

    fn spc_push_byte(&mut self, value: u8) {
        self.cpu_write(0x100 | self.spc.sp as u16, value);
        self.spc.sp = self.spc.sp.wrapping_sub(1);
    }

    fn spc_pull_word(&mut self) -> u16 {
        let value = self.spc_pull_byte() as u16;
        value | ((self.spc_pull_byte() as u16) << 8)
    }

    fn spc_push_word(&mut self, value: u16) {
        self.spc_push_byte((value >> 8) as u8);
        self.spc_push_byte(value as u8);
    }

    fn spc_adr_dp(&mut self) -> u16 {
        self.spc_read_opcode() as u16 | ((self.spc.p as u16) << 8)
    }

    fn spc_adr_abs(&mut self) -> u16 {
        self.spc_read_opcode_word()
    }

    fn spc_adr_imm(&mut self) -> u16 {
        let ret = self.spc.pc;
        self.spc.pc = self.spc.pc.wrapping_add(1);
        ret
    }

    fn spc_adr_ind(&self) -> u16 {
        self.spc.x as u16 | ((self.spc.p as u16) << 8)
    }

    fn spc_adr_idx(&mut self) -> u16 {
        let pointer = self.spc_read_opcode().wrapping_add(self.spc.x) as u16;
        self.spc_read_word(
            pointer & 0xff | ((self.spc.p as u16) << 8),
            pointer.wrapping_add(1) & 0xff | ((self.spc.p as u16) << 8),
        )
    }

    fn spc_adr_dpx(&mut self) -> u16 {
        self.spc_read_opcode().wrapping_add(self.spc.x) as u16 | ((self.spc.p as u16) << 8)
    }

    fn spc_adr_dpy(&mut self) -> u16 {
        self.spc_read_opcode().wrapping_add(self.spc.y) as u16 | ((self.spc.p as u16) << 8)
    }

    fn spc_adr_abx(&mut self) -> u16 {
        self.spc_read_opcode_word().wrapping_add(self.spc.x as u16)
    }

    fn spc_adr_aby(&mut self) -> u16 {
        self.spc_read_opcode_word().wrapping_add(self.spc.y as u16)
    }

    fn spc_adr_idy(&mut self) -> u16 {
        let pointer = self.spc_read_opcode() as u16;
        let base = self.spc_read_word(
            pointer | ((self.spc.p as u16) << 8),
            pointer.wrapping_add(1) & 0xff | ((self.spc.p as u16) << 8),
        );
        base.wrapping_add(self.spc.y as u16)
    }

    fn spc_adr_dp_word(&mut self) -> (u16, u16) {
        let adr = self.spc_read_opcode() as u16;
        let low = adr | ((self.spc.p as u16) << 8);
        let high = adr.wrapping_add(1) & 0xff | ((self.spc.p as u16) << 8);
        (low, high)
    }

    fn spc_adr_dp_dp(&mut self) -> (u16, u16) {
        let src = self.spc_read_opcode() as u16 | ((self.spc.p as u16) << 8);
        let dst = self.spc_read_opcode() as u16 | ((self.spc.p as u16) << 8);
        (dst, src)
    }

    fn spc_adr_dp_imm(&mut self) -> (u16, u16) {
        let src = self.spc.pc;
        self.spc.pc = self.spc.pc.wrapping_add(1);
        let dst = self.spc_read_opcode() as u16 | ((self.spc.p as u16) << 8);
        (dst, src)
    }

    fn spc_adr_ind_ind(&mut self) -> (u16, u16) {
        let src = self.spc.y as u16 | ((self.spc.p as u16) << 8);
        let dst = self.spc.x as u16 | ((self.spc.p as u16) << 8);
        (dst, src)
    }

    fn spc_adr_ind_p(&mut self) -> u16 {
        let adr = self.spc.x as u16 | ((self.spc.p as u16) << 8);
        self.spc.x = self.spc.x.wrapping_add(1);
        adr
    }

    fn spc_adr_abs_bit(&mut self) -> (u16, u8) {
        let adr_bit = self.spc_read_opcode_word();
        (adr_bit & 0x1fff, (adr_bit >> 13) as u8)
    }

    fn spc_do_branch(&mut self, rel: u8, check: bool) {
        if check {
            self.spc.cycles_used = self.spc.cycles_used.wrapping_add(2);
            self.spc.pc = self.spc.pc.wrapping_add_signed(rel as i8 as i16);
        }
    }

    fn spc_set_zn(&mut self, value: u8) {
        self.spc.z = value == 0;
        self.spc.n = value & 0x80 != 0;
    }

    fn spc_set_zn_word(&mut self, value: u16) {
        self.spc.z = value == 0;
        self.spc.n = value & 0x8000 != 0;
    }

    fn spc_mov_a(&mut self, adr: u16) {
        self.spc.a = self.cpu_read(adr);
        self.spc_set_zn(self.spc.a);
    }

    fn spc_mov_x(&mut self, adr: u16) {
        self.spc.x = self.cpu_read(adr);
        self.spc_set_zn(self.spc.x);
    }

    fn spc_mov_y(&mut self, adr: u16) {
        self.spc.y = self.cpu_read(adr);
        self.spc_set_zn(self.spc.y);
    }

    fn spc_movs_a(&mut self, adr: u16) {
        let _ = self.cpu_read(adr);
        self.cpu_write(adr, self.spc.a);
    }

    fn spc_movsx(&mut self, adr: u16) {
        let _ = self.cpu_read(adr);
        self.cpu_write(adr, self.spc.x);
    }

    fn spc_movsy(&mut self, adr: u16) {
        let _ = self.cpu_read(adr);
        self.cpu_write(adr, self.spc.y);
    }

    fn spc_or(&mut self, adr: u16) {
        self.spc.a |= self.cpu_read(adr);
        self.spc_set_zn(self.spc.a);
    }

    fn spc_orm(&mut self, dst: u16, src: u16) {
        let value = self.cpu_read(src);
        let result = self.cpu_read(dst) | value;
        self.cpu_write(dst, result);
        self.spc_set_zn(result);
    }

    fn spc_and(&mut self, adr: u16) {
        self.spc.a &= self.cpu_read(adr);
        self.spc_set_zn(self.spc.a);
    }

    fn spc_andm(&mut self, dst: u16, src: u16) {
        let value = self.cpu_read(src);
        let result = self.cpu_read(dst) & value;
        self.cpu_write(dst, result);
        self.spc_set_zn(result);
    }

    fn spc_eor(&mut self, adr: u16) {
        self.spc.a ^= self.cpu_read(adr);
        self.spc_set_zn(self.spc.a);
    }

    fn spc_eorm(&mut self, dst: u16, src: u16) {
        let value = self.cpu_read(src);
        let result = self.cpu_read(dst) ^ value;
        self.cpu_write(dst, result);
        self.spc_set_zn(result);
    }

    fn spc_cmp_a(&mut self, adr: u16) {
        let value = self.cpu_read(adr) ^ 0xff;
        let result = self.spc.a as u16 + value as u16 + 1;
        self.spc.c = result > 0xff;
        self.spc_set_zn(result as u8);
    }

    fn spc_cmp_x(&mut self, adr: u16) {
        let value = self.cpu_read(adr) ^ 0xff;
        let result = self.spc.x as u16 + value as u16 + 1;
        self.spc.c = result > 0xff;
        self.spc_set_zn(result as u8);
    }

    fn spc_cmp_y(&mut self, adr: u16) {
        let value = self.cpu_read(adr) ^ 0xff;
        let result = self.spc.y as u16 + value as u16 + 1;
        self.spc.c = result > 0xff;
        self.spc_set_zn(result as u8);
    }

    fn spc_cmpm(&mut self, dst: u16, src: u16) {
        let value = self.cpu_read(src) ^ 0xff;
        let result = self.cpu_read(dst) as u16 + value as u16 + 1;
        self.spc.c = result > 0xff;
        self.spc_set_zn(result as u8);
    }

    fn spc_adc(&mut self, adr: u16) {
        let value = self.cpu_read(adr);
        let result = self.spc.a as u16 + value as u16 + self.spc.c as u16;
        self.spc.v =
            (self.spc.a & 0x80) == (value & 0x80) && (value & 0x80) != (result as u8 & 0x80);
        self.spc.h = ((self.spc.a & 0x0f) + (value & 0x0f) + self.spc.c as u8) > 0x0f;
        self.spc.c = result > 0xff;
        self.spc.a = result as u8;
        self.spc_set_zn(self.spc.a);
    }

    fn spc_adcm(&mut self, dst: u16, src: u16) {
        let value = self.cpu_read(src);
        let apply_on = self.cpu_read(dst);
        let result = apply_on as u16 + value as u16 + self.spc.c as u16;
        self.spc.v = (apply_on & 0x80) == (value & 0x80) && (value & 0x80) != (result as u8 & 0x80);
        self.spc.h = ((apply_on & 0x0f) + (value & 0x0f) + self.spc.c as u8) > 0x0f;
        self.spc.c = result > 0xff;
        self.cpu_write(dst, result as u8);
        self.spc_set_zn(result as u8);
    }

    fn spc_sbc(&mut self, adr: u16) {
        let value = self.cpu_read(adr) ^ 0xff;
        let result = self.spc.a as u16 + value as u16 + self.spc.c as u16;
        self.spc.v =
            (self.spc.a & 0x80) == (value & 0x80) && (value & 0x80) != (result as u8 & 0x80);
        self.spc.h = ((self.spc.a & 0x0f) + (value & 0x0f) + self.spc.c as u8) > 0x0f;
        self.spc.c = result > 0xff;
        self.spc.a = result as u8;
        self.spc_set_zn(self.spc.a);
    }

    fn spc_sbcm(&mut self, dst: u16, src: u16) {
        let value = self.cpu_read(src) ^ 0xff;
        let apply_on = self.cpu_read(dst);
        let result = apply_on as u16 + value as u16 + self.spc.c as u16;
        self.spc.v = (apply_on & 0x80) == (value & 0x80) && (value & 0x80) != (result as u8 & 0x80);
        self.spc.h = ((apply_on & 0x0f) + (value & 0x0f) + self.spc.c as u8) > 0x0f;
        self.spc.c = result > 0xff;
        self.cpu_write(dst, result as u8);
        self.spc_set_zn(result as u8);
    }

    fn spc_asl(&mut self, adr: u16) {
        let mut val = self.cpu_read(adr);
        self.spc.c = val & 0x80 != 0;
        val = val.wrapping_shl(1);
        self.cpu_write(adr, val);
        self.spc_set_zn(val);
    }

    fn spc_lsr(&mut self, adr: u16) {
        let mut val = self.cpu_read(adr);
        self.spc.c = val & 1 != 0;
        val >>= 1;
        self.cpu_write(adr, val);
        self.spc_set_zn(val);
    }

    fn spc_rol(&mut self, adr: u16) {
        let mut val = self.cpu_read(adr);
        let new_c = val & 0x80 != 0;
        val = val.wrapping_shl(1) | self.spc.c as u8;
        self.spc.c = new_c;
        self.cpu_write(adr, val);
        self.spc_set_zn(val);
    }

    fn spc_ror(&mut self, adr: u16) {
        let mut val = self.cpu_read(adr);
        let new_c = val & 1 != 0;
        val = (val >> 1) | ((self.spc.c as u8) << 7);
        self.spc.c = new_c;
        self.cpu_write(adr, val);
        self.spc_set_zn(val);
    }

    fn spc_inc(&mut self, adr: u16) {
        let value = self.cpu_read(adr).wrapping_add(1);
        self.cpu_write(adr, value);
        self.spc_set_zn(value);
    }

    fn spc_dec(&mut self, adr: u16) {
        let value = self.cpu_read(adr).wrapping_sub(1);
        self.cpu_write(adr, value);
        self.spc_set_zn(value);
    }

    fn spc_do_opcode(&mut self, opcode: u8) {
        match opcode {
            0x00 => {}
            0x01 | 0x11 | 0x21 | 0x31 | 0x41 | 0x51 | 0x61 | 0x71 | 0x81 | 0x91 | 0xa1 | 0xb1
            | 0xc1 | 0xd1 | 0xe1 | 0xf1 => {
                self.spc_push_word(self.spc.pc);
                let adr = 0xffdeu16.wrapping_sub(2 * ((opcode >> 4) as u16));
                self.spc.pc = self.spc_read_word(adr, adr + 1);
            }
            0x02 | 0x22 | 0x42 | 0x62 | 0x82 | 0xa2 | 0xc2 | 0xe2 => {
                let adr = self.spc_adr_dp();
                let bit = 1u8 << (opcode >> 5);
                let value = self.cpu_read(adr) | bit;
                self.cpu_write(adr, value);
            }
            0x03 | 0x23 | 0x43 | 0x63 | 0x83 | 0xa3 | 0xc3 | 0xe3 => {
                let adr = self.spc_adr_dp();
                let val = self.cpu_read(adr);
                let rel = self.spc_read_opcode();
                self.spc_do_branch(rel, val & (1 << (opcode >> 5)) != 0);
            }
            0x04 => {
                let adr = self.spc_adr_dp();
                self.spc_or(adr);
            }
            0x05 => {
                let adr = self.spc_adr_abs();
                self.spc_or(adr);
            }
            0x06 => {
                let adr = self.spc_adr_ind();
                self.spc_or(adr);
            }
            0x07 => {
                let adr = self.spc_adr_idx();
                self.spc_or(adr);
            }
            0x08 => {
                let adr = self.spc_adr_imm();
                self.spc_or(adr);
            }
            0x09 => {
                let (dst, src) = self.spc_adr_dp_dp();
                self.spc_orm(dst, src);
            }
            0x0a => {
                let (adr, bit) = self.spc_adr_abs_bit();
                self.spc.c |= (self.cpu_read(adr) >> bit) & 1 != 0;
            }
            0x0b => {
                let adr = self.spc_adr_dp();
                self.spc_asl(adr);
            }
            0x0c => {
                let adr = self.spc_adr_abs();
                self.spc_asl(adr);
            }
            0x0d => {
                self.spc_push_byte(self.spc_get_flags());
            }
            0x0e => {
                let adr = self.spc_adr_abs();
                let val = self.cpu_read(adr);
                let result = self.spc.a.wrapping_add(val ^ 0xff).wrapping_add(1);
                self.spc_set_zn(result);
                self.cpu_write(adr, val | self.spc.a);
            }
            0x0f => {
                self.spc_push_word(self.spc.pc);
                self.spc_push_byte(self.spc_get_flags());
                self.spc.i = false;
                self.spc.b = true;
                self.spc.pc = self.spc_read_word(0xffde, 0xffdf);
            }
            0x10 => {
                let rel = self.spc_read_opcode();
                self.spc_do_branch(rel, !self.spc.n);
            }
            0x12 | 0x32 | 0x52 | 0x72 | 0x92 | 0xb2 | 0xd2 | 0xf2 => {
                let adr = self.spc_adr_dp();
                let bit = 1u8 << (opcode >> 5);
                let value = self.cpu_read(adr) & !bit;
                self.cpu_write(adr, value);
            }
            0x13 | 0x33 | 0x53 | 0x73 | 0x93 | 0xb3 | 0xd3 | 0xf3 => {
                let adr = self.spc_adr_dp();
                let val = self.cpu_read(adr);
                let rel = self.spc_read_opcode();
                self.spc_do_branch(rel, val & (1 << (opcode >> 5)) == 0);
            }
            0x14 => {
                let adr = self.spc_adr_dpx();
                self.spc_or(adr);
            }
            0x15 => {
                let adr = self.spc_adr_abx();
                self.spc_or(adr);
            }
            0x16 => {
                let adr = self.spc_adr_aby();
                self.spc_or(adr);
            }
            0x17 => {
                let adr = self.spc_adr_idy();
                self.spc_or(adr);
            }
            0x18 => {
                let (dst, src) = self.spc_adr_dp_imm();
                self.spc_orm(dst, src);
            }
            0x19 => {
                let (dst, src) = self.spc_adr_ind_ind();
                self.spc_orm(dst, src);
            }
            0x1a => {
                let (low, high) = self.spc_adr_dp_word();
                let value = self.spc_read_word(low, high).wrapping_sub(1);
                self.spc_set_zn_word(value);
                self.spc_write_word(low, high, value);
            }
            0x1b => {
                let adr = self.spc_adr_dpx();
                self.spc_asl(adr);
            }
            0x1c => {
                self.spc.c = self.spc.a & 0x80 != 0;
                self.spc.a = self.spc.a.wrapping_shl(1);
                self.spc_set_zn(self.spc.a);
            }
            0x1d => {
                self.spc.x = self.spc.x.wrapping_sub(1);
                self.spc_set_zn(self.spc.x);
            }
            0x1e => {
                let adr = self.spc_adr_abs();
                self.spc_cmp_x(adr);
            }
            0x1f => {
                let pointer = self.spc_read_opcode_word();
                self.spc.pc = self.spc_read_word(
                    pointer.wrapping_add(self.spc.x as u16),
                    pointer.wrapping_add(self.spc.x as u16).wrapping_add(1),
                );
            }
            0x20 => self.spc.p = false,
            0x24 => {
                let adr = self.spc_adr_dp();
                self.spc_and(adr);
            }
            0x25 => {
                let adr = self.spc_adr_abs();
                self.spc_and(adr);
            }
            0x26 => {
                let adr = self.spc_adr_ind();
                self.spc_and(adr);
            }
            0x27 => {
                let adr = self.spc_adr_idx();
                self.spc_and(adr);
            }
            0x28 => {
                let adr = self.spc_adr_imm();
                self.spc_and(adr);
            }
            0x29 => {
                let (dst, src) = self.spc_adr_dp_dp();
                self.spc_andm(dst, src);
            }
            0x2a => {
                let (adr, bit) = self.spc_adr_abs_bit();
                self.spc.c |= (self.cpu_read(adr) >> bit) & 1 == 0;
            }
            0x2b => {
                let adr = self.spc_adr_dp();
                self.spc_rol(adr);
            }
            0x2c => {
                let adr = self.spc_adr_abs();
                self.spc_rol(adr);
            }
            0x2d => self.spc_push_byte(self.spc.a),
            0x2e => {
                let adr = self.spc_adr_dp();
                let val = self.cpu_read(adr) ^ 0xff;
                let result = self.spc.a.wrapping_add(val).wrapping_add(1);
                let rel = self.spc_read_opcode();
                self.spc_do_branch(rel, result != 0);
            }
            0x2f => {
                let rel = self.spc_read_opcode();
                self.spc.pc = self.spc.pc.wrapping_add_signed(rel as i8 as i16);
            }
            0x30 => {
                let rel = self.spc_read_opcode();
                self.spc_do_branch(rel, self.spc.n);
            }
            0x34 => {
                let adr = self.spc_adr_dpx();
                self.spc_and(adr);
            }
            0x35 => {
                let adr = self.spc_adr_abx();
                self.spc_and(adr);
            }
            0x36 => {
                let adr = self.spc_adr_aby();
                self.spc_and(adr);
            }
            0x37 => {
                let adr = self.spc_adr_idy();
                self.spc_and(adr);
            }
            0x38 => {
                let (dst, src) = self.spc_adr_dp_imm();
                self.spc_andm(dst, src);
            }
            0x39 => {
                let (dst, src) = self.spc_adr_ind_ind();
                self.spc_andm(dst, src);
            }
            0x3a => {
                let (low, high) = self.spc_adr_dp_word();
                let value = self.spc_read_word(low, high).wrapping_add(1);
                self.spc_set_zn_word(value);
                self.spc_write_word(low, high, value);
            }
            0x3b => {
                let adr = self.spc_adr_dpx();
                self.spc_rol(adr);
            }
            0x3c => {
                let new_c = self.spc.a & 0x80 != 0;
                self.spc.a = self.spc.a.wrapping_shl(1) | self.spc.c as u8;
                self.spc.c = new_c;
                self.spc_set_zn(self.spc.a);
            }
            0x3d => {
                self.spc.x = self.spc.x.wrapping_add(1);
                self.spc_set_zn(self.spc.x);
            }
            0x3e => {
                let adr = self.spc_adr_dp();
                self.spc_cmp_x(adr);
            }
            0x3f => {
                let dst = self.spc_read_opcode_word();
                self.spc_push_word(self.spc.pc);
                self.spc.pc = dst;
            }
            0x40 => self.spc.p = true,
            0x44 => {
                let adr = self.spc_adr_dp();
                self.spc_eor(adr);
            }
            0x45 => {
                let adr = self.spc_adr_abs();
                self.spc_eor(adr);
            }
            0x46 => {
                let adr = self.spc_adr_ind();
                self.spc_eor(adr);
            }
            0x47 => {
                let adr = self.spc_adr_idx();
                self.spc_eor(adr);
            }
            0x48 => {
                let adr = self.spc_adr_imm();
                self.spc_eor(adr);
            }
            0x49 => {
                let (dst, src) = self.spc_adr_dp_dp();
                self.spc_eorm(dst, src);
            }
            0x4a => {
                let (adr, bit) = self.spc_adr_abs_bit();
                self.spc.c &= (self.cpu_read(adr) >> bit) & 1 != 0;
            }
            0x4b => {
                let adr = self.spc_adr_dp();
                self.spc_lsr(adr);
            }
            0x4c => {
                let adr = self.spc_adr_abs();
                self.spc_lsr(adr);
            }
            0x4d => self.spc_push_byte(self.spc.x),
            0x4e => {
                let adr = self.spc_adr_abs();
                let val = self.cpu_read(adr);
                let result = self.spc.a.wrapping_add(val ^ 0xff).wrapping_add(1);
                self.spc_set_zn(result);
                self.cpu_write(adr, val & !self.spc.a);
            }
            0x4f => {
                let dst = self.spc_read_opcode() as u16;
                self.spc_push_word(self.spc.pc);
                self.spc.pc = 0xff00 | dst;
            }
            0x50 => {
                let rel = self.spc_read_opcode();
                self.spc_do_branch(rel, !self.spc.v);
            }
            0x54 => {
                let adr = self.spc_adr_dpx();
                self.spc_eor(adr);
            }
            0x55 => {
                let adr = self.spc_adr_abx();
                self.spc_eor(adr);
            }
            0x56 => {
                let adr = self.spc_adr_aby();
                self.spc_eor(adr);
            }
            0x57 => {
                let adr = self.spc_adr_idy();
                self.spc_eor(adr);
            }
            0x58 => {
                let (dst, src) = self.spc_adr_dp_imm();
                self.spc_eorm(dst, src);
            }
            0x59 => {
                let (dst, src) = self.spc_adr_ind_ind();
                self.spc_eorm(dst, src);
            }
            0x5a => {
                let (low, high) = self.spc_adr_dp_word();
                let value = self.spc_read_word(low, high) ^ 0xffff;
                let ya = self.spc.a as u16 | ((self.spc.y as u16) << 8);
                let result = ya as u32 + value as u32 + 1;
                self.spc.c = result > 0xffff;
                self.spc.z = (result as u16) == 0;
                self.spc.n = result as u16 & 0x8000 != 0;
            }
            0x5b => {
                let adr = self.spc_adr_dpx();
                self.spc_lsr(adr);
            }
            0x5c => {
                self.spc.c = self.spc.a & 1 != 0;
                self.spc.a >>= 1;
                self.spc_set_zn(self.spc.a);
            }
            0x5d => {
                self.spc.x = self.spc.a;
                self.spc_set_zn(self.spc.x);
            }
            0x5e => {
                let adr = self.spc_adr_abs();
                self.spc_cmp_y(adr);
            }
            0x5f => {
                self.spc.pc = self.spc_read_opcode_word();
            }
            0x60 => self.spc.c = false,
            0x64 => {
                let adr = self.spc_adr_dp();
                self.spc_cmp_a(adr);
            }
            0x65 => {
                let adr = self.spc_adr_abs();
                self.spc_cmp_a(adr);
            }
            0x66 => {
                let adr = self.spc_adr_ind();
                self.spc_cmp_a(adr);
            }
            0x67 => {
                let adr = self.spc_adr_idx();
                self.spc_cmp_a(adr);
            }
            0x68 => {
                let adr = self.spc_adr_imm();
                self.spc_cmp_a(adr);
            }
            0x69 => {
                let (dst, src) = self.spc_adr_dp_dp();
                self.spc_cmpm(dst, src);
            }
            0x6a => {
                let (adr, bit) = self.spc_adr_abs_bit();
                self.spc.c &= (self.cpu_read(adr) >> bit) & 1 == 0;
            }
            0x6b => {
                let adr = self.spc_adr_dp();
                self.spc_ror(adr);
            }
            0x6c => {
                let adr = self.spc_adr_abs();
                self.spc_ror(adr);
            }
            0x6d => self.spc_push_byte(self.spc.y),
            0x6e => {
                let adr = self.spc_adr_dp();
                let result = self.cpu_read(adr).wrapping_sub(1);
                self.cpu_write(adr, result);
                let rel = self.spc_read_opcode();
                self.spc_do_branch(rel, result != 0);
            }
            0x6f => self.spc.pc = self.spc_pull_word(),
            0x70 => {
                let rel = self.spc_read_opcode();
                self.spc_do_branch(rel, self.spc.v);
            }
            0x74 => {
                let adr = self.spc_adr_dpx();
                self.spc_cmp_a(adr);
            }
            0x75 => {
                let adr = self.spc_adr_abx();
                self.spc_cmp_a(adr);
            }
            0x76 => {
                let adr = self.spc_adr_aby();
                self.spc_cmp_a(adr);
            }
            0x77 => {
                let adr = self.spc_adr_idy();
                self.spc_cmp_a(adr);
            }
            0x78 => {
                let src = self.spc_adr_imm();
                let dst = self.spc_adr_dp();
                self.spc_cmpm(dst, src);
            }
            0x79 => {
                let (dst, src) = self.spc_adr_ind_ind();
                self.spc_cmpm(dst, src);
            }
            0x7a => {
                let (low, high) = self.spc_adr_dp_word();
                let value = self.spc_read_word(low, high);
                let ya = self.spc.a as u16 | ((self.spc.y as u16) << 8);
                let result = ya as u32 + value as u32;
                self.spc.v = (ya & 0x8000) == (value & 0x8000)
                    && (value & 0x8000) != (result as u16 & 0x8000);
                self.spc.h = ((ya & 0x0fff) + (value & 0x0fff) + 1) > 0x0fff;
                self.spc.c = result > 0xffff;
                self.spc_set_zn_word(result as u16);
                self.spc.a = result as u8;
                self.spc.y = (result >> 8) as u8;
            }
            0x7b => {
                let adr = self.spc_adr_dpx();
                self.spc_ror(adr);
            }
            0x7c => {
                let new_c = self.spc.a & 1 != 0;
                self.spc.a = (self.spc.a >> 1) | ((self.spc.c as u8) << 7);
                self.spc.c = new_c;
                self.spc_set_zn(self.spc.a);
            }
            0x7d => {
                self.spc.a = self.spc.x;
                self.spc_set_zn(self.spc.a);
            }
            0x7e => {
                let adr = self.spc_adr_dp();
                self.spc_cmp_y(adr);
            }
            0x7f => {
                let flags = self.spc_pull_byte();
                self.spc_set_flags(flags);
                self.spc.pc = self.spc_pull_word();
            }
            0x80 => self.spc.c = true,
            0x84 => {
                let adr = self.spc_adr_dp();
                self.spc_adc(adr);
            }
            0x85 => {
                let adr = self.spc_adr_abs();
                self.spc_adc(adr);
            }
            0x86 => {
                let adr = self.spc_adr_ind();
                self.spc_adc(adr);
            }
            0x87 => {
                let adr = self.spc_adr_idx();
                self.spc_adc(adr);
            }
            0x88 => {
                let adr = self.spc_adr_imm();
                self.spc_adc(adr);
            }
            0x89 => {
                let (dst, src) = self.spc_adr_dp_dp();
                self.spc_adcm(dst, src);
            }
            0x8a => {
                let (adr, bit) = self.spc_adr_abs_bit();
                self.spc.c ^= (self.cpu_read(adr) >> bit) & 1 != 0;
            }
            0x8b => {
                let adr = self.spc_adr_dp();
                self.spc_dec(adr);
            }
            0x8c => {
                let adr = self.spc_adr_abs();
                self.spc_dec(adr);
            }
            0x8d => {
                let adr = self.spc_adr_imm();
                self.spc_mov_y(adr);
            }
            0x8e => {
                let flags = self.spc_pull_byte();
                self.spc_set_flags(flags);
            }
            0x8f => {
                let src = self.spc_adr_imm();
                let dst = self.spc_adr_dp();
                let val = self.cpu_read(src);
                let _ = self.cpu_read(dst);
                self.cpu_write(dst, val);
            }
            0x90 => {
                let rel = self.spc_read_opcode();
                self.spc_do_branch(rel, !self.spc.c);
            }
            0x94 => {
                let adr = self.spc_adr_dpx();
                self.spc_adc(adr);
            }
            0x95 => {
                let adr = self.spc_adr_abx();
                self.spc_adc(adr);
            }
            0x96 => {
                let adr = self.spc_adr_aby();
                self.spc_adc(adr);
            }
            0x97 => {
                let adr = self.spc_adr_idy();
                self.spc_adc(adr);
            }
            0x98 => {
                let (dst, src) = self.spc_adr_dp_imm();
                self.spc_adcm(dst, src);
            }
            0x99 => {
                let (dst, src) = self.spc_adr_ind_ind();
                self.spc_adcm(dst, src);
            }
            0x9a => {
                let (low, high) = self.spc_adr_dp_word();
                let value = self.spc_read_word(low, high) ^ 0xffff;
                let ya = self.spc.a as u16 | ((self.spc.y as u16) << 8);
                let result = ya as u32 + value as u32 + 1;
                self.spc.v = (ya & 0x8000) == (value & 0x8000)
                    && (value & 0x8000) != (result as u16 & 0x8000);
                self.spc.h = ((ya & 0x0fff) + (value & 0x0fff) + 1) > 0x0fff;
                self.spc.c = result > 0xffff;
                self.spc_set_zn_word(result as u16);
                self.spc.a = result as u8;
                self.spc.y = (result >> 8) as u8;
            }
            0x9b => {
                let adr = self.spc_adr_dpx();
                self.spc_dec(adr);
            }
            0x9c => {
                self.spc.a = self.spc.a.wrapping_sub(1);
                self.spc_set_zn(self.spc.a);
            }
            0x9d => {
                self.spc.x = self.spc.sp;
                self.spc_set_zn(self.spc.x);
            }
            0x9e => {
                let value = self.spc.a as u16 | ((self.spc.y as u16) << 8);
                let mut result = 0xffffu16;
                let mut rem = self.spc.a;
                if self.spc.x != 0 {
                    result = value / self.spc.x as u16;
                    rem = (value % self.spc.x as u16) as u8;
                }
                self.spc.v = result > 0xff;
                self.spc.h = (self.spc.x & 0x0f) <= (self.spc.y & 0x0f);
                self.spc.a = result as u8;
                self.spc.y = rem;
                self.spc_set_zn(self.spc.a);
            }
            0x9f => {
                self.spc.a = (self.spc.a >> 4) | self.spc.a.wrapping_shl(4);
                self.spc_set_zn(self.spc.a);
            }
            0xa0 => self.spc.i = true,
            0xa4 => {
                let adr = self.spc_adr_dp();
                self.spc_sbc(adr);
            }
            0xa5 => {
                let adr = self.spc_adr_abs();
                self.spc_sbc(adr);
            }
            0xa6 => {
                let adr = self.spc_adr_ind();
                self.spc_sbc(adr);
            }
            0xa7 => {
                let adr = self.spc_adr_idx();
                self.spc_sbc(adr);
            }
            0xa8 => {
                let adr = self.spc_adr_imm();
                self.spc_sbc(adr);
            }
            0xa9 => {
                let (dst, src) = self.spc_adr_dp_dp();
                self.spc_sbcm(dst, src);
            }
            0xaa => {
                let (adr, bit) = self.spc_adr_abs_bit();
                self.spc.c = (self.cpu_read(adr) >> bit) & 1 != 0;
            }
            0xab => {
                let adr = self.spc_adr_dp();
                let value = self.cpu_read(adr).wrapping_add(1);
                self.cpu_write(adr, value);
                self.spc_set_zn(value);
            }
            0xac => {
                let adr = self.spc_adr_abs();
                self.spc_inc(adr);
            }
            0xad => {
                let adr = self.spc_adr_imm();
                self.spc_cmp_y(adr);
            }
            0xae => {
                self.spc.a = self.spc_pull_byte();
            }
            0xaf => {
                let adr = self.spc_adr_ind_p();
                self.cpu_write(adr, self.spc.a);
            }
            0xb0 => {
                let rel = self.spc_read_opcode();
                self.spc_do_branch(rel, self.spc.c);
            }
            0xb4 => {
                let adr = self.spc_adr_dpx();
                self.spc_sbc(adr);
            }
            0xb5 => {
                let adr = self.spc_adr_abx();
                self.spc_sbc(adr);
            }
            0xb6 => {
                let adr = self.spc_adr_aby();
                self.spc_sbc(adr);
            }
            0xb7 => {
                let adr = self.spc_adr_idy();
                self.spc_sbc(adr);
            }
            0xb8 => {
                let (dst, src) = self.spc_adr_dp_imm();
                self.spc_sbcm(dst, src);
            }
            0xb9 => {
                let (dst, src) = self.spc_adr_ind_ind();
                self.spc_sbcm(dst, src);
            }
            0xba => {
                let (low, high) = self.spc_adr_dp_word();
                let val = self.spc_read_word(low, high);
                self.spc.a = val as u8;
                self.spc.y = (val >> 8) as u8;
                self.spc_set_zn_word(val);
            }
            0xbb => {
                let adr = self.spc_adr_dpx();
                self.spc_inc(adr);
            }
            0xbc => {
                self.spc.a = self.spc.a.wrapping_add(1);
                self.spc_set_zn(self.spc.a);
            }
            0xbd => {
                self.spc.sp = self.spc.x;
            }
            0xbe => {
                if self.spc.a > 0x99 || !self.spc.c {
                    self.spc.a = self.spc.a.wrapping_sub(0x60);
                    self.spc.c = false;
                }
                if (self.spc.a & 0x0f) > 9 || !self.spc.h {
                    self.spc.a = self.spc.a.wrapping_sub(6);
                }
                self.spc_set_zn(self.spc.a);
            }
            0xbf => {
                let adr = self.spc_adr_ind_p();
                self.spc.a = self.cpu_read(adr);
                self.spc_set_zn(self.spc.a);
            }
            0xc0 => self.spc.i = false,
            0xc4 => {
                let adr = self.spc_adr_dp();
                self.spc_movs_a(adr);
            }
            0xc5 => {
                let adr = self.spc_adr_abs();
                self.spc_movs_a(adr);
            }
            0xc6 => {
                let adr = self.spc_adr_ind();
                self.spc_movs_a(adr);
            }
            0xc7 => {
                let adr = self.spc_adr_idx();
                self.spc_movs_a(adr);
            }
            0xc8 => {
                let adr = self.spc_adr_imm();
                self.spc_cmp_x(adr);
            }
            0xc9 => {
                let adr = self.spc_adr_abs();
                self.spc_movsx(adr);
            }
            0xca => {
                let (adr, bit) = self.spc_adr_abs_bit();
                let result = (self.cpu_read(adr) & !(1 << bit)) | ((self.spc.c as u8) << bit);
                self.cpu_write(adr, result);
            }
            0xcb => {
                let adr = self.spc_adr_dp();
                self.spc_movsy(adr);
            }
            0xcc => {
                let adr = self.spc_adr_abs();
                self.spc_movsy(adr);
            }
            0xcd => {
                let adr = self.spc_adr_imm();
                self.spc_mov_x(adr);
            }
            0xce => {
                self.spc.x = self.spc_pull_byte();
            }
            0xcf => {
                let result = self.spc.a as u16 * self.spc.y as u16;
                self.spc.a = result as u8;
                self.spc.y = (result >> 8) as u8;
                self.spc_set_zn(self.spc.y);
            }
            0xd0 => {
                let rel = self.spc_read_opcode();
                self.spc_do_branch(rel, !self.spc.z);
            }
            0xd4 => {
                let adr = self.spc_adr_dpx();
                self.spc_movs_a(adr);
            }
            0xd5 => {
                let adr = self.spc_adr_abx();
                self.spc_movs_a(adr);
            }
            0xd6 => {
                let adr = self.spc_adr_aby();
                self.spc_movs_a(adr);
            }
            0xd7 => {
                let adr = self.spc_adr_idy();
                self.spc_movs_a(adr);
            }
            0xd8 => {
                let adr = self.spc_adr_dp();
                self.spc_movsx(adr);
            }
            0xd9 => {
                let adr = self.spc_adr_dpy();
                self.spc_movsx(adr);
            }
            0xda => {
                let (low, high) = self.spc_adr_dp_word();
                let _ = self.cpu_read(low);
                self.spc_write_word(low, high, self.spc.a as u16 | ((self.spc.y as u16) << 8));
            }
            0xdb => {
                let adr = self.spc_adr_dpx();
                self.spc_movsy(adr);
            }
            0xdc => {
                self.spc.y = self.spc.y.wrapping_sub(1);
                self.spc_set_zn(self.spc.y);
            }
            0xdd => {
                self.spc.a = self.spc.y;
                self.spc_set_zn(self.spc.a);
            }
            0xde => {
                let adr = self.spc_adr_dpx();
                let val = self.cpu_read(adr) ^ 0xff;
                let result = self.spc.a.wrapping_add(val).wrapping_add(1);
                let rel = self.spc_read_opcode();
                self.spc_do_branch(rel, result != 0);
            }
            0xdf => {
                if self.spc.a > 0x99 || self.spc.c {
                    self.spc.a = self.spc.a.wrapping_add(0x60);
                    self.spc.c = true;
                }
                if (self.spc.a & 0x0f) > 9 || self.spc.h {
                    self.spc.a = self.spc.a.wrapping_add(6);
                }
                self.spc_set_zn(self.spc.a);
            }
            0xe0 => {
                self.spc.v = false;
                self.spc.h = false;
            }
            0xe4 => {
                let adr = self.spc_adr_dp();
                self.spc_mov_a(adr);
            }
            0xe5 => {
                let adr = self.spc_adr_abs();
                self.spc_mov_a(adr);
            }
            0xe6 => {
                let adr = self.spc_adr_ind();
                self.spc_mov_a(adr);
            }
            0xe7 => {
                let adr = self.spc_adr_idx();
                self.spc_mov_a(adr);
            }
            0xe8 => {
                let adr = self.spc_adr_imm();
                self.spc_mov_a(adr);
            }
            0xe9 => {
                let adr = self.spc_adr_abs();
                self.spc_mov_x(adr);
            }
            0xea => {
                let (adr, bit) = self.spc_adr_abs_bit();
                let result = self.cpu_read(adr) ^ (1 << bit);
                self.cpu_write(adr, result);
            }
            0xeb => {
                let adr = self.spc_adr_dp();
                self.spc_mov_y(adr);
            }
            0xec => {
                let adr = self.spc_adr_abs();
                self.spc_mov_y(adr);
            }
            0xed => self.spc.c = !self.spc.c,
            0xee => {
                self.spc.y = self.spc_pull_byte();
            }
            0xef => {
                self.spc.stopped = true;
            }
            0xf0 => {
                let rel = self.spc_read_opcode();
                self.spc_do_branch(rel, self.spc.z);
            }
            0xf4 => {
                let adr = self.spc_adr_dpx();
                self.spc_mov_a(adr);
            }
            0xf5 => {
                let adr = self.spc_adr_abx();
                self.spc_mov_a(adr);
            }
            0xf6 => {
                let adr = self.spc_adr_aby();
                self.spc_mov_a(adr);
            }
            0xf7 => {
                let adr = self.spc_adr_idy();
                self.spc_mov_a(adr);
            }
            0xf8 => {
                let adr = self.spc_adr_dp();
                self.spc_mov_x(adr);
            }
            0xf9 => {
                let adr = self.spc_adr_dpy();
                self.spc_mov_x(adr);
            }
            0xfa => {
                let (dst, src) = self.spc_adr_dp_dp();
                let val = self.cpu_read(src);
                self.cpu_write(dst, val);
            }
            0xfb => {
                let adr = self.spc_adr_dpx();
                self.spc_mov_y(adr);
            }
            0xfc => {
                self.spc.y = self.spc.y.wrapping_add(1);
                self.spc_set_zn(self.spc.y);
            }
            0xfd => {
                self.spc.y = self.spc.a;
                self.spc_set_zn(self.spc.y);
            }
            0xfe => {
                self.spc.y = self.spc.y.wrapping_sub(1);
                let rel = self.spc_read_opcode();
                self.spc_do_branch(rel, self.spc.y != 0);
            }
            0xff => {
                self.spc.stopped = true;
            }
        }
    }

    pub fn read_snes_port(&self, port: u8) -> u8 {
        self.out_ports[(port & 3) as usize]
    }

    pub fn write_snes_port(&mut self, port: u8, val: u8) {
        self.in_ports[(port & 3) as usize] = val;
    }

    /// Pinned Snes9x `DSP::synchronize()`: drain every pending DSP clock
    /// against this APU's sole RAM image and retain phase-27 samples until a
    /// caller explicitly takes their publication receipt.
    /// Whether the exact Snes9x DSP owner is attached to this machine. A
    /// legacy machine drives its own `dsp` instead and publishes no phase-27
    /// samples.
    pub fn has_exact_dsp_owner(&self) -> bool {
        self.snes9x_dsp.is_some()
    }

    pub(crate) fn synchronize_snes9x_dsp(&mut self) {
        let Some(sidecar) = self.snes9x_dsp.as_mut() else {
            return;
        };
        let clocks = sidecar.pending_clocks;
        assert!(clocks >= 0, "Snes9x DSP clock debt must not be negative");
        let ram: &mut [u8; 0x10000] = self
            .ram
            .as_mut_slice()
            .try_into()
            .expect("APU RAM must remain exactly 64 KiB");
        sidecar.pending_clocks = 0;
        for _ in 0..clocks {
            if let Some(sample) = sidecar.machine.run_clock(ram) {
                sidecar.unpublished_samples.push(sample);
            }
        }
    }

    pub fn cpu_read(&mut self, adr: u16) -> u8 {
        let value = match adr {
            0xf0 | 0xf1 | 0xfa | 0xfb | 0xfc => 0,
            0xf2 => self.dsp_adr,
            0xf3 => {
                if self.snes9x_dsp.is_some() {
                    self.synchronize_snes9x_dsp();
                    self.snes9x_dsp
                        .as_ref()
                        .expect("checked exact DSP sidecar")
                        .machine
                        .read_register(self.dsp_adr & 0x7f)
                } else {
                    self.dsp.read(self.dsp_adr & 0x7f)
                }
            }
            0xf4..=0xf9 => self.in_ports[(adr - 0xf4) as usize],
            0xfd..=0xff => {
                let i = (adr - 0xfd) as usize;
                let ret = self.timer[i].counter;
                self.timer[i].counter = 0;
                ret
            }
            _ if self.rom_readable && adr >= 0xffc0 => BOOT_ROM[(adr - 0xffc0) as usize],
            _ => self.ram[adr as usize],
        };
        self.record_debug_mmio(false, adr, value);
        value
    }

    pub fn cpu_write(&mut self, adr: u16, val: u8) {
        self.record_debug_mmio(true, adr, val);
        match adr {
            0xf0 => {}
            0xf1 => {
                for i in 0..3 {
                    if !self.timer[i].enabled && val & (1 << i) != 0 {
                        self.timer[i].divider = 0;
                        self.timer[i].counter = 0;
                    }
                    self.timer[i].enabled = val & (1 << i) != 0;
                }
                if val & 0x10 != 0 {
                    self.in_ports[0] = 0;
                    self.in_ports[1] = 0;
                }
                if val & 0x20 != 0 {
                    self.in_ports[2] = 0;
                    self.in_ports[3] = 0;
                }
                self.rom_readable = val & 0x80 != 0;
            }
            0xf2 => self.dsp_adr = val,
            0xf3 => {
                if self.dsp_write_history.len() < 256 {
                    self.dsp_write_history.push((self.dsp_adr, val));
                }
                if let Some(trace) = self.debug_dsp_write_trace.as_mut() {
                    trace.push((self.cycles, self.dsp_adr, val));
                }
                if self.snes9x_dsp.is_some() {
                    // `SMP::mmio_write($f3)` rejects high-bit addresses before
                    // `DSP::write`, so blocked writes retain pending clocks.
                    if self.dsp_adr < 0x80 {
                        self.synchronize_snes9x_dsp();
                        self.snes9x_dsp
                            .as_mut()
                            .expect("checked exact DSP sidecar")
                            .machine
                            .write_register(self.dsp_adr, val);
                    }
                } else if self.dsp_adr < 0x80 {
                    self.dsp.write(self.dsp_adr, val, &self.ram);
                    self.dsp_regs[self.dsp_adr as usize] = self.dsp.read(self.dsp_adr);
                }
            }
            0xf4..=0xf7 => self.out_ports[(adr - 0xf4) as usize] = val,
            0xf8..=0xf9 => self.in_ports[(adr - 0xf4) as usize] = val,
            0xfa..=0xfc => self.timer[(adr - 0xfa) as usize].target = val,
            _ => {}
        }
        self.ram[adr as usize] = val;
    }

    fn record_debug_mmio(&mut self, write: bool, address: u16, value: u8) {
        if !(0xf0..=0xff).contains(&address) { return; }
        if (0xf4..=0xf7).contains(&address) {
            static WINDOWS: std::sync::OnceLock<Vec<(u32, u32)>> = std::sync::OnceLock::new();
            let windows = WINDOWS.get_or_init(|| crate::debug_env::var!("ZELDA3_DEBUG_SPC_MMIO_CYCLES")
                .ok().map(|ranges| ranges.split(',').map(|range| {
                    let (lo, hi) = range.split_once('-').unwrap_or((range, range));
                    (lo.parse().expect("SPC MMIO window start"), hi.parse().expect("SPC MMIO window end"))
                }).collect()).unwrap_or_default());
            if windows.iter().any(|&(lo, hi)| (lo..=hi).contains(&self.cycles)) {
                eprintln!("spc_mmio cycle={} pc={:04x} write={} address={address:04x} value={value:02x}",
                    self.cycles, self.spc.pc, u8::from(write));
            }
        }
        if let Some(instruction) = self.debug_spc_instruction_trace.as_mut().and_then(|trace| trace.last_mut()) {
            assert!(instruction.mmio_count < instruction.mmio.len(), "SPC MMIO trace overflow");
            instruction.mmio[instruction.mmio_count] = [self.cycles, u32::from(write), u32::from(address), u32::from(value)];
            instruction.mmio_count += 1;
        }
    }
}

impl SmpBus for ApuState {
    fn cycles(&mut self, cycles: i32) {
        let before = self.cycles;
        for _ in 0..cycles {
            self.advance_hardware_cycle(false);
        }
        if let Some(trace) = self.debug_spc_bus_trace.as_mut() {
            trace.push(SpcBusTraceEvent {
                kind: 0,
                address: -1,
                value: -1,
                clocks: cycles as u8,
                clock_before: before,
                clock_after: self.cycles,
            });
        }
    }

    fn read(&mut self, address: u16) -> u8 {
        self.cpu_read(address)
    }

    fn write(&mut self, address: u16, value: u8) {
        self.cpu_write(address, value);
    }

    fn read_cycle(&mut self, address: u16) -> u8 {
        self.read_bus_cycle(1, address)
    }

    fn write_cycle(&mut self, address: u16, value: u8) {
        self.write_bus_cycle(2, address, value);
    }

    fn read_stack_cycle(&mut self, address: u16) -> u8 {
        self.read_bus_cycle(3, address)
    }

    fn write_stack_cycle(&mut self, address: u16, value: u8) {
        self.write_bus_cycle(4, address, value);
    }
}

impl ApuState {
    fn read_bus_cycle(&mut self, kind: u8, address: u16) -> u8 {
        let before = self.cycles;
        self.advance_hardware_cycle(false);
        let value = self.cpu_read(address);
        if let Some(trace) = self.debug_spc_bus_trace.as_mut() {
            trace.push(SpcBusTraceEvent {
                kind,
                address: i32::from(address),
                value: i32::from(value),
                clocks: 1,
                clock_before: before,
                clock_after: self.cycles,
            });
        }
        value
    }

    fn write_bus_cycle(&mut self, kind: u8, address: u16, value: u8) {
        let before = self.cycles;
        self.advance_hardware_cycle(false);
        self.cpu_write(address, value);
        if let Some(trace) = self.debug_spc_bus_trace.as_mut() {
            trace.push(SpcBusTraceEvent {
                kind,
                address: i32::from(address),
                value: i32::from(value),
                clocks: 1,
                clock_before: before,
                clock_after: self.cycles,
            });
        }
    }
}

#[cfg(test)]
#[path = "apu_tests.rs"]
mod tests;
