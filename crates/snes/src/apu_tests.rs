use super::*;
use crate::apu::dsp::DSP_KON;
use crate::cycle_spc700::tests::{expand_ledger_sequence, opcode_ledger};
use crate::snes9x_apu_clock::{
    Snes9xApuClockCheckpoint, Snes9xApuClockError, SNES9X_NTSC_APU_CLOCK_DENOMINATOR,
};
use crate::test_bootstrap_fixture::{
    cpu_apu_accesses, first_cc_output_port_writes, records, smp_instruction_boundaries,
    smp_output_port_writes, split_first_cc_cpu_accesses,
};

fn pinned_snes9x_bootstrap_fixture() -> Vec<serde_json::Value> {
    records()
}

fn advance_ipl_to_first_output_store(apu: &mut ApuState) {
    for _ in 0..10_000 {
        if apu.spc.pc == 0xffc9 && apu.smp_coroutine.is_idle() {
            assert_eq!(apu.cycles, 2_394);
            return;
        }
        apu.run_snes9x_micro_step_without_dsp().unwrap();
    }
    panic!(
        "IPL did not reach its first MOV dp,#imm at cycle {}, PC ${:04x}",
        apu.cycles, apu.spc.pc
    );
}

fn snes9x_timer_stage1(timer: ApuTimer, frequency: u8) -> u8 {
    if timer.cycles == 0 || timer.cycles == frequency {
        0
    } else {
        frequency - timer.cycles
    }
}

#[test]
fn canonical_snes9x_apu_dispatch_matches_every_ledger_case_exactly() {
    let (_, ledger) = opcode_ledger();
    let state_rows = expand_ledger_sequence(&ledger["state_sequence"]);
    let dsp_rows = expand_ledger_sequence(&ledger["dsp_state_sequence"]);
    let bus_rows = expand_ledger_sequence(&ledger["bus_event_sequence"]);
    let ram_diff_rows = expand_ledger_sequence(&ledger["ram_diff_sequence"]);
    let cases = ledger["cases"].as_array().unwrap();
    let mut state_index = 0;

    for case in cases {
        let case_id = case["id"].as_i64().unwrap();
        let opcode = case["opcode"].as_u64().unwrap() as u8;
        let expected_stages = case["expected_stages"].as_u64().unwrap() as usize;
        let expected = &state_rows[state_index..state_index + expected_stages];
        state_index += expected_stages;

        let seed = case["seed"]
            .as_array()
            .unwrap()
            .iter()
            .map(|value| value.as_i64().unwrap())
            .collect::<Vec<_>>();
        let mut apu = ApuState::new();
        for (address, value) in apu.ram.iter_mut().enumerate() {
            *value = ((address * 37 + (address >> 8) * 13 + case_id as usize * 17 + 0x5a)
                & 0xff) as u8;
        }
        for override_ in case["ram_overrides"].as_array().unwrap() {
            let override_ = override_.as_array().unwrap();
            apu.ram[override_[0].as_u64().unwrap() as usize] =
                override_[1].as_u64().unwrap() as u8;
        }
        let initial_ram = apu.ram.clone();
        apu.spc = SpcState {
            pc: seed[0] as u16,
            a: seed[1] as u8,
            x: seed[2] as u8,
            y: seed[3] as u8,
            sp: seed[4] as u8,
            c: seed[5] & 0x01 != 0,
            z: seed[5] & 0x02 != 0,
            i: seed[5] & 0x04 != 0,
            h: seed[5] & 0x08 != 0,
            b: seed[5] & 0x10 != 0,
            p: seed[5] & 0x20 != 0,
            v: seed[5] & 0x40 != 0,
            n: seed[5] & 0x80 != 0,
            stopped: false,
            cycles_used: 0,
        };
        apu.rom_readable = seed[6] != 0;
        apu.dsp_adr = seed[7] as u8;
        apu.in_ports[4] = seed[8] as u8;
        apu.in_ports[5] = seed[9] as u8;
        apu.cycles = seed[10] as u32;
        apu.snes9x_dsp = Some(Snes9xDspSidecar {
            machine: Snes9xDspPhaseMachine::power_on(),
            pending_clocks: seed[11] as i32,
            unpublished_samples: Vec::new(),
        });
        for timer in 0..3 {
            let field = 12 + timer * 5;
            let frequency = if timer == 2 { 16 } else { 128 };
            let stage1 = seed[field + 2] as u8;
            apu.timer[timer] = ApuTimer {
                cycles: if stage1 == 0 {
                    frequency
                } else {
                    frequency - stage1
                },
                target: seed[field + 1] as u8,
                divider: seed[field + 3] as u8,
                counter: seed[field + 4] as u8,
                enabled: seed[field] != 0,
            };
        }
        for port in 0..4 {
            apu.in_ports[port] = seed[27 + port] as u8;
        }
        apu.smp_coroutine = SmpCoroutineState {
            enabled: true,
            opcode: None,
            opcode_cycle: 0,
            rd: 0xa101,
            wr: 0xa202,
            dp: 0xa303,
            sp: 0xa404,
            ya: 0xa505,
            bit: 0xa606,
        };
        apu.debug_spc_bus_trace = Some(Vec::new());

        for (stage, expected_row) in expected.iter().enumerate().take(expected_stages) {
            apu.debug_spc_bus_trace.as_mut().unwrap().clear();
            let result = apu.run_snes9x_micro_step_without_dsp().unwrap();
            let actual_psw = apu.spc_get_flags();
            let expected_result = if stage + 1 == expected_stages {
                SmpMicroStepResult::InstructionComplete { opcode }
            } else {
                SmpMicroStepResult::InProgress {
                    opcode,
                    opcode_cycle: (stage + 1) as u8,
                }
            };
            assert_eq!(result, expected_result, "case {case_id} stage {stage}");

            let sidecar = apu.snes9x_dsp.as_ref().unwrap();
            let actual = vec![
                i64::from(apu.spc.pc),
                i64::from(apu.spc.a),
                i64::from(apu.spc.x),
                i64::from(apu.spc.y),
                i64::from(apu.spc.sp),
                i64::from(actual_psw),
                i64::from(opcode),
                if stage + 1 == expected_stages {
                    0
                } else {
                    (stage + 1) as i64
                },
                i64::from(apu.smp_coroutine.rd),
                i64::from(apu.smp_coroutine.wr),
                i64::from(apu.smp_coroutine.dp),
                i64::from(apu.smp_coroutine.sp),
                i64::from(apu.smp_coroutine.ya),
                i64::from(apu.smp_coroutine.bit),
                i64::from(apu.cycles),
                i64::from(sidecar.pending_clocks),
                i64::from(apu.rom_readable),
                i64::from(apu.dsp_adr),
                i64::from(apu.in_ports[4]),
                i64::from(apu.in_ports[5]),
                i64::from(apu.timer[0].enabled),
                i64::from(apu.timer[0].target),
                i64::from(snes9x_timer_stage1(apu.timer[0], 128)),
                i64::from(apu.timer[0].divider),
                i64::from(apu.timer[0].counter),
                i64::from(apu.timer[1].enabled),
                i64::from(apu.timer[1].target),
                i64::from(snes9x_timer_stage1(apu.timer[1], 128)),
                i64::from(apu.timer[1].divider),
                i64::from(apu.timer[1].counter),
                i64::from(apu.timer[2].enabled),
                i64::from(apu.timer[2].target),
                i64::from(snes9x_timer_stage1(apu.timer[2], 16)),
                i64::from(apu.timer[2].divider),
                i64::from(apu.timer[2].counter),
                i64::from(apu.in_ports[0]),
                i64::from(apu.in_ports[1]),
                i64::from(apu.in_ports[2]),
                i64::from(apu.in_ports[3]),
                i64::from(apu.ram[0xf4]),
                i64::from(apu.ram[0xf5]),
                i64::from(apu.ram[0xf6]),
                i64::from(apu.ram[0xf7]),
                (stage + 1) as i64,
                0,
            ];
            assert_eq!(
                actual,
                expected_row[3..48],
                "APU state mismatch in case {case_id} ${opcode:02x} stage {stage} {}",
                case["variant"].as_str().unwrap()
            );

            let expected_bus = bus_rows
                .iter()
                .filter(|row| row[0] == case_id && row[1] == stage as i64)
                .map(|row| row[2..8].to_vec())
                .collect::<Vec<_>>();
            let actual_bus = apu
                .debug_spc_bus_trace
                .as_ref()
                .unwrap()
                .iter()
                .map(|event| {
                    vec![
                        i64::from(event.kind),
                        i64::from(event.address),
                        i64::from(event.value),
                        i64::from(event.clocks),
                        i64::from(event.clock_before),
                        i64::from(event.clock_after),
                    ]
                })
                .collect::<Vec<_>>();
            assert_eq!(
                actual_bus, expected_bus,
                "APU bus mismatch in case {case_id} ${opcode:02x} stage {stage}"
            );

            let expected_ram = ram_diff_rows
                .iter()
                .filter(|row| row[0] == case_id && row[1] == stage as i64)
                .map(|row| (row[2] as usize, row[3] as u8))
                .collect::<Vec<_>>();
            let actual_ram = apu
                .ram
                .iter()
                .zip(&initial_ram)
                .enumerate()
                .filter_map(|(address, (&actual, &before))| {
                    (actual != before).then_some((address, actual))
                })
                .collect::<Vec<_>>();
            assert_eq!(
                actual_ram, expected_ram,
                "APU RAM mismatch in case {case_id} ${opcode:02x} stage {stage}"
            );

            let expected_dsp = dsp_rows
                .iter()
                .filter(|row| row[0] == case_id && row[1] == stage as i64)
                .map(|row| row[3] as u8)
                .collect::<Vec<_>>();
            let actual_dsp = (0..128)
                .map(|address| sidecar.machine.read_register(address))
                .collect::<Vec<_>>();
            assert_eq!(
                actual_dsp, expected_dsp,
                "APU DSP state mismatch in case {case_id} ${opcode:02x} stage {stage}"
            );
        }
    }
}

