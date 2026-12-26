use super::*;
use crate::test_util::decode_base64_bytes;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

const OPCODE_LEDGER_PATH: &str =
    "../../external/snes9x-libretro/fixtures/snes9x-spc700-op-step-ledger.jsonl";

fn read_unsigned_varint(bytes: &[u8], index: &mut usize) -> u64 {
    let mut value = 0u64;
    let mut shift = 0;
    loop {
        let byte = bytes[*index];
        *index += 1;
        value |= u64::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return value;
        }
        shift += 7;
        assert!(shift < 64);
    }
}

pub(crate) fn expand_ledger_sequence(sequence: &Value) -> Vec<Vec<i64>> {
    assert_eq!(
        sequence["encoding"],
        "columnar-signed-delta-zero-rle-varint-zstd-base64-v1"
    );
    let field_count = sequence["fields"].as_array().unwrap().len();
    let record_count = sequence["record_count"].as_u64().unwrap() as usize;
    let compressed = decode_base64_bytes(sequence["data_base64"].as_str().unwrap());
    let bytes = zstd::stream::decode_all(compressed.as_slice()).unwrap();
    let mut columns = Vec::with_capacity(field_count);
    let mut byte_index = 0;
    for _ in 0..field_count {
        let column_length = read_unsigned_varint(&bytes, &mut byte_index) as usize;
        let column_end = byte_index + column_length;
        let mut column = Vec::with_capacity(record_count);
        let mut previous = 0i64;
        while byte_index < column_end {
            let code = read_unsigned_varint(&bytes, &mut byte_index);
            if code == 0 {
                let run_length = read_unsigned_varint(&bytes, &mut byte_index) as usize;
                column.extend(std::iter::repeat_n(previous, run_length));
            } else {
                let zigzag = code - 1;
                let delta = ((zigzag >> 1) as i64) ^ -((zigzag & 1) as i64);
                previous += delta;
                column.push(previous);
            }
        }
        assert_eq!(byte_index, column_end);
        assert_eq!(column.len(), record_count);
        columns.push(column);
    }
    assert_eq!(byte_index, bytes.len());

    let mut expanded = Vec::with_capacity(record_count * field_count * 8);
    let rows = (0..record_count)
        .map(|row| {
            (0..field_count)
                .map(|field| {
                    let value = columns[field][row];
                    expanded.extend_from_slice(&value.to_le_bytes());
                    value
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let digest = format!("{:x}", Sha256::digest(expanded));
    assert_eq!(digest, sequence["expanded_sha256"].as_str().unwrap());
    rows
}

pub(crate) fn opcode_ledger() -> (Value, Value) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(OPCODE_LEDGER_PATH);
    let fixture =
        fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let mut records = fixture
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap());
    let provenance = records.next().unwrap();
    let ledger = records.next().unwrap();
    assert!(records.next().is_none());
    assert_eq!(
        provenance["schema"],
        "pinned-snes9x-spc700-op-step-ledger-v1"
    );
    assert_eq!(provenance["classifier"]["atomic_opcode_count"], 219);
    assert_eq!(provenance["classifier"]["split_opcode_count"], 37);
    assert_eq!(provenance["classifier"]["total_case_count"], 327);
    assert_eq!(provenance["classifier"]["total_stage_count"], 439);
    assert_eq!(ledger["cases"].as_array().unwrap().len(), 327);
    (provenance, ledger)
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum BusAccess {
    Read(u16),
    Write(u16, u8),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LedgerBusEvent {
    kind: i64,
    address: i64,
    value: i64,
    clocks: i64,
    clock_before: i64,
    clock_after: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct TestBus {
    memory: Vec<u8>,
    cycles: u32,
    accesses: Vec<BusAccess>,
    events: Vec<LedgerBusEvent>,
    read_overrides: Vec<(u16, u8)>,
}

impl Default for TestBus {
    fn default() -> Self {
        Self {
            memory: vec![0; 0x10000],
            cycles: 0,
            accesses: Vec::new(),
            events: Vec::new(),
            read_overrides: Vec::new(),
        }
    }
}

impl SmpBus for TestBus {
    fn cycles(&mut self, cycles: i32) {
        let before = self.cycles;
        self.cycles += cycles as u32;
        self.events.push(LedgerBusEvent {
            kind: 0,
            address: -1,
            value: -1,
            clocks: i64::from(cycles),
            clock_before: i64::from(before),
            clock_after: i64::from(self.cycles),
        });
    }

    fn read(&mut self, address: u16) -> u8 {
        self.accesses.push(BusAccess::Read(address));
        self.read_overrides
            .iter()
            .rev()
            .find_map(|&(override_address, value)| {
                (override_address == address).then_some(value)
            })
            .unwrap_or(self.memory[usize::from(address)])
    }

    fn write(&mut self, address: u16, value: u8) {
        self.accesses.push(BusAccess::Write(address, value));
        self.memory[usize::from(address)] = value;
    }

    fn read_cycle(&mut self, address: u16) -> u8 {
        self.read_kind_cycle(1, address)
    }

    fn write_cycle(&mut self, address: u16, value: u8) {
        self.write_kind_cycle(2, address, value);
    }

    fn read_stack_cycle(&mut self, address: u16) -> u8 {
        self.read_kind_cycle(3, address)
    }

    fn write_stack_cycle(&mut self, address: u16, value: u8) {
        self.write_kind_cycle(4, address, value);
    }
}

impl TestBus {
    fn read_kind_cycle(&mut self, kind: i64, address: u16) -> u8 {
        let before = self.cycles;
        self.cycles += 1;
        let value = self.read(address);
        self.events.push(LedgerBusEvent {
            kind,
            address: i64::from(address),
            value: i64::from(value),
            clocks: 1,
            clock_before: i64::from(before),
            clock_after: i64::from(self.cycles),
        });
        value
    }

    fn write_kind_cycle(&mut self, kind: i64, address: u16, value: u8) {
        let before = self.cycles;
        self.cycles += 1;
        self.write(address, value);
        self.events.push(LedgerBusEvent {
            kind,
            address: i64::from(address),
            value: i64::from(value),
            clocks: 1,
            clock_before: i64::from(before),
            clock_after: i64::from(self.cycles),
        });
    }
}

#[derive(Clone, Debug)]
struct StoreCase {
    opcode: u8,
    operands: &'static [u8],
    stage_cycles: &'static [u32],
    writes: &'static [(u16, u8)],
}

fn store_cases() -> Vec<StoreCase> {
    const DIRECT: &[u32] = &[2, 1, 1];
    const DIRECT_INDEXED: &[u32] = &[3, 1, 1];
    const ABSOLUTE: &[u32] = &[2, 1, 1, 1];
    const ABSOLUTE_INDEXED: &[u32] = &[4, 1, 1];
    vec![
        StoreCase {
            opcode: 0xc4,
            operands: &[0x30],
            stage_cycles: DIRECT,
            writes: &[(0x0030, 0xa1)],
        },
        StoreCase {
            opcode: 0xd8,
            operands: &[0x30],
            stage_cycles: DIRECT,
            writes: &[(0x0030, 0x02)],
        },
        StoreCase {
            opcode: 0xcb,
            operands: &[0x30],
            stage_cycles: DIRECT,
            writes: &[(0x0030, 0x03)],
        },
        StoreCase {
            opcode: 0xd4,
            operands: &[0x30],
            stage_cycles: DIRECT_INDEXED,
            writes: &[(0x0032, 0xa1)],
        },
        StoreCase {
            opcode: 0xd9,
            operands: &[0x30],
            stage_cycles: DIRECT_INDEXED,
            writes: &[(0x0033, 0x02)],
        },
        StoreCase {
            opcode: 0xdb,
            operands: &[0x30],
            stage_cycles: DIRECT_INDEXED,
            writes: &[(0x0032, 0x03)],
        },
        StoreCase {
            opcode: 0xc5,
            operands: &[0x34, 0x12],
            stage_cycles: ABSOLUTE,
            writes: &[(0x1234, 0xa1)],
        },
        StoreCase {
            opcode: 0xc9,
            operands: &[0x34, 0x12],
            stage_cycles: ABSOLUTE,
            writes: &[(0x1234, 0x02)],
        },
        StoreCase {
            opcode: 0xcc,
            operands: &[0x34, 0x12],
            stage_cycles: ABSOLUTE,
            writes: &[(0x1234, 0x03)],
        },
        StoreCase {
            opcode: 0xd5,
            operands: &[0x34, 0x12],
            stage_cycles: ABSOLUTE_INDEXED,
            writes: &[(0x1236, 0xa1)],
        },
        StoreCase {
            opcode: 0xd6,
            operands: &[0x34, 0x12],
            stage_cycles: ABSOLUTE_INDEXED,
            writes: &[(0x1237, 0xa1)],
        },
        StoreCase {
            opcode: 0xc6,
            operands: &[],
            stage_cycles: &[2, 1, 1],
            writes: &[(0x0002, 0xa1)],
        },
        StoreCase {
            opcode: 0xaf,
            operands: &[],
            stage_cycles: &[3, 1],
            writes: &[(0x0002, 0xa1)],
        },
        StoreCase {
            opcode: 0xc7,
            operands: &[0x30],
            stage_cycles: &[3, 1, 1, 1, 1],
            writes: &[(0x2000, 0xa1)],
        },
        StoreCase {
            opcode: 0xd7,
            operands: &[0x30],
            stage_cycles: &[2, 1, 2, 1, 1],
            writes: &[(0x1237, 0xa1)],
        },
        StoreCase {
            opcode: 0xda,
            operands: &[0x30],
            stage_cycles: &[2, 1, 1, 1],
            writes: &[(0x0030, 0xa1), (0x0031, 0x03)],
        },
        StoreCase {
            opcode: 0x8f,
            operands: &[0x5a, 0x30],
            stage_cycles: &[3, 1, 1],
            writes: &[(0x0030, 0x5a)],
        },
    ]
}

fn setup_case(case: &StoreCase) -> (TestBus, SmpState, SmpCoroutineState) {
    let mut bus = TestBus::default();
    let pc = 0x0200usize;
    bus.memory[pc] = case.opcode;
    bus.memory[pc + 1..pc + 1 + case.operands.len()].copy_from_slice(case.operands);
    bus.memory[0x0030] = 0x34;
    bus.memory[0x0031] = 0x12;
    bus.memory[0x0032] = 0x00;
    bus.memory[0x0033] = 0x20;
    let state = SmpState {
        pc: pc as u16,
        a: 0xa1,
        x: 0x02,
        y: 0x03,
        sp: 0xef,
        ..SmpState::default()
    };
    (bus, state, SmpCoroutineState::enabled())
}

const LEDGER_COVERED_SPLIT_OPCODES: [u8; 20] = [
    0x7e, 0xaa, 0xba, 0xbf, 0xca, 0xe4, 0xe5, 0xe6, 0xe7, 0xe9, 0xeb, 0xec, 0xf4, 0xf5, 0xf6,
    0xf7, 0xf8, 0xf9, 0xfa, 0xfb,
];

fn setup_ledger_split_case(
    case: &Value,
    bus_rows: &[Vec<i64>],
) -> (TestBus, Vec<u8>, SmpState, SmpCoroutineState) {
    let case_id = case["id"].as_i64().unwrap();
    let seed = case["seed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_i64().unwrap())
        .collect::<Vec<_>>();
    let mut bus = TestBus::default();
    for (address, value) in bus.memory.iter_mut().enumerate() {
        *value =
            ((address * 37 + (address >> 8) * 13 + case_id as usize * 17 + 0x5a) & 0xff) as u8;
    }
    for override_ in case["ram_overrides"].as_array().unwrap() {
        let override_ = override_.as_array().unwrap();
        bus.memory[override_[0].as_u64().unwrap() as usize] =
            override_[1].as_u64().unwrap() as u8;
    }
    if seed[6] != 0 {
        for row in bus_rows
            .iter()
            .filter(|row| row[0] == case_id && row[2] == 1 && row[3] >= 0xffc0)
        {
            let entry = (row[3] as u16, row[4] as u8);
            if !bus.read_overrides.contains(&entry) {
                bus.read_overrides.push(entry);
            }
        }
    }
    let initial_ram = bus.memory.clone();
    let state = SmpState {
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
    };
    let coroutine = SmpCoroutineState {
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
    (bus, initial_ram, state, coroutine)
}

#[test]
fn canonical_snes9x_ledger_uses_persistent_atomic_scratch_owner() {
    let (provenance, ledger) = opcode_ledger();
    let state_rows = expand_ledger_sequence(&ledger["state_sequence"]);
    let dsp_rows = expand_ledger_sequence(&ledger["dsp_state_sequence"]);
    let bus_rows = expand_ledger_sequence(&ledger["bus_event_sequence"]);
    let ram_diff_rows = expand_ledger_sequence(&ledger["ram_diff_sequence"]);
    let dsp_diff_rows = expand_ledger_sequence(&ledger["dsp_diff_sequence"]);
    assert_eq!(state_rows.len(), 439);
    assert_eq!(dsp_rows.len(), 439 * 128);
    assert_eq!(
        provenance["classifier"]["split_opcodes_and_stages"]
            .as_array()
            .unwrap()
            .len(),
        37
    );
    assert!(!bus_rows.is_empty());
    assert!(!ram_diff_rows.is_empty());
    assert!(!dsp_diff_rows.is_empty());

    let cases = ledger["cases"].as_array().unwrap();
    let mut state_index = 0;
    for case in cases {
        let case_id = case["id"].as_i64().unwrap();
        let opcode = case["opcode"].as_u64().unwrap() as u8;
        let expected_stages = case["expected_stages"].as_u64().unwrap() as usize;
        assert_eq!(
            matches!(Smp::snes9x_opcode_plan(opcode), Snes9xOpcodePlan::Split(_)),
            expected_stages > 1,
            "fixture and production classifier disagree for ${opcode:02x}"
        );
        for stage in 0..expected_stages {
            let row = &state_rows[state_index];
            assert_eq!(row[0], case_id);
            assert_eq!(row[1], stage as i64);
            state_index += 1;
        }
    }
    assert_eq!(state_index, state_rows.len());

    // Canonical atomic TCALL 0 ($01) is the first ledger case whose
    // source-visible scratch changes. The instruction itself is already
    // implemented, but Rust's atomic engine keeps addressing temporaries
    // in local variables and therefore cannot publish the pinned
    // `rd/wr/dp/sp/ya/bit` continuation state.
    let case = &cases[1];
    assert_eq!(case["opcode"], 0x01);
    assert_eq!(case["expected_stages"], 1);
    let expected = state_rows
        .iter()
        .find(|row| row[0] == 1 && row[1] == 0)
        .unwrap();
    let seed = case["seed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_i64().unwrap())
        .collect::<Vec<_>>();
    let mut bus = TestBus::default();
    for (address, value) in bus.memory.iter_mut().enumerate() {
        *value = ((address * 37 + (address >> 8) * 13 + 17 + 0x5a) & 0xff) as u8;
    }
    for override_ in case["ram_overrides"].as_array().unwrap() {
        let override_ = override_.as_array().unwrap();
        bus.memory[override_[0].as_u64().unwrap() as usize] =
            override_[1].as_u64().unwrap() as u8;
    }
    let mut coroutine = SmpCoroutineState {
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
    let mut smp = Smp::new(
        &mut bus,
        SmpState {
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
        },
    );
    assert_eq!(
        smp.run_resumable_micro_step(&mut coroutine).unwrap(),
        SmpMicroStepResult::InstructionComplete { opcode: 0x01 }
    );
    assert_eq!(smp.cycle_count, expected[17] as i32);
    let actual_state = smp.state();
    assert_eq!(actual_state.pc, expected[3] as u16);
    assert_eq!(actual_state.sp, expected[7] as u8);

    let expected_scratch = (
        expected[11] as u16,
        expected[12] as u16,
        expected[13] as u16,
        expected[14] as u16,
        expected[15] as u16,
        expected[16] as u16,
    );
    assert_eq!(
        (
            coroutine.rd,
            coroutine.wr,
            coroutine.dp,
            coroutine.sp,
            coroutine.ya,
            coroutine.bit,
        ),
        expected_scratch,
        "generic atomic fallback cannot be enabled until the atomic core publishes source scratch"
    );
}

#[test]
fn canonical_snes9x_atomic_opcode_ledger_matches_exactly() {
    let (_, ledger) = opcode_ledger();
    let state_rows = expand_ledger_sequence(&ledger["state_sequence"]);
    let bus_rows = expand_ledger_sequence(&ledger["bus_event_sequence"]);
    let ram_diff_rows = expand_ledger_sequence(&ledger["ram_diff_sequence"]);
    let cases = ledger["cases"].as_array().unwrap();
    let mut state_index = 0;

    for case in cases.iter().take(292) {
        let case_id = case["id"].as_i64().unwrap();
        let opcode = case["opcode"].as_u64().unwrap() as u8;
        let expected_stages = case["expected_stages"].as_u64().unwrap() as usize;
        let expected = &state_rows[state_index];
        state_index += expected_stages;
        if !matches!(Smp::snes9x_opcode_plan(opcode), Snes9xOpcodePlan::Atomic) {
            continue;
        }

        let seed = case["seed"]
            .as_array()
            .unwrap()
            .iter()
            .map(|value| value.as_i64().unwrap())
            .collect::<Vec<_>>();
        let mut bus = TestBus::default();
        for (address, value) in bus.memory.iter_mut().enumerate() {
            *value = ((address * 37 + (address >> 8) * 13 + case_id as usize * 17 + 0x5a)
                & 0xff) as u8;
        }
        for override_ in case["ram_overrides"].as_array().unwrap() {
            let override_ = override_.as_array().unwrap();
            bus.memory[override_[0].as_u64().unwrap() as usize] =
                override_[1].as_u64().unwrap() as u8;
        }
        let initial_ram = bus.memory.clone();
        let mut coroutine = SmpCoroutineState {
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
        let (actual_state, actual_psw, actual_cycles, result) = {
            let mut smp = Smp::new(
                &mut bus,
                SmpState {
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
                },
            );
            let result = smp.run_resumable_micro_step(&mut coroutine).unwrap();
            (smp.state(), smp.get_psw(), smp.cycle_count, result)
        };
        assert_eq!(
            result,
            SmpMicroStepResult::InstructionComplete { opcode },
            "case {case_id} ${opcode:02x}"
        );
        assert_eq!(
            [
                i64::from(actual_state.pc),
                i64::from(actual_state.a),
                i64::from(actual_state.x),
                i64::from(actual_state.y),
                i64::from(actual_state.sp),
                i64::from(actual_psw),
                i64::from(opcode),
                0,
                i64::from(coroutine.rd),
                i64::from(coroutine.wr),
                i64::from(coroutine.dp),
                i64::from(coroutine.sp),
                i64::from(coroutine.ya),
                i64::from(coroutine.bit),
                i64::from(actual_cycles),
            ],
            expected[3..18],
            "state mismatch in case {case_id} ${opcode:02x} {}",
            case["variant"].as_str().unwrap()
        );

        let expected_bus = bus_rows
            .iter()
            .filter(|row| row[0] == case_id && row[1] == 0)
            .map(|row| row[2..8].to_vec())
            .collect::<Vec<_>>();
        let actual_bus = bus
            .events
            .iter()
            .map(|event| {
                vec![
                    event.kind,
                    event.address,
                    event.value,
                    event.clocks,
                    event.clock_before,
                    event.clock_after,
                ]
            })
            .collect::<Vec<_>>();
        assert_eq!(
            actual_bus, expected_bus,
            "bus mismatch in case {case_id} ${opcode:02x}"
        );

        let expected_ram = ram_diff_rows
            .iter()
            .filter(|row| row[0] == case_id && row[1] == 0)
            .map(|row| (row[2] as usize, row[3] as u8))
            .collect::<Vec<_>>();
        let actual_ram = bus
            .memory
            .iter()
            .zip(&initial_ram)
            .enumerate()
            .filter_map(|(address, (&actual, &before))| {
                (actual != before).then_some((address, actual))
            })
            .collect::<Vec<_>>();
        assert_eq!(
            actual_ram, expected_ram,
            "RAM mismatch in case {case_id} ${opcode:02x}"
        );
    }
}

#[test]
fn ledger_covered_split_plans_match_every_controlled_ledger_stage() {
    let (_, ledger) = opcode_ledger();
    let state_rows = expand_ledger_sequence(&ledger["state_sequence"]);
    let bus_rows = expand_ledger_sequence(&ledger["bus_event_sequence"]);
    let ram_diff_rows = expand_ledger_sequence(&ledger["ram_diff_sequence"]);
    let cases = ledger["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|case| {
            LEDGER_COVERED_SPLIT_OPCODES.contains(&(case["opcode"].as_u64().unwrap() as u8))
        })
        .collect::<Vec<_>>();
    assert_eq!(
        cases.len(),
        22,
        "canonical cases plus carry and IPL variants"
    );

    for case in cases {
        let case_id = case["id"].as_i64().unwrap();
        let opcode = case["opcode"].as_u64().unwrap() as u8;
        let expected_stages = case["expected_stages"].as_u64().unwrap() as usize;
        let (mut bus, initial_ram, mut state, mut coroutine) =
            setup_ledger_split_case(case, &bus_rows);

        for stage in 0..expected_stages {
            let event_start = bus.events.len();
            let (result, _) = step(&mut bus, &mut state, &mut coroutine);
            let expected_result = if stage + 1 == expected_stages {
                SmpMicroStepResult::InstructionComplete { opcode }
            } else {
                SmpMicroStepResult::InProgress {
                    opcode,
                    opcode_cycle: (stage + 1) as u8,
                }
            };
            assert_eq!(
                result, expected_result,
                "case {case_id} ${opcode:02x} stage {stage} result"
            );

            let expected = state_rows
                .iter()
                .find(|row| row[0] == case_id && row[1] == stage as i64)
                .unwrap();
            let actual_psw = {
                let smp = Smp::new(&mut bus, state);
                smp.get_psw()
            };
            assert_eq!(
                [
                    i64::from(state.pc),
                    i64::from(state.a),
                    i64::from(state.x),
                    i64::from(state.y),
                    i64::from(state.sp),
                    i64::from(actual_psw),
                    i64::from(opcode),
                    i64::from(coroutine.opcode_cycle),
                    i64::from(coroutine.rd),
                    i64::from(coroutine.wr),
                    i64::from(coroutine.dp),
                    i64::from(coroutine.sp),
                    i64::from(coroutine.ya),
                    i64::from(coroutine.bit),
                    i64::from(bus.cycles),
                ],
                expected[3..18],
                "case {case_id} ${opcode:02x} stage {stage} state/scratch"
            );

            let expected_bus = bus_rows
                .iter()
                .filter(|row| row[0] == case_id && row[1] == stage as i64)
                .map(|row| row[2..8].to_vec())
                .collect::<Vec<_>>();
            let actual_bus = bus.events[event_start..]
                .iter()
                .map(|event| {
                    vec![
                        event.kind,
                        event.address,
                        event.value,
                        event.clocks,
                        event.clock_before,
                        event.clock_after,
                    ]
                })
                .collect::<Vec<_>>();
            assert_eq!(
                actual_bus, expected_bus,
                "case {case_id} ${opcode:02x} stage {stage} bus order"
            );

            let expected_ram = ram_diff_rows
                .iter()
                .filter(|row| row[0] == case_id && row[1] == stage as i64)
                .map(|row| (row[2] as usize, row[3] as u8))
                .collect::<Vec<_>>();
            let actual_ram = bus
                .memory
                .iter()
                .zip(&initial_ram)
                .enumerate()
                .filter_map(|(address, (&actual, &before))| {
                    (actual != before).then_some((address, actual))
                })
                .collect::<Vec<_>>();
            assert_eq!(
                actual_ram, expected_ram,
                "case {case_id} ${opcode:02x} stage {stage} RAM"
            );
        }
        assert!(coroutine.is_idle(), "case {case_id} ${opcode:02x}");
    }
}

#[test]
fn every_ledger_covered_split_continuation_round_trips_without_replay() {
    let (_, ledger) = opcode_ledger();
    let bus_rows = expand_ledger_sequence(&ledger["bus_event_sequence"]);
    let cases = ledger["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|case| {
            LEDGER_COVERED_SPLIT_OPCODES.contains(&(case["opcode"].as_u64().unwrap() as u8))
        })
        .collect::<Vec<_>>();

    for case in cases {
        let case_id = case["id"].as_i64().unwrap();
        let opcode = case["opcode"].as_u64().unwrap() as u8;
        let expected_stages = case["expected_stages"].as_u64().unwrap() as usize;
        let (mut expected_bus, _, mut expected_state, mut expected_coroutine) =
            setup_ledger_split_case(case, &bus_rows);
        run_to_completion(
            &mut expected_bus,
            &mut expected_state,
            &mut expected_coroutine,
        );

        for steps_before_checkpoint in 1..expected_stages {
            let (mut bus, _, mut state, mut coroutine) =
                setup_ledger_split_case(case, &bus_rows);
            for _ in 0..steps_before_checkpoint {
                assert!(matches!(
                    step(&mut bus, &mut state, &mut coroutine).0,
                    SmpMicroStepResult::InProgress { .. }
                ));
            }
            let prefix_events = bus.events.clone();
            let checkpoint: Snes9xSmpCoroutineCheckpoint = serde_json::from_slice(
                &serde_json::to_vec(&coroutine.checkpoint().unwrap()).unwrap(),
            )
            .unwrap();
            let mut restored = SmpCoroutineState::restore(checkpoint).unwrap();
            run_to_completion(&mut bus, &mut state, &mut restored);

            assert_eq!(
                &bus.events[..prefix_events.len()],
                prefix_events,
                "case {case_id} ${opcode:02x} replayed prefix after stage {steps_before_checkpoint}"
            );
            assert_eq!(
                bus, expected_bus,
                "case {case_id} ${opcode:02x} bus after stage {steps_before_checkpoint}"
            );
            assert_eq!(
                state, expected_state,
                "case {case_id} ${opcode:02x} state after stage {steps_before_checkpoint}"
            );
            assert_eq!(
                restored, expected_coroutine,
                "case {case_id} ${opcode:02x} continuation after stage {steps_before_checkpoint}"
            );
        }
    }
}

#[test]
fn split_completion_checkpoint_retains_scratch_for_the_next_opcode() {
    let (_, ledger) = opcode_ledger();
    let bus_rows = expand_ledger_sequence(&ledger["bus_event_sequence"]);
    let case = ledger["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["id"] == 170)
        .unwrap();
    assert_eq!(case["opcode"], 0xaa);
    let (mut bus, _, mut state, mut coroutine) = setup_ledger_split_case(case, &bus_rows);
    run_to_completion(&mut bus, &mut state, &mut coroutine);
    assert!(coroutine.is_idle());
    assert_eq!(
        (
            coroutine.rd,
            coroutine.wr,
            coroutine.dp,
            coroutine.sp,
            coroutine.ya,
            coroutine.bit,
        ),
        (0x0042, 0xa202, 0xa303, 0x0340, 0xa505, 0)
    );

    let checkpoint: Snes9xSmpCoroutineCheckpoint =
        serde_json::from_slice(&serde_json::to_vec(&coroutine.checkpoint().unwrap()).unwrap())
            .unwrap();
    let mut restored = SmpCoroutineState::restore(checkpoint).unwrap();
    let retained_scratch = (
        restored.rd,
        restored.wr,
        restored.dp,
        restored.sp,
        restored.ya,
        restored.bit,
    );
    bus.memory[usize::from(state.pc)] = 0xe6;
    let event_count = bus.events.len();
    assert_eq!(
        step(&mut bus, &mut state, &mut restored).0,
        SmpMicroStepResult::InProgress {
            opcode: 0xe6,
            opcode_cycle: 1,
        }
    );
    assert_eq!(bus.events.len(), event_count + 2, "fetch and source op_io");
    assert_eq!(
        (
            restored.rd,
            restored.wr,
            restored.dp,
            restored.sp,
            restored.ya,
            restored.bit,
        ),
        retained_scratch,
        "the next source pseudo-case does not replay or clear prior scratch"
    );
    assert_eq!(
        step(&mut bus, &mut state, &mut restored).0,
        SmpMicroStepResult::InstructionComplete { opcode: 0xe6 }
    );
    assert!(restored.is_idle());
    assert_eq!(
        (
            restored.rd,
            restored.wr,
            restored.dp,
            restored.sp,
            restored.ya,
            restored.bit,
        ),
        retained_scratch
    );
}

fn step(
    bus: &mut TestBus,
    state: &mut SmpState,
    coroutine: &mut SmpCoroutineState,
) -> (SmpMicroStepResult, u32) {
    let before = bus.cycles;
    let (next_state, result) = {
        let mut smp = Smp::new(bus, *state);
        let result = smp.run_resumable_micro_step(coroutine).unwrap();
        (smp.state(), result)
    };
    *state = next_state;
    (result, bus.cycles - before)
}

fn run_to_completion(
    bus: &mut TestBus,
    state: &mut SmpState,
    coroutine: &mut SmpCoroutineState,
) {
    for _ in 0..8 {
        if matches!(
            step(bus, state, coroutine).0,
            SmpMicroStepResult::InstructionComplete { .. }
        ) {
            return;
        }
    }
    panic!("store plan did not complete");
}

#[test]
fn snes9x_classifier_has_exact_source_split_set_and_store_descriptions() {
    let (provenance, _) = opcode_ledger();
    let expected_split = [
        0x7e, 0x8f, 0xaa, 0xaf, 0xba, 0xbf, 0xc4, 0xc5, 0xc6, 0xc7, 0xc9, 0xca, 0xcb, 0xcc,
        0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xdb, 0xe4, 0xe5, 0xe6, 0xe7, 0xe9, 0xeb,
        0xec, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9, 0xfa, 0xfb,
    ];
    let mut expected_stores = store_cases()
        .into_iter()
        .map(|case| case.opcode)
        .collect::<Vec<_>>();
    expected_stores.sort_unstable();
    let actual_split = (0u8..=u8::MAX)
        .filter(|opcode| matches!(Smp::snes9x_opcode_plan(*opcode), Snes9xOpcodePlan::Split(_)))
        .collect::<Vec<_>>();
    let actual_stores = (0u8..=u8::MAX)
        .filter(|opcode| {
            matches!(
                Smp::snes9x_opcode_plan(*opcode),
                Snes9xOpcodePlan::Split(Snes9xSplitPlan::Store(_))
            )
        })
        .collect::<Vec<_>>();

    assert_eq!(actual_split, expected_split);
    assert_eq!(actual_stores, expected_stores);
    let source_stage_counts = provenance["classifier"]["split_opcodes_and_stages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| {
            let entry = entry.as_array().unwrap();
            (
                entry[0].as_u64().unwrap() as u8,
                entry[1].as_u64().unwrap() as u8,
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        actual_split
            .iter()
            .map(|&opcode| (opcode, Smp::snes9x_split_stage_count(opcode).unwrap()))
            .collect::<Vec<_>>(),
        source_stage_counts
    );
}

#[test]
fn malformed_coroutine_checkpoints_are_rejected_before_restore() {
    let idle = SmpCoroutineState::enabled().checkpoint().unwrap();
    assert_eq!(
        SmpCoroutineState::restore(idle).unwrap(),
        SmpCoroutineState::enabled()
    );

    let mut idle_cycle_255 = idle;
    idle_cycle_255.opcode_cycle = u8::MAX;
    assert_eq!(
        SmpCoroutineState::restore(idle_cycle_255).unwrap_err(),
        Snes9xSmpCoroutineCheckpointError::IdleOpcodeCycle {
            opcode_cycle: u8::MAX
        }
    );

    let mut atomic = idle;
    atomic.opcode = Some(0xe8);
    atomic.opcode_cycle = 1;
    assert_eq!(
        SmpCoroutineState::restore(atomic).unwrap_err(),
        Snes9xSmpCoroutineCheckpointError::UnsupportedOpcode { opcode: 0xe8 }
    );

    let mut first_case_not_completed = idle;
    first_case_not_completed.opcode = Some(0x8f);
    assert_eq!(
        SmpCoroutineState::restore(first_case_not_completed).unwrap_err(),
        Snes9xSmpCoroutineCheckpointError::InvalidOpcodeCycle {
            opcode: 0x8f,
            opcode_cycle: 0,
            stage_count: 3,
        }
    );

    let mut terminal = first_case_not_completed;
    terminal.opcode_cycle = 3;
    assert_eq!(
        SmpCoroutineState::restore(terminal).unwrap_err(),
        Snes9xSmpCoroutineCheckpointError::InvalidOpcodeCycle {
            opcode: 0x8f,
            opcode_cycle: 3,
            stage_count: 3,
        }
    );

    terminal.opcode_cycle = u8::MAX;
    assert_eq!(
        SmpCoroutineState::restore(terminal).unwrap_err(),
        Snes9xSmpCoroutineCheckpointError::InvalidOpcodeCycle {
            opcode: 0x8f,
            opcode_cycle: u8::MAX,
            stage_count: 3,
        }
    );

    for opcode_cycle in [1, 2] {
        let mut valid = first_case_not_completed;
        valid.opcode_cycle = opcode_cycle;
        assert_eq!(
            SmpCoroutineState::restore(valid).unwrap().opcode_cycle,
            opcode_cycle
        );
    }
}

#[test]
fn every_store_plan_preserves_source_op_step_stage_shapes() {
    for case in store_cases() {
        let (mut bus, mut state, mut coroutine) = setup_case(&case);
        let mut observed_cycles = Vec::new();
        for stage in 0..case.stage_cycles.len() {
            let (result, cycles) = step(&mut bus, &mut state, &mut coroutine);
            observed_cycles.push(cycles);
            if stage + 1 == case.stage_cycles.len() {
                assert_eq!(
                    result,
                    SmpMicroStepResult::InstructionComplete {
                        opcode: case.opcode
                    },
                    "${:02x} final stage",
                    case.opcode
                );
            } else {
                assert_eq!(
                    result,
                    SmpMicroStepResult::InProgress {
                        opcode: case.opcode,
                        opcode_cycle: (stage + 1) as u8,
                    },
                    "${:02x} stage {stage}",
                    case.opcode
                );
            }
        }

        assert_eq!(observed_cycles, case.stage_cycles, "${:02x}", case.opcode);
        let writes = bus
            .accesses
            .iter()
            .filter_map(|access| match access {
                BusAccess::Write(address, value) => Some((*address, *value)),
                BusAccess::Read(_) => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(writes, case.writes, "${:02x}", case.opcode);
        assert_eq!(
            state.pc,
            0x0201 + case.operands.len() as u16,
            "${:02x}",
            case.opcode
        );
        assert_eq!(
            state.x,
            if case.opcode == 0xaf { 0x03 } else { 0x02 },
            "${:02x}",
            case.opcode
        );
        assert!(coroutine.is_idle(), "${:02x}", case.opcode);
    }
}

#[test]
fn every_store_continuation_stage_round_trips_and_resumes_once() {
    for case in store_cases() {
        let (mut expected_bus, mut expected_state, mut expected_coroutine) = setup_case(&case);
        run_to_completion(
            &mut expected_bus,
            &mut expected_state,
            &mut expected_coroutine,
        );

        for steps_before_checkpoint in 1..case.stage_cycles.len() {
            let (mut bus, mut state, mut coroutine) = setup_case(&case);
            for _ in 0..steps_before_checkpoint {
                assert!(matches!(
                    step(&mut bus, &mut state, &mut coroutine).0,
                    SmpMicroStepResult::InProgress { .. }
                ));
            }

            let checkpoint = coroutine.checkpoint().unwrap();
            let checkpoint: Snes9xSmpCoroutineCheckpoint =
                serde_json::from_slice(&serde_json::to_vec(&checkpoint).unwrap()).unwrap();
            let mut restored = SmpCoroutineState::restore(checkpoint).unwrap();
            run_to_completion(&mut bus, &mut state, &mut restored);

            assert_eq!(
                bus, expected_bus,
                "${:02x} after stage {steps_before_checkpoint}",
                case.opcode
            );
            assert_eq!(
                state, expected_state,
                "${:02x} after stage {steps_before_checkpoint}",
                case.opcode
            );
            assert_eq!(
                restored, expected_coroutine,
                "${:02x} after stage {steps_before_checkpoint}",
                case.opcode
            );
        }
    }
}