#[test]
fn scheduled_input_ports_latch_independently_inside_the_cycle_stream() {
    let mut apu = ApuState::new();
    apu.schedule_input_port_writes([(1, 0, 10), (3, 1, 20), (3, 2, 30), (5, 3, 40)]);

    apu.advance_hardware_cycle(false);
    assert_eq!(&apu.in_ports[..4], &[0, 0, 0, 0]);
    apu.advance_hardware_cycle(false);
    assert_eq!(&apu.in_ports[..4], &[10, 0, 0, 0]);
    apu.advance_hardware_cycle(false);
    apu.advance_hardware_cycle(false);
    assert_eq!(&apu.in_ports[..4], &[10, 20, 30, 0]);
    apu.advance_hardware_cycle(false);
    apu.advance_hardware_cycle(false);
    assert_eq!(&apu.in_ports[..4], &[10, 20, 30, 40]);
}

#[test]
fn gaussian_interpolation_matches_snes9x_1_63_rounding() {
    assert_eq!(dsp_gaussian_interpolate(6482, 7612, 8672, 9666, 219), 8516);
    assert_eq!(dsp_gaussian_interpolate(6784, 2266, -1018, -3044, 184), -6);
}

#[test]
fn exact_dsp_drain_preserves_callback_remainder() {
    let mut dsp = DspState::default();
    dsp.sample_buffer[..8].copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8]);
    dsp.sample_offset = 4;
    let mut output = [0i16; 6];

    dsp.drain_samples_exact(&mut output, 3, 2).unwrap();

    assert_eq!(output, [1, 2, 3, 4, 5, 6]);
    assert_eq!(dsp.sample_offset, 1);
    assert_eq!(&dsp.sample_buffer[..2], &[7, 8]);
}

#[test]
fn boot_rom_is_visible_until_control_clears_it() {
    let mut apu = ApuState::new();
    assert_eq!(apu.cpu_read(0xffc0), 0xcd);
    apu.cpu_write(0xf1, 0);
    assert_eq!(apu.cpu_read(0xffc0), 0);
}

#[test]
fn legacy_apu_reset_retains_c_port_sp_and_flags() {
    let mut apu = ApuState::new();
    apu.reset();

    assert_eq!(apu.spc.pc, 0xffc0);
    assert_eq!(apu.spc.sp, 0);
    assert_eq!(
        (
            apu.spc.c, apu.spc.z, apu.spc.h, apu.spc.p, apu.spc.v, apu.spc.n, apu.spc.i,
            apu.spc.b,
        ),
        (false, false, false, false, false, false, false, false)
    );
    assert_eq!(apu.cpu_cycles_left, 7);
    assert_eq!(
        apu.spc.save_c_saveload(),
        vec![0, 0, 0, 0, 0xc0, 0xff, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    );
    assert_eq!(apu.save_c_saveload_prefix()[0x10021], 7);
}

#[test]
fn opt_in_snes9x_coroutine_reset_is_source_exact() {
    let mut apu = ApuState::new();
    apu.reset_snes9x_coroutine();
    let fixture = pinned_snes9x_bootstrap_fixture();
    let reset = &fixture[1];

    assert_eq!(u64::from(apu.spc.pc), reset["pc"].as_u64().unwrap());
    assert_eq!(u64::from(apu.spc.sp), reset["sp"].as_u64().unwrap());
    assert_eq!(
        (
            apu.spc.c, apu.spc.z, apu.spc.h, apu.spc.p, apu.spc.v, apu.spc.n, apu.spc.i,
            apu.spc.b,
        ),
        (false, true, false, false, false, false, false, false)
    );
    assert_eq!(reset["status"], 0x02);
    assert_eq!(apu.cpu_cycles_left, 0);
}

#[test]
fn resumable_ipl_stores_publish_on_exact_snes9x_cycles() {
    let mut apu = ApuState::new();
    apu.reset_snes9x_coroutine();
    advance_ipl_to_first_output_store(&mut apu);
    let fixture = pinned_snes9x_bootstrap_fixture();
    let writes = smp_output_port_writes(&fixture[2]);
    let aa_cycle = writes[0].absolute_cycle;
    let bb_cycle = writes[1].absolute_cycle;
    assert_eq!(writes[0].origin_pc, 0xffc9);
    assert_eq!(writes[0].opcode, 0x8f);
    assert_eq!(writes[0].port, 0);
    assert_eq!(writes[0].value, 0xaa);
    assert_eq!(writes[1].origin_pc, 0xffcc);
    assert_eq!(writes[1].opcode, 0x8f);
    assert_eq!(writes[1].port, 1);
    assert_eq!(writes[1].value, 0xbb);
    assert_eq!(apu.out_ports[..2], [0, 0]);

    assert_eq!(
        apu.run_snes9x_micro_step_without_dsp().unwrap(),
        SmpMicroStepResult::InProgress {
            opcode: 0x8f,
            opcode_cycle: 1,
        }
    );
    assert_eq!(apu.cycles, 2_397);
    assert_eq!(apu.out_ports[..2], [0, 0]);
    assert_eq!(
        apu.run_snes9x_micro_step_without_dsp().unwrap(),
        SmpMicroStepResult::InProgress {
            opcode: 0x8f,
            opcode_cycle: 2,
        }
    );
    assert_eq!(apu.cycles, 2_398);
    assert_eq!(apu.out_ports[..2], [0, 0]);
    assert_eq!(
        apu.run_snes9x_micro_step_without_dsp().unwrap(),
        SmpMicroStepResult::InstructionComplete { opcode: 0x8f }
    );
    assert_eq!(apu.cycles, aa_cycle);
    assert_eq!(apu.out_ports[..2], [0xaa, 0]);

    assert_eq!(
        apu.run_snes9x_micro_step_without_dsp().unwrap(),
        SmpMicroStepResult::InProgress {
            opcode: 0x8f,
            opcode_cycle: 1,
        }
    );
    assert_eq!(apu.cycles, 2_402);
    assert_eq!(apu.out_ports[..2], [0xaa, 0]);
    assert_eq!(
        apu.run_snes9x_micro_step_without_dsp().unwrap(),
        SmpMicroStepResult::InProgress {
            opcode: 0x8f,
            opcode_cycle: 2,
        }
    );
    assert_eq!(apu.cycles, 2_403);
    assert_eq!(apu.out_ports[..2], [0xaa, 0]);
    assert_eq!(
        apu.run_snes9x_micro_step_without_dsp().unwrap(),
        SmpMicroStepResult::InstructionComplete { opcode: 0x8f }
    );
    assert_eq!(apu.cycles, bb_cycle);
    assert_eq!(apu.out_ports[..2], [0xaa, 0xbb]);
}

#[test]
fn host_port_probe_retains_the_pinned_ipl_instruction_across_a_cpu_poll() {
    let fixture = pinned_snes9x_bootstrap_fixture();
    let expected = smp_output_port_writes(&fixture[2]);
    let mut apu = ApuState::new();
    apu.reset();
    apu.spc.sp = 0xef;
    apu.spc.z = true;
    while apu.spc.pc != 0xffc9 {
        apu.run_instruction_with_host_ports_without_dsp(|_, _, _| {}).unwrap();
    }
    apu.schedule_input_port_event(2401, 2, 0x55);
    let mut complete = apu.clone();
    let start = apu.cycles;
    let mut probe = ApuHostPortProbe::new(apu).unwrap();
    assert_eq!(probe.machine().cycles, start, "handoff must not reset the clock");
    assert_eq!(probe.machine().spc.pc, 0xffc9);
    while probe.machine().cycles < 2398 { probe.step().unwrap(); }
    assert_eq!(probe.machine().cycles, 2398);
    assert_eq!(probe.machine().out_ports[0], 0, "the AA store is still in the future");
    assert!(!probe.at_instruction_boundary());
    assert!(matches!(ApuHostPortProbe::new(probe.machine().clone()),
        Err(ApuHostPortProbeError::InvalidBoundary)));
    probe = match probe.into_machine() {
        Err(retained) => *retained,
        Ok(_) => panic!("partial SPC instruction escaped into a legacy machine"),
    };
    probe.write_cpu_port(3, 0x66).unwrap();
    let mut observed = Vec::new();
    let mut last = [0; 4];
    while probe.machine().out_ports[1] != 0xbb {
        probe.step().unwrap();
        let machine = probe.machine();
        for (port, (&out_port, &last_port)) in machine.out_ports[..2].iter().zip(last[..2].iter()).enumerate() {
            if out_port != last_port {
                observed.push((machine.cycles, port, out_port));
            }
        }
        last = machine.out_ports;
    }
    assert_eq!(observed, vec![(expected[0].absolute_cycle, 0, 0xaa),
        (expected[1].absolute_cycle, 1, 0xbb)]);
    assert!(probe.at_instruction_boundary());
    let resumed = probe.into_machine().unwrap_or_else(|_| panic!("completed instruction retained"));
    complete.in_ports[3] = 0x66;
    for _ in 0..2 {
        complete.run_instruction_with_host_ports_without_dsp(|_, _, _| {}).unwrap();
    }
    assert_eq!(resumed.in_ports, complete.in_ports);
    assert_eq!(resumed.in_ports[2..4], [0x55, 0x66]);
    assert_eq!(resumed.out_ports, complete.out_ports);
    assert_eq!((resumed.cycles, resumed.spc.pc, resumed.spc.cycles_used),
        (complete.cycles, complete.spc.pc, complete.spc.cycles_used));
    for (address, (&actual, &expected)) in resumed.ram.iter().zip(&complete.ram).enumerate() {
        assert_eq!(actual, expected, "SPC RAM ${address:04x}");
    }
    assert!(!resumed.smp_coroutine.is_enabled());
}

/// Build the retained continuation the native route would hand over: the
/// original IPL boot ROM executed on the legacy complete-instruction
/// executor up to its CPU-poll loop. Nothing is seeded from a snapshot.
fn retained_legacy_ipl_continuation() -> ApuState {
    let mut apu = ApuState::new();
    apu.reset();
    apu.spc.sp = 0xef;
    apu.spc.z = true;
    for _ in 0..10_000 {
        if apu.spc.pc == 0xffc9 {
            return apu;
        }
        apu.run_instruction_with_host_ports_without_dsp(|_, _, _| {})
            .unwrap();
    }
    panic!("the IPL boot ROM never reached its CPU-poll loop");
}

#[test]
fn retained_continuation_port_timing_matches_the_pinned_cold_ipl_handshake() {
    let fixture = pinned_snes9x_bootstrap_fixture();
    let accesses = cpu_apu_accesses(&fixture[2]);
    let (reset_writes, handshake) = split_first_cc_cpu_accesses(&accesses);

    let apu = retained_legacy_ipl_continuation();
    let retained_cycles = apu.cycles;
    // Pinned Snes9x reaches the same boundary at the same SMP cycle.
    assert_eq!(retained_cycles, 2_394);
    // Every CPU access the recorded run made before this boundary writes
    // the value the machine already holds, so replaying them could not
    // change the continuation and skipping them cannot hide a difference.
    for event in reset_writes {
        assert!(!event.is_read);
        assert!(event.apu_cycle_after < retained_cycles);
        assert_eq!(apu.in_ports[usize::from(event.port & 3)], event.value);
    }
    assert!(retained_cycles <= handshake[0].apu_cycle_before);

    // `S9xAPUExecute` keeps pseudo-step overshoot as positive credit. A
    // machine that has executed `retained_cycles` while the CPU master
    // clock reference is still zero therefore holds exactly that credit;
    // no remainder has accumulated yet.
    let clock = Snes9xApuClockCheckpoint::new(0, 0, i64::from(retained_cycles)).unwrap();
    let probe = ApuHostPortProbe::new(apu).unwrap();
    let mut timing = ApuHostPortTiming::new(probe, clock).unwrap();

    for event in handshake {
        let at = event.absolute_master_cycle();
        if event.is_read {
            assert_eq!(
                timing.read_cpu_port_at(at, event.port).unwrap(),
                event.value,
                "port ${:04x} read at {at}",
                0x2140 + u16::from(event.port & 3)
            );
        } else {
            let before = timing.machine().in_ports[usize::from(event.port & 3)];
            timing
                .write_cpu_port_at(at, event.port, event.value)
                .unwrap();
            assert_eq!(
                timing.machine().in_ports[usize::from(event.port & 3)],
                event.value
            );
            // The CC publication happens after synchronization: the
            // just-completed CMP/branch still observed the old latch.
            if event.port == 0 && event.value == 0xcc {
                assert_eq!(before, 0);
                assert_eq!(timing.machine().cycles, 2_431);
                assert_eq!(timing.machine().spc.pc, 0xffcf);
                assert!(!timing.machine().spc.z);
            }
        }
        assert_eq!(timing.machine().cycles, event.apu_cycle_after);
    }

    assert_eq!(timing.machine().cycles, 2_461);
    assert_eq!(timing.machine().spc.pc, 0xfff7);
    assert_eq!(timing.machine().out_ports, [0xcc, 0xbb, 0, 0]);
    // The owner hands the continuation back at a complete instruction.
    let returned = timing
        .into_probe()
        .unwrap_or_else(|_| panic!("a completed instruction must be returnable"));
    assert!(returned.at_instruction_boundary());
}

#[test]
fn retained_continuation_timing_rejects_incoherent_clock_and_suspended_instructions() {
    let apu = retained_legacy_ipl_continuation();
    let retained_cycles = apu.cycles;

    // A completed instruction boundary cannot simultaneously owe the SMP
    // execution `S9xAPUExecute` has already performed.
    let debt = Snes9xApuClockCheckpoint::new(0, 0, -1).unwrap();
    assert!(matches!(
        ApuHostPortTiming::new(ApuHostPortProbe::new(apu.clone()).unwrap(), debt),
        Err(ApuHostPortTimingError::RetainedSmpDebt(-1))
    ));

    // A remainder outside the pinned NTSC denominator is not a clock state.
    assert!(matches!(
        Snes9xApuClockCheckpoint::new(0, SNES9X_NTSC_APU_CLOCK_DENOMINATOR, 0),
        Err(Snes9xApuClockError::InvalidRemainder { .. })
    ));

    // A suspended SPC instruction may not be adopted by a clock owner.
    let mut probe = ApuHostPortProbe::new(apu).unwrap();
    probe.step().unwrap();
    assert!(!probe.at_instruction_boundary());
    let clock = Snes9xApuClockCheckpoint::new(0, 0, i64::from(retained_cycles)).unwrap();
    assert!(matches!(
        ApuHostPortTiming::new(probe, clock),
        Err(ApuHostPortTimingError::SuspendedInstruction)
    ));
}

#[test]
fn host_port_probe_rejects_unfinished_legacy_cycles_and_exact_dsp_owners() {
    let mut apu = ApuState::new();
    apu.reset();
    assert!(matches!(ApuHostPortProbe::new(apu), Err(ApuHostPortProbeError::InvalidBoundary)));
    let mut exact = ApuState::new();
    exact.reset_snes9x_coroutine();
    assert!(matches!(ApuHostPortProbe::new(exact), Err(ApuHostPortProbeError::InvalidBoundary)));
}

#[test]
fn host_port_callbacks_observe_the_pinned_ipl_store_boundaries() {
    let fixture = pinned_snes9x_bootstrap_fixture();
    let expected = smp_output_port_writes(&fixture[2]);
    let mut apu = ApuState::new();
    apu.reset();
    apu.spc.sp = 0xef;
    apu.spc.z = true;
    while apu.spc.pc != 0xffc9 {
        apu.run_instruction_with_host_ports_without_dsp(|_, _, _| {}).unwrap();
        assert!(apu.cycles < expected[0].absolute_cycle);
    }
    let mut observations = Vec::new();
    for _ in 0..2 {
        apu.run_instruction_with_host_ports_without_dsp(|cycle, _, output| {
            observations.push((cycle, output));
        }).unwrap();
    }
    // The pinned CPU/APU handshake can poll after the operand read at
    //2398, before the first AA output store at2400. Whole-instruction
    // callbacks would expose that later AA value to the earlier poll.
    assert!(observations.iter().any(|&(cycle, output)| cycle == 2398 && output[0] == 0));
    assert_eq!(observations.iter().find(|(_, output)| output[0] == 0xaa).unwrap().0,
        expected[0].absolute_cycle);
    assert_eq!(observations.iter().find(|(_, output)| output[1] == 0xbb).unwrap().0,
        expected[1].absolute_cycle);
    assert!(apu.smp_coroutine.is_idle());
    apu.run_cycle_sequenced_instruction_without_dsp();
}

#[test]
fn resumable_only_cold_ipl_reaches_fixture_cc_handshake() {
    let fixture = pinned_snes9x_bootstrap_fixture();
    let bootstrap = &fixture[2];
    let all_expected_writes = smp_output_port_writes(bootstrap);
    let expected_writes = first_cc_output_port_writes(&all_expected_writes);
    let cc_cycle = expected_writes.last().unwrap().absolute_cycle;
    let expected_instructions = smp_instruction_boundaries(bootstrap)
        .into_iter()
        .take_while(|instruction| instruction.absolute_end_cycle <= cc_cycle)
        .map(|instruction| {
            (
                instruction.origin_pc,
                instruction.opcode,
                instruction.absolute_start_cycle,
                instruction.absolute_end_cycle,
                instruction.op_step_calls,
                instruction.max_continuation_opcode_cycle,
            )
        })
        .collect::<Vec<_>>();

    let mut apu = ApuState::new();
    apu.reset_snes9x_coroutine();
    let cpu_accesses = cpu_apu_accesses(bootstrap);
    let (_, handshake) = split_first_cc_cpu_accesses(&cpu_accesses);
    for event in handshake.iter().filter(|event| !event.is_read) {
        apu.schedule_input_port_event(event.apu_cycle_after, event.port, event.value);
    }

    let mut observed_writes = Vec::new();
    let mut observed_instructions = Vec::new();
    let mut instruction = None;
    let mut previous_ports = apu.out_ports;
    for _ in 0..5_000 {
        if apu.smp_coroutine.is_idle() {
            let origin_pc = apu.spc.pc;
            let opcode = apu.cpu_read(origin_pc);
            instruction = Some((origin_pc, opcode, apu.cycles, 0u8, 0u8));
        }
        let result = apu.run_snes9x_micro_step_without_dsp().unwrap();
        let (_, result_opcode_cycle) = match result {
            SmpMicroStepResult::InProgress {
                opcode,
                opcode_cycle,
            } => (opcode, opcode_cycle),
            SmpMicroStepResult::InstructionComplete { opcode } => (opcode, 0),
        };
        let active = instruction.as_mut().unwrap();
        active.3 += 1;
        active.4 = active.4.max(result_opcode_cycle);
        for (port, (&out_port, &prev_port)) in apu.out_ports.iter().zip(previous_ports.iter()).enumerate() {
            if out_port != prev_port {
                observed_writes.push((
                    apu.cycles,
                    active.0,
                    match result {
                        SmpMicroStepResult::InProgress { opcode, .. }
                        | SmpMicroStepResult::InstructionComplete { opcode } => opcode,
                    },
                    port as u8,
                    out_port,
                ));
            }
        }
        previous_ports = apu.out_ports;
        if matches!(result, SmpMicroStepResult::InstructionComplete { .. }) {
            let (origin_pc, opcode, start_cycle, op_step_calls, max_opcode_cycle) =
                instruction.take().unwrap();
            observed_instructions.push((
                origin_pc,
                opcode,
                start_cycle,
                apu.cycles,
                op_step_calls,
                max_opcode_cycle,
            ));
        }
        if apu.out_ports[0] == 0xcc {
            assert_eq!(
                result,
                SmpMicroStepResult::InstructionComplete { opcode: 0xc4 }
            );
            break;
        }
    }

    assert_eq!(observed_instructions.len(), expected_instructions.len());
    assert_eq!(observed_instructions, expected_instructions);
    let expected = expected_writes
        .iter()
        .map(|event| {
            (
                event.absolute_cycle,
                event.origin_pc,
                event.opcode,
                event.port,
                event.value,
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(observed_writes, expected);
    assert_eq!(apu.cycles, 2_461);
    assert_eq!(apu.spc.pc, 0xfff7);
    assert_eq!(apu.out_ports, [0xcc, 0xbb, 0, 0]);
}

#[test]
fn resumable_ipl_uploads_zelda_driver_prefix_and_hands_off_to_0800() {
    // Actual Zelda ROM bytes at $99:8000, the start of the $0800 SPC
    // driver upload. Zero-filling the rest of its first transfer page keeps
    // the source bytes while deterministically exercising IPL page carry.
    const ZELDA_DRIVER_PREFIX: [u8; 4] = [0x20, 0xcd, 0xcf, 0xbd];
    let mut upload_page = [0; 0x100];
    upload_page[..ZELDA_DRIVER_PREFIX.len()].copy_from_slice(&ZELDA_DRIVER_PREFIX);

    let mut apu = ApuState::new();
    apu.reset_snes9x_coroutine();
    apu.write_snes_port(0, 0xcc);
    apu.write_snes_port(1, 1);
    apu.write_snes_port(2, 0x00);
    apu.write_snes_port(3, 0x08);

    let mut seen_opcodes = std::collections::BTreeSet::new();
    for _ in 0..5_000 {
        if apu.smp_coroutine.is_idle() {
            seen_opcodes.insert(apu.cpu_read(apu.spc.pc));
        }
        apu.run_snes9x_micro_step_without_dsp().unwrap();
        if apu.out_ports[0] == 0xcc && apu.spc.pc == 0xfff7 {
            break;
        }
    }
    assert_eq!(apu.out_ports[..2], [0xcc, 0xbb]);

    apu.write_snes_port(0, 0);
    apu.write_snes_port(1, upload_page[0]);
    let mut previous_ack = 0xcc;
    let mut terminal_sent = false;
    let mut active_instruction = None;
    let mut post_cc_shapes = std::collections::BTreeSet::new();
    for _ in 0..20_000 {
        if apu.smp_coroutine.is_idle() {
            let opcode = apu.cpu_read(apu.spc.pc);
            seen_opcodes.insert(opcode);
            active_instruction = Some((opcode, apu.cycles, 0u8, 0u8));
        }
        let result = apu.run_snes9x_micro_step_without_dsp().unwrap();
        let active = active_instruction.as_mut().unwrap();
        active.2 += 1;
        if let SmpMicroStepResult::InProgress { opcode_cycle, .. } = result {
            active.3 = active.3.max(opcode_cycle);
        }
        if matches!(result, SmpMicroStepResult::InstructionComplete { .. }) {
            let (opcode, start_cycle, calls, max_opcode_cycle) =
                active_instruction.take().unwrap();
            post_cc_shapes.insert((opcode, apu.cycles - start_cycle, calls, max_opcode_cycle));
        }

        let ack = apu.out_ports[0];
        if ack != previous_ack {
            previous_ack = ack;
            let byte_index = usize::from(ack);
            if !terminal_sent && byte_index < upload_page.len() {
                if byte_index + 1 < upload_page.len() {
                    apu.write_snes_port(1, upload_page[byte_index + 1]);
                    apu.write_snes_port(0, ack.wrapping_add(1));
                } else {
                    // Skip one counter value to end the block, provide the
                    // terminal entry address, and set port1=0 so IPL exits.
                    apu.write_snes_port(0, ack.wrapping_add(2));
                    apu.write_snes_port(1, 0);
                    apu.write_snes_port(2, 0x00);
                    apu.write_snes_port(3, 0x08);
                    terminal_sent = true;
                }
            }
        }
        if apu.spc.pc == 0x0800 {
            break;
        }
    }

    assert_eq!(&apu.ram[0x0800..0x0900], &upload_page);
    assert_eq!(apu.spc.pc, 0x0800);
    for opcode in [
        0xdd, 0x5d, 0xeb, 0x7e, 0xe4, 0xcb, 0xd7, 0xfc, 0xab, 0x10, 0x1f,
    ] {
        assert!(
            seen_opcodes.contains(&opcode),
            "IPL did not execute ${opcode:02x}"
        );
    }
    for shape in [
        (0xdd, 2, 1, 0),
        (0x5d, 2, 1, 0),
        (0xeb, 3, 2, 1),
        (0x7e, 3, 2, 1),
        (0xe4, 3, 2, 1),
        (0xcb, 4, 3, 2),
        (0xd7, 7, 5, 4),
        (0xfc, 2, 1, 0),
        (0xab, 4, 1, 0),
        (0x10, 2, 1, 0),
        (0x10, 4, 1, 0),
        (0x1f, 6, 1, 0),
    ] {
        assert!(
            post_cc_shapes.contains(&shape),
            "IPL did not execute source pseudo-step shape {shape:?}"
        );
    }
}

#[test]
fn d7_indirect_upload_write_restores_mid_pseudo_case_scratch() {
    let mut apu = ApuState::new();
    apu.reset_snes9x_coroutine();
    apu.spc.pc = 0xffe2;
    apu.spc.a = 0x5a;
    apu.spc.y = 3;
    apu.ram[0] = 0x00;
    apu.ram[1] = 0x08;

    for expected_cycle in [1, 2, 3] {
        assert_eq!(
            apu.run_snes9x_micro_step_without_dsp().unwrap(),
            SmpMicroStepResult::InProgress {
                opcode: 0xd7,
                opcode_cycle: expected_cycle,
            }
        );
    }
    assert_eq!(apu.cycles, 5);

    let checkpoint = apu.capture_snes9x_coroutine_checkpoint().unwrap();
    let checkpoint: Snes9xSmpCoroutineCheckpoint =
        serde_json::from_slice(&serde_json::to_vec(&checkpoint).unwrap()).unwrap();
    let mut restored: ApuState =
        serde_json::from_slice(&serde_json::to_vec(&apu).unwrap()).unwrap();
    restored
        .restore_snes9x_coroutine_checkpoint(checkpoint)
        .unwrap();

    for resumed in [&mut apu, &mut restored] {
        assert_eq!(
            resumed.run_snes9x_micro_step_without_dsp().unwrap(),
            SmpMicroStepResult::InProgress {
                opcode: 0xd7,
                opcode_cycle: 4,
            }
        );
        assert_eq!(resumed.cycles, 6);
        assert_eq!(resumed.ram[0x0803], 0);
        assert_eq!(
            resumed.run_snes9x_micro_step_without_dsp().unwrap(),
            SmpMicroStepResult::InstructionComplete { opcode: 0xd7 }
        );
        assert_eq!(resumed.cycles, 7);
        assert_eq!(resumed.spc.pc, 0xffe4);
        assert_eq!(resumed.ram[0x0803], 0x5a);
    }
}

#[test]
fn atomic_zero_dispatches_with_one_owned_fetch() {
    let mut apu = ApuState::new();
    apu.reset_snes9x_coroutine();
    apu.rom_readable = false;
    apu.spc.pc = 0x0200;
    apu.ram[0x0200] = 0x00;
    apu.debug_spc_bus_trace = Some(Vec::new());

    assert_eq!(
        apu.run_snes9x_micro_step_without_dsp().unwrap(),
        SmpMicroStepResult::InstructionComplete { opcode: 0x00 }
    );
    assert_eq!((apu.cycles, apu.spc.pc), (2, 0x0201));
    let fetches = apu
        .debug_spc_bus_trace
        .as_ref()
        .unwrap()
        .iter()
        .filter(|event| event.kind == 1 && event.address == 0x0200)
        .collect::<Vec<_>>();
    assert_eq!(fetches.len(), 1);
    assert_eq!(fetches[0].value, 0x00);
}

#[test]
fn resumable_smp_state_survives_clone_and_serde_mid_instruction() {
    let mut apu = ApuState::new();
    apu.reset_snes9x_coroutine();
    advance_ipl_to_first_output_store(&mut apu);
    assert!(matches!(
        apu.run_snes9x_micro_step_without_dsp().unwrap(),
        SmpMicroStepResult::InProgress { opcode: 0x8f, .. }
    ));
    assert_eq!(apu.cycles, 2_397);

    let checkpoint = apu.capture_snes9x_coroutine_checkpoint().unwrap();
    let checkpoint_json = serde_json::to_vec(&checkpoint).unwrap();
    let checkpoint: Snes9xSmpCoroutineCheckpoint =
        serde_json::from_slice(&checkpoint_json).unwrap();

    let mut cloned = apu.clone();
    cloned.smp_coroutine = SmpCoroutineState::default();
    cloned
        .restore_snes9x_coroutine_checkpoint(checkpoint)
        .unwrap();

    let machine_json = serde_json::to_vec(&apu).unwrap();
    let mut restored: ApuState = serde_json::from_slice(&machine_json).unwrap();
    assert!(restored.capture_snes9x_coroutine_checkpoint().is_none());
    restored
        .restore_snes9x_coroutine_checkpoint(checkpoint)
        .unwrap();
    for resumed in [&mut cloned, &mut restored] {
        assert_eq!(
            resumed.run_snes9x_micro_step_without_dsp().unwrap(),
            SmpMicroStepResult::InProgress {
                opcode: 0x8f,
                opcode_cycle: 2,
            }
        );
        assert_eq!(resumed.cycles, 2_398);
        assert_eq!(resumed.out_ports[0], 0);
        assert_eq!(
            resumed.run_snes9x_micro_step_without_dsp().unwrap(),
            SmpMicroStepResult::InstructionComplete { opcode: 0x8f }
        );
        assert_eq!(resumed.cycles, 2_399);
        assert_eq!(resumed.out_ports[0], 0xaa);
    }
}

#[test]
fn coroutine_sidecar_is_absent_from_apu_machine_serialization() {
    let ordinary = ApuState::new();
    let ordinary_json = serde_json::to_vec(&ordinary).unwrap();

    let mut with_sidecar = ordinary.clone();
    with_sidecar.smp_coroutine = SmpCoroutineState::enabled();
    with_sidecar.snes9x_dsp = Some(Snes9xDspSidecar::power_on());
    let with_sidecar_json = serde_json::to_vec(&with_sidecar).unwrap();

    assert_eq!(with_sidecar_json, ordinary_json);
    assert!(!String::from_utf8(ordinary_json)
        .unwrap()
        .contains("smp_coroutine"));
}

#[test]
fn exact_dsp_samples_transfer_once_and_checkpoint_with_shared_ram() {
    let mut apu = ApuState::new();
    apu.reset_snes9x_coroutine();
    for main_output in [[111, 222], [333, 444]] {
        let sidecar = apu.snes9x_dsp.as_mut().unwrap();
        let mut dsp = sidecar.machine.checkpoint();
        dsp.phase = 27;
        dsp.registers[0x6c] = 0;
        dsp.registers[0x1c] = 127;
        dsp.main_output = main_output;
        sidecar.machine = Snes9xDspPhaseMachine::from_checkpoint(dsp).unwrap();
        sidecar.pending_clocks = 1;
        apu.synchronize_snes9x_dsp();
    }
    let receipt = apu.take_snes9x_dsp_samples();
    assert_eq!(receipt.samples, [[111, 220], [333, 440]]);
    assert!(apu.take_snes9x_dsp_samples().samples.is_empty());

    apu.ram[0x4321] = 0x9a;
    let checkpoint = apu.capture_snes9x_apu_coroutine_checkpoint().unwrap();
    let checkpoint: Snes9xApuCoroutineCheckpoint =
        serde_json::from_slice(&serde_json::to_vec(&checkpoint).unwrap()).unwrap();
    let mut restored: ApuState =
        serde_json::from_slice(&serde_json::to_vec(&apu).unwrap()).unwrap();
    restored
        .restore_snes9x_apu_coroutine_checkpoint(checkpoint.clone())
        .unwrap();
    assert_eq!(
        restored.capture_snes9x_apu_coroutine_checkpoint(),
        Some(checkpoint)
    );
    assert_eq!(restored.ram[0x4321], 0x9a);
}

#[test]
fn exact_checkpoint_rejects_negative_debt_and_mixed_machine_pairs() {
    let mut apu = ApuState::new();
    apu.reset_snes9x_coroutine();
    let checkpoint = apu.capture_snes9x_apu_coroutine_checkpoint().unwrap();

    let mut mixed: ApuState =
        serde_json::from_slice(&serde_json::to_vec(&apu).unwrap()).unwrap();
    mixed.out_ports[0] ^= 1;
    assert_eq!(
        mixed.restore_snes9x_apu_coroutine_checkpoint(checkpoint.clone()),
        Err(Snes9xApuCoroutineCheckpointError::MachineIdentityMismatch)
    );

    let mut negative = checkpoint;
    negative.smp.dsp_clock = -1;
    assert_eq!(
        apu.restore_snes9x_apu_coroutine_checkpoint(negative),
        Err(Snes9xApuCoroutineCheckpointError::NegativeDspClock { clocks: -1 })
    );
}

#[test]
fn exact_checkpoint_rejects_noncanonical_scheduled_input_events_before_mutation() {
    let mut apu = ApuState::new();
    apu.reset_snes9x_coroutine();
    apu.schedule_input_port_event(10, 0, 1);
    apu.schedule_input_port_event(20, 1, 2);
    let before = apu.capture_snes9x_apu_coroutine_checkpoint().unwrap();

    let mut reversed = before.clone();
    reversed.scheduled_input_port_writes.swap(0, 1);
    assert_eq!(
        apu.restore_snes9x_apu_coroutine_checkpoint(reversed),
        Err(Snes9xApuCoroutineCheckpointError::ScheduledInputPortOrder { index: 1 })
    );
    assert_eq!(
        apu.capture_snes9x_apu_coroutine_checkpoint(),
        Some(before.clone())
    );

    let mut invalid_port = before.clone();
    invalid_port.scheduled_input_port_writes[0].1 = 4;
    assert_eq!(
        apu.restore_snes9x_apu_coroutine_checkpoint(invalid_port),
        Err(Snes9xApuCoroutineCheckpointError::ScheduledInputPort { index: 0, port: 4 })
    );
    assert_eq!(apu.capture_snes9x_apu_coroutine_checkpoint(), Some(before));
}

#[test]
fn malformed_smp_checkpoints_are_rejected_before_apu_mutation() {
    let mut apu = ApuState::new();
    apu.reset_snes9x_coroutine();
    let base =
        serde_json::to_value(apu.capture_snes9x_apu_coroutine_checkpoint().unwrap()).unwrap();

    let mut idle_cycle = base.clone();
    idle_cycle["smp"]["opcode"] = serde_json::Value::Null;
    idle_cycle["smp"]["opcode_cycle"] = 1.into();
    let mut atomic = base.clone();
    atomic["smp"]["opcode"] = 0.into();
    atomic["smp"]["opcode_cycle"] = 1.into();
    let mut split_cycle_zero = base.clone();
    split_cycle_zero["smp"]["opcode"] = 0x8f.into();
    split_cycle_zero["smp"]["opcode_cycle"] = 0.into();
    let mut split_terminal = base;
    split_terminal["smp"]["opcode"] = 0x8f.into();
    split_terminal["smp"]["opcode_cycle"] = 3.into();

    let cases = [
        (
            idle_cycle,
            Snes9xSmpCoroutineCheckpointError::IdleOpcodeCycle { opcode_cycle: 1 },
        ),
        (
            atomic,
            Snes9xSmpCoroutineCheckpointError::UnsupportedOpcode { opcode: 0 },
        ),
        (
            split_cycle_zero,
            Snes9xSmpCoroutineCheckpointError::InvalidOpcodeCycle {
                opcode: 0x8f,
                opcode_cycle: 0,
                stage_count: 3,
            },
        ),
        (
            split_terminal,
            Snes9xSmpCoroutineCheckpointError::InvalidOpcodeCycle {
                opcode: 0x8f,
                opcode_cycle: 3,
                stage_count: 3,
            },
        ),
    ];

    for (json, expected) in cases {
        let malformed: Snes9xApuCoroutineCheckpoint = serde_json::from_value(json).unwrap();
        let machine_before = serde_json::to_vec(&apu).unwrap();
        let sidecar_before = apu.capture_snes9x_apu_coroutine_checkpoint().unwrap();
        assert_eq!(
            apu.restore_snes9x_apu_coroutine_checkpoint(malformed),
            Err(Snes9xApuCoroutineCheckpointError::Smp(expected))
        );
        assert_eq!(serde_json::to_vec(&apu).unwrap(), machine_before);
        assert_eq!(
            apu.capture_snes9x_apu_coroutine_checkpoint(),
            Some(sidecar_before)
        );
    }
}

#[test]
fn bootstrap_checkpoint_is_rejected_after_dsp_synchronization() {
    let mut apu = ApuState::new();
    apu.reset_snes9x_coroutine();
    let bootstrap = apu.capture_snes9x_coroutine_checkpoint().unwrap();
    apu.advance_hardware_cycle(false);
    apu.dsp_adr = 0x7c;
    let _ = apu.cpu_read(0xf3);

    assert!(apu.capture_snes9x_coroutine_checkpoint().is_none());
    assert_eq!(
        apu.restore_snes9x_coroutine_checkpoint(bootstrap),
        Err(Snes9xApuCoroutineCheckpointError::BootstrapCheckpointAfterDspSync)
    );
}

#[test]
#[should_panic(expected = "legacy APU cycle execution cannot run")]
fn exact_sidecar_rejects_legacy_cycle_execution() {
    let mut apu = ApuState::new();
    apu.reset_snes9x_coroutine();
    apu.cycle();
}

#[test]
fn timers_increment_and_clear_on_read() {
    let mut apu = ApuState::new();
    apu.cpu_write(0xfa, 1);
    apu.cpu_write(0xf1, 1);
    for _ in 0..128 {
        apu.cycle();
    }
    assert_eq!(apu.cpu_read(0xfd), 1);
    assert_eq!(apu.cpu_read(0xfd), 0);
}

#[test]
fn timer_tick_is_visible_to_mmio_read_on_the_same_hardware_cycle() {
    let mut apu = ApuState::new();
    apu.rom_readable = false;
    apu.spc.pc = 0x0200;
    apu.ram[0x0200..0x0203].copy_from_slice(&[0xec, 0xfd, 0x00]);
    apu.timer[0] = ApuTimer {
        cycles: 4,
        divider: 0,
        target: 1,
        counter: 0,
        enabled: true,
    };

    apu.run_cycle_sequenced_instruction_without_dsp();

    assert_eq!(apu.spc.y, 1);
    assert_eq!(apu.timer[0].counter, 0);
}

#[test]
fn instruction_observer_preserves_timer_read_before_at_and_after_tick() {
    for timer in 0..3 {
        for (remaining, expected) in [(3, 1), (4, 1), (5, 0)] {
            let mut apu = ApuState::new();
            apu.rom_readable = false;
            apu.spc.pc = 0x0200;
            apu.ram[0x0200..0x0203].copy_from_slice(&[0xec, 0xfd + timer as u8, 0]);
            apu.timer[timer] = ApuTimer {
                cycles: remaining, divider: 0, target: 1, counter: 0, enabled: true,
            };
            let mut control = apu.clone();
            apu.debug_spc_instruction_trace = Some(Vec::new());
            apu.run_cycle_sequenced_instruction_without_dsp();
            control.run_cycle_sequenced_instruction_without_dsp();
            let trace = apu.debug_spc_instruction_trace.take().unwrap();
            assert_eq!(trace.len(), 1);
            assert_eq!(trace[0].timers[timer].cycles, remaining);
            assert_eq!(trace[0].mmio_count, 1);
            assert_eq!(trace[0].mmio[0], [4, 0, 0xfd + timer as u32, expected]);
            assert_eq!(apu.spc.y, expected as u8);
            assert_eq!(apu.timer[timer].counter, 0);
            assert_eq!(apu.save_c_saveload_prefix(), control.save_c_saveload_prefix());
        }
    }
}

#[test]
fn timing_only_cycle_matches_spc_and_timers_without_rendering_dsp() {
    let mut full = ApuState::new();
    full.reset();
    let mut timing_only = full.clone();

    for _ in 0..1_000 {
        full.cycle();
        timing_only.cycle_without_dsp();
    }

    assert_eq!(timing_only.cycles, full.cycles);
    assert_eq!(timing_only.cpu_cycles_left, full.cpu_cycles_left);
    assert_eq!(
        timing_only.spc.save_c_saveload(),
        full.spc.save_c_saveload()
    );
    assert_eq!(timing_only.ram, full.ram);
    assert_eq!(timing_only.in_ports, full.in_ports);
    assert_eq!(timing_only.out_ports, full.out_ports);
    for (timing, rendered) in timing_only.timer.iter().zip(&full.timer) {
        assert_eq!(timing.cycles, rendered.cycles);
        assert_eq!(timing.divider, rendered.divider);
        assert_eq!(timing.target, rendered.target);
        assert_eq!(timing.counter, rendered.counter);
        assert_eq!(timing.enabled, rendered.enabled);
    }
    assert_eq!(timing_only.dsp.sample_offset, 0);
    assert!(full.dsp.sample_offset > 0);
}

#[test]
fn imports_instruction_boundary_snes9x_smp_state() {
    const RAM_BYTES: usize = 0x10000;
    let mut snd = vec![0; RAM_BYTES + 41 * 4 + 0x80];
    snd[0x0800] = 0x20;
    snd[0xf4..0xf8].copy_from_slice(&[1, 2, 3, 4]);
    let mut cursor = RAM_BYTES;
    let mut push = |value: u32| {
        snd[cursor..cursor + 4].copy_from_slice(&value.to_le_bytes());
        cursor += 4;
    };
    push(0); // clock
    push(0xeb); // previous opcode number
    push(0); // instruction boundary
    push(0x0f9b); // pc
    push(0xcb); // sp
    push(0x20); // a
    push(4); // x
    push(10); // y
    for flag in [0, 0, 0, 0, 0, 0, 1, 0] {
        push(flag);
    }
    push(0); // IPL hidden
    push(0x11); // DSP address
    push(0xaa); // $f8
    push(0xbb); // $f9
    for value in [1, 16, 113, 8, 3, 0, 0, 113, 0, 0, 0, 0, 1, 0, 0] {
        push(value);
    }
    for _ in 0..6 {
        push(0);
    }
    snd[RAM_BYTES + 41 * 4 + 0x4c] = 0x80;

    let mut apu = ApuState::new();
    apu.load_snes9x_1_63_smp_state(&snd).unwrap();

    assert_eq!(apu.spc.pc, 0x0f9b);
    assert_eq!(
        (apu.spc.a, apu.spc.x, apu.spc.y, apu.spc.sp),
        (0x20, 4, 10, 0xcb)
    );
    assert!(apu.spc.z);
    assert!(!apu.rom_readable);
    assert_eq!(apu.dsp_adr, 0x11);
    assert_eq!(apu.in_ports, [0, 0, 0, 0, 0xaa, 0xbb]);
    assert_eq!(apu.out_ports, [1, 2, 3, 4]);
    assert_eq!(apu.timer[0].cycles, 15);
    assert_eq!(apu.timer[0].divider, 8);
    assert_eq!(apu.timer[0].counter, 3);
    assert_eq!(apu.timer[2].cycles, 15);
    assert_eq!(apu.dsp_regs[0x4c], 0x80);
    assert_eq!(apu.cpu_cycles_left, 0);
}

#[test]
fn dsp_write_records_register_value() {
    let mut apu = ApuState::new();
    apu.debug_dsp_write_trace = Some(Vec::new());
    apu.cpu_write(0xf2, 0x6c);
    apu.cpu_write(0xf3, 0x80);
    assert_eq!(apu.cpu_read(0xf3), 0x80);
    assert_eq!(apu.dsp_write_history, vec![(0x6c, 0x80)]);
    assert_eq!(apu.debug_dsp_write_trace, Some(vec![(0, 0x6c, 0x80)]));
}

#[test]
fn dsp_key_on_waits_for_internal_pipeline() {
    let mut dsp = DspState::default();
    let mut apu_ram = vec![0u8; 0x10000];
    apu_ram[0] = 0x34;
    apu_ram[1] = 0x12;
    dsp.reset_flag = false;
    dsp.channel[0].decode_offset = 0xabcd;

    dsp.write(DSP_KON, 1, &apu_ram);
    assert!(dsp.channel[0].key_on);
    for _ in 0..6 {
        dsp.cycle(&mut apu_ram);
        assert_eq!(dsp.channel[0].decode_offset, 0xabcd);
    }

    dsp.cycle(&mut apu_ram);
    assert!(!dsp.channel[0].key_on);
    assert_eq!(dsp.channel[0].decode_offset, 0x1234);
}

#[test]
fn dsp_c_saveload_layout_roundtrips_saved_fields() {
    let mut dsp = DspState::default();
    dsp.ram[0x4c] = 0x80;
    dsp.channel[3].pitch = 0x1234;
    dsp.channel[3].decode_buffer[18] = -1234;
    dsp.channel[3].volume_l = -17;
    dsp.dir_page = 0x3c00;
    dsp.master_volume_l = -64;
    dsp.noise_sample = -0x1234;
    dsp.echo_buffer_index = 0x4567;
    dsp.fir_values[7] = -8;
    dsp.fir_buffer_r[6] = -2222;
    dsp.sample_buffer[1067] = 12345;
    dsp.sample_offset = 321;

    let saved = dsp.save_c_saveload();
    assert_eq!(saved.len(), DSP_SAVELOAD_SIZE);
    assert_eq!(saved[0x4c], 0x80);
    assert_eq!(&saved[128 + 3 * 86..128 + 3 * 86 + 2], [0x34, 0x12]);
    assert_eq!(&saved[3020..3022], &321u16.to_le_bytes());

    let mut loaded = DspState::default();
    loaded.load_c_saveload(&saved).unwrap();
    assert_eq!(loaded.ram[0x4c], 0x80);
    assert_eq!(loaded.channel[3].pitch, 0x1234);
    assert_eq!(loaded.channel[3].decode_buffer[18], -1234);
    assert_eq!(loaded.channel[3].volume_l, -17);
    assert_eq!(loaded.dir_page, 0x3c00);
    assert_eq!(loaded.master_volume_l, -64);
    assert_eq!(loaded.noise_sample, -0x1234);
    assert_eq!(loaded.echo_buffer_index, 0x4567);
    assert_eq!(loaded.fir_values[7], -8);
    assert_eq!(loaded.fir_buffer_r[6], -2222);
    assert_eq!(loaded.sample_buffer[1067], 12345);
    assert_eq!(loaded.sample_offset, 321);
}

#[test]
fn dsp_pitch_modulation_wraps_negative_product_like_c() {
    let mut dsp = DspState::default();
    let mut ram = vec![0; 0x10000];
    dsp.channel[0].sample_out = -0x8000;
    dsp.channel[1].pitch = 0x1000;
    dsp.channel[1].pitch_modulation = true;

    dsp.cycle_channel(&mut ram, 1);

    assert_eq!(dsp.channel[1].pitch_counter, 0x3fff);
}

#[test]
fn snes_ports_cross_between_cpu_sides() {
    let mut apu = ApuState::new();
    apu.cpu_write(0xf4, 0x12);
    assert_eq!(apu.read_snes_port(0), 0x12);
    apu.write_snes_port(1, 0x34);
    assert_eq!(apu.cpu_read(0xf5), 0x34);
}
