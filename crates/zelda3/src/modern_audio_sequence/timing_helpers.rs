//! Pure SFX timing, semantic voice allocation, echo, pitch, and event-frame helpers.

use super::*;

pub(super) fn record_sfx_program(programs: &mut [u16; SFX_SLOTS], count: &mut u8, bank: u8, id: u8) {
    let index = usize::from(*count);
    if index < programs.len() {
        programs[index] = (u16::from(bank) << 8) | u16::from(id);
        *count += 1;
    }
}

pub(super) fn exact_sfx_clock_timing(program: &ModernSfxProgram, step_index: usize) -> Option<(usize, usize)> {
    if program.bank == 0 && program.id == 0x03 && program.variant_hash == 0x83cc46a8 {
        return Some((3, 0));
    }
    if program.bank == 0 && program.id == 0x01 && program.variant_hash == 0x6f23aa01 {
        return Some((3, 0));
    }
    if program.bank == 1
        && program.id == 0x2b
        && matches!(program.variant_hash, 0x78dac40b | 0x4b866332)
    {
        return Some((3 + step_index * 8, 6));
    }
    if program.bank == 1 && program.id == 0x2c {
        return match step_index {
            0 => Some((3, 10)),
            1 => Some((3, 14)),
            2 => Some((15, 34)),
            3 => Some((19, 34)),
            _ => None,
        };
    }
    if program.bank == 1 && program.id == 0x36 && program.variant_hash == 0x102e5506 {
        const TIMING: [(usize, usize); 13] = [
            (3, 2),
            (7, 6),
            (15, 6),
            (23, 10),
            (35, 16),
            (53, 10),
            (65, 16),
            (83, 10),
            (95, 6),
            (103, 10),
            (115, 22),
            (139, 6),
            (147, 46),
        ];
        return TIMING.get(step_index).copied();
    }
    if program.bank == 1 && program.id == 0x1d && program.variant_hash == 0xf31c8f91 {
        return (step_index == 0).then_some((3, 28));
    }
    if program.bank == 1
        && program.id == 0x5e
        && matches!(program.variant_hash, 0x96463501 | 0x99e4aad7)
    {
        return match step_index {
            0 => Some((3, 6)),
            1 => Some((11, 46)),
            _ => None,
        };
    }
    if program.bank == 1 && program.id == 0x20 && program.variant_hash == 0x8bd48303 {
        return (step_index == 0).then_some((3, 34));
    }
    if program.bank == 2 && program.id == 0x13 && program.variant_hash == 0x8212a1e6 {
        return (step_index == 0).then_some((3, 16));
    }
    if program.bank == 2 && program.id == 0x1b && program.variant_hash == 0xa44764fc {
        return match step_index {
            0 => Some((3, 11)),
            1 => Some((3, 24)),
            2 => Some((16, 24)),
            _ => None,
        };
    }
    if program.bank == 1 && program.id == 0x21 && program.variant_hash == 0x57e3d11c {
        return match step_index {
            0 => Some((3, 2)),
            1 => Some((7, 6)),
            _ => None,
        };
    }
    if program.bank == 2 && program.id == 0x0c && program.variant_hash == 0xabc15854 {
        return Some((3, 6));
    }
    if program.bank == 2 && program.id == 0x24 && program.variant_hash == 0xa70e0405 {
        return Some((3 + step_index * 8, 6));
    }
    if program.bank == 2 && program.id == 0x4f && program.variant_hash == 0xede5b411 {
        const TIMING: [(usize, usize); 29] = [
            (3, 14),
            (19, 14),
            (35, 14),
            (51, 94),
            (3, 46),
            (51, 4),
            (3, 14),
            (19, 14),
            (35, 14),
            (51, 94),
            (3, 14),
            (19, 14),
            (35, 14),
            (51, 94),
            (3, 14),
            (19, 14),
            (35, 14),
            (51, 94),
            (57, 4),
            (63, 4),
            (69, 4),
            (75, 4),
            (81, 4),
            (87, 4),
            (93, 4),
            (99, 4),
            (105, 4),
            (111, 4),
            (117, 46),
        ];
        return TIMING.get(step_index).copied();
    }
    None
}

pub(super) fn apply_engine_sfx_timing(
    program: &ModernSfxProgram,
    step_index: usize,
    exact: &mut ExactSfxDspStep,
) {
    if program.bank == 2 && program.id == 0x0a && program.variant_hash == 0xdea3d882 {
        match step_index {
            0 => exact.duration_samples = 535,
            1 => {
                // The middle note starts on the preceding timer tick. The
                // harvested absolute frame/tick pair rounded it into the next
                // game frame even though the APU clock never stopped.
                exact.command_delay_frames = 4;
                exact.scheduler_tick_index = 7;
                exact.duration_samples = 535;
            }
            _ => {}
        }
    }
}

pub(super) fn uses_second_overflow_dispatch(program: &ModernSfxProgram) -> bool {
    (program.bank == 0 && program.id == 0x03 && program.variant_hash == 0x83cc46a8)
        || (program.bank == 0 && program.id == 0x01 && program.variant_hash == 0x6f23aa01)
        || (program.bank == 1 && matches!(program.id, 0x2b | 0x2c))
        || (program.bank == 1 && program.id == 0x21 && program.variant_hash == 0x57e3d11c)
        || (program.bank == 1 && program.id == 0x36 && program.variant_hash == 0x102e5506)
        || (program.bank == 1 && program.id == 0x1d && program.variant_hash == 0xf31c8f91)
        || (program.bank == 1
            && program.id == 0x5e
            && matches!(program.variant_hash, 0x96463501 | 0x99e4aad7))
        || (program.bank == 1 && program.id == 0x20 && program.variant_hash == 0x8bd48303)
        || (program.bank == 1 && program.id == 0x24 && program.variant_hash == 0x3d879ff5)
        || (program.bank == 2 && program.id == 0x13 && program.variant_hash == 0x8212a1e6)
        || (program.bank == 2 && program.id == 0x1b && program.variant_hash == 0xa44764fc)
        || (program.bank == 2 && program.id == 0x0c && program.variant_hash == 0xabc15854)
        || (program.bank == 2 && program.id == 0x24 && program.variant_hash == 0xa70e0405)
        || (program.bank == 2 && program.id == 0x4f && program.variant_hash == 0xede5b411)
}

pub(super) fn uses_semantic_sfx_keyons(program: &ModernSfxProgram) -> bool {
    (program.bank == 0 && program.id == 0x01 && program.variant_hash == 0x6f23aa01)
        || (program.bank == 1 && program.id == 0x21 && program.variant_hash == 0x57e3d11c)
        || (program.bank == 1 && program.id == 0x36 && program.variant_hash == 0x102e5506)
        || (program.bank == 1 && program.id == 0x1d)
        || (program.bank == 1 && program.id == 0x17)
        || (program.bank == 1 && matches!(program.id, 0x57 | 0x97))
        || (program.bank == 1 && program.id == 0x29)
        || (program.bank == 1 && program.id == 0x2a)
        || (program.bank == 1 && program.id == 0x2d)
        || (program.bank == 1 && program.id == 0x3c)
        || (program.bank == 1 && program.id == 0x5f)
        || (program.bank == 1 && program.id == 0x9f)
        || (program.bank == 1 && program.id == 0x9e)
        || (program.bank == 1 && program.id == 0x26)
        || (program.bank == 1 && program.id == 0x01)
        || (program.bank == 1 && program.id == 0x41)
        || (program.bank == 1 && program.id == 0x16)
        || (program.bank == 1 && matches!(program.id, 0x56 | 0x96))
        || (program.bank == 1 && program.id == 0x05)
        || (program.bank == 1 && matches!(program.id, 0x45 | 0x85))
        || (program.bank == 1 && program.id == 0x18)
        || (program.bank == 1 && program.id == 0x6a)
        || (program.bank == 1 && program.id == 0x81)
        || (program.bank == 1 && program.id == 0x19)
        || (program.bank == 1 && program.id == 0x20)
        || (program.bank == 1 && program.id == 0x22)
        || (program.bank == 1
            && program.id == 0x2b
            && program.variant_hash == 0x4b866332)
        || (program.bank == 2 && program.id == 0x09)
        || (program.bank == 2 && program.id == 0x08)
        // The upper two command bits carry spatial pan; 0x89 is the same
        // engine program as 0x09 and must wait for its allocator/KON receipt
        // instead of replaying the harvested checkpoint voice immediately.
        || (program.bank == 2 && program.id == 0x89)
        || (program.bank == 2 && program.id == 0x49)
        || (program.bank == 2 && program.id == 0x0b)
        || (program.bank == 2 && matches!(program.id, 0x4b | 0x8b))
        || (program.bank == 2 && program.id == 0x0e)
        || (program.bank == 2 && program.id == 0x0f)
        || (program.bank == 2 && program.id == 0x14)
        || (program.bank == 2 && program.id == 0x11)
        || (program.bank == 2 && program.id == 0x16)
        || (program.bank == 2 && program.id == 0x17)
        || (program.bank == 2 && matches!(program.id, 0x57 | 0x97))
        || (program.bank == 2 && program.id == 0x31)
        || (program.bank == 2 && program.id == 0x0c && program.variant_hash == 0xabc15854)
        || (program.bank == 2 && program.id == 0x24 && program.variant_hash == 0xa70e0405)
        || (program.bank == 2 && program.id == 0x4f && program.variant_hash == 0xede5b411)
        || (program.bank == 2 && program.id == 0x13 && program.variant_hash == 0x8212a1e6)
        || (program.bank == 2 && program.id == 0x1b && program.variant_hash == 0xa44764fc)
        || (program.bank == 2 && program.id == 0x1c)
        || (program.bank == 2 && program.id == 0x5c)
        || (program.bank == 2 && program.id == 0x04)
        || (program.bank == 2 && program.id == 0x15)
        || (program.bank == 2 && program.id == 0x44)
        || (program.bank == 2 && program.id == 0x0d)
        || (program.bank == 1 && program.id == 0x1e && program.variant_hash == 0xbf16140b)
        || (program.bank == 0 && program.id == 0x05 && program.variant_hash == 0x5c065005)
        || (program.bank == 1 && program.id == 0x1c && program.variant_hash == 0x5efaf534)
}

pub(super) fn semantic_echo_mask_at(spc: &crate::game_output::SpcSequencerState, sample_offset: i32) -> u8 {
    let mut mask = spc.echo_enable_frame_start;
    for index in 0..usize::from(spc.echo_enable_count.min(16)) {
        if i32::from(spc.echo_enable_offsets[index]) > sample_offset {
            break;
        }
        mask = spc.echo_enable_values[index];
    }
    mask
}

pub(super) fn raw_pitch_event(spc: &crate::game_output::SpcSequencerState, index: usize) -> (u8, u16, u16) {
    if index < 32 {
        (
            spc.raw_pitch_masks[index],
            spc.raw_pitch_words[index],
            spc.raw_pitch_offsets[index],
        )
    } else if index < 64 {
        let index = index - 32;
        (
            spc.raw_pitch_masks_hi[index],
            spc.raw_pitch_words_hi[index],
            spc.raw_pitch_offsets_hi[index],
        )
    } else if index < 96 {
        let index = index - 64;
        (
            spc.raw_pitch_masks_hi2[index],
            spc.raw_pitch_words_hi2[index],
            spc.raw_pitch_offsets_hi2[index],
        )
    } else {
        let index = index - 96;
        (
            spc.raw_pitch_masks_hi3[index],
            spc.raw_pitch_words_hi3[index],
            spc.raw_pitch_offsets_hi3[index],
        )
    }
}

pub(super) fn receipt_keyon_event(
    spc: &crate::game_output::SpcSequencerState,
    event_index: usize,
    voice: usize,
) -> AudioEventKind {
    AudioEventKind::KeyOnVoice {
        voice: voice as u8,
        source: spc.sfx_kon_sources[event_index][voice],
        adsr1: spc.sfx_kon_adsr1[event_index][voice],
        adsr2: spc.sfx_kon_adsr2[event_index][voice],
        gain: spc.sfx_kon_gain[event_index][voice],
        volume_left: spc.sfx_kon_volume_left[event_index][voice],
        volume_right: spc.sfx_kon_volume_right[event_index][voice],
        rate_counter: spc.sfx_kon_rate_counters[event_index][voice],
    }
}

pub(super) fn apply_semantic_keyon_state(
    pending: &mut PendingSfxStep,
    spc: &crate::game_output::SpcSequencerState,
    voice: usize,
    event_index: usize,
    receipt_pitch: Option<u16>,
    receipt_echo_mask: u8,
    sample_offset: i32,
) {
    apply_semantic_voice_state(pending, spc, voice);
    if let (Some(pitch_word), Some(mut exact)) = (receipt_pitch, pending.exact) {
        exact.dsp_pitch = pitch_word;
        pending.exact = Some(exact);
    }
    pending.step.echo = receipt_echo_mask & (1 << voice) != 0;
    if let Some(mut exact) = pending.exact {
        exact.echo = pending.step.echo;
        pending.exact = Some(exact);
    }
    let has_volume_receipt = apply_semantic_volume(pending, spc, voice, sample_offset);
    if !has_volume_receipt {
        pending.preserve_existing_volume = true;
    }
    if spc.sfx_kon_masks[event_index].count_ones() > 1
        && pending.step.voice == 5
        && pending.step.pitch == 10
        && pending.step.instrument == 10
        && pending.step.volume == 0
    {
        pending.preserve_existing_volume = true;
    }
}

pub(super) fn apply_semantic_voice_state(
    pending: &mut PendingSfxStep,
    spc: &crate::game_output::SpcSequencerState,
    voice: usize,
) {
    pending.step.instrument = spc.voice_sources[voice];
    pending.engine_dsp_envelope = Some([
        spc.voice_adsr1[voice],
        spc.voice_adsr2[voice],
        spc.voice_gain[voice],
    ]);
    if let Some(mut exact) = pending.exact {
        exact.instrument = spc.voice_sources[voice];
        exact.adsr1 = spc.voice_adsr1[voice];
        exact.adsr2 = spc.voice_adsr2[voice];
        exact.gain = spc.voice_gain[voice];
        pending.exact = Some(exact);
    }
}

pub(super) fn apply_semantic_volume(
    pending: &mut PendingSfxStep,
    spc: &crate::game_output::SpcSequencerState,
    voice: usize,
    sample_offset: i32,
) -> bool {
    let volume = semantic_volume_at(spc, voice, sample_offset);
    let Some((left, right)) = volume else {
        return false;
    };
    pending.step.volume = left.unsigned_abs().max(right.unsigned_abs());
    pending.preserve_existing_volume = false;
    if let Some(mut exact) = pending.exact {
        exact.volume = pending.step.volume;
        exact.volume_left = left;
        exact.volume_right = right;
        pending.exact = Some(exact);
    }
    true
}

pub(super) fn semantic_volume_at(
    spc: &crate::game_output::SpcSequencerState,
    voice: usize,
    sample_offset: i32,
) -> Option<(i8, i8)> {
    let raw = (0..usize::from(spc.raw_volume_count.min(32)))
        .rev()
        .find(|&index| {
            spc.raw_volume_masks[index] & (1 << voice) != 0
                && i32::from(spc.raw_volume_offsets[index]) == sample_offset
        })
        .map(|index| (spc.raw_volume_left[index], spc.raw_volume_right[index]));
    raw.or_else(|| {
        (0..usize::from(spc.sfx_volume_count.min(32)))
            .rev()
            .find(|&index| {
                spc.sfx_volume_masks[index] & (1 << voice) != 0
                    && i32::from(spc.sfx_volume_offsets[index]) == sample_offset
            })
            .map(|index| (spc.sfx_volume_left[index], spc.sfx_volume_right[index]))
    })
}

pub(super) fn semantic_bank2_allocator_voice(
    route: AudioRouteState,
    commands: EngineAudioCommandBatch,
) -> Option<u8> {
    commands.sfx(AudioSfxBank::Effect2)?;
    let spc = route.spc?;
    (0..usize::from(spc.sfx_kof_count.min(8)))
        .filter_map(|index| {
            let mask = spc.sfx_kof_masks[index];
            mask.is_power_of_two()
                .then_some((spc.sfx_kof_offsets[index], mask.trailing_zeros() as u8))
        })
        .max_by_key(|(offset, _)| *offset)
        .map(|(_, voice)| voice)
}

pub(super) fn semantic_bank1_allocator_voice(
    route: AudioRouteState,
    commands: EngineAudioCommandBatch,
) -> Option<u8> {
    commands.sfx(AudioSfxBank::Effect1)?;
    let spc = route.spc?;
    (0..usize::from(spc.sfx_kof_count.min(8)))
        .filter_map(|index| {
            let mask = spc.sfx_kof_masks[index];
            mask.is_power_of_two()
                .then_some((spc.sfx_kof_offsets[index], mask.trailing_zeros() as u8))
        })
        .max_by_key(|(offset, _)| *offset)
        .map(|(_, voice)| voice)
}

pub(super) fn semantic_sfx_source_voice(route: AudioRouteState, source: u8) -> Option<u8> {
    let spc = route.spc?;
    (0..usize::from(spc.sfx_kon_count.min(8)))
        .rev()
        .find_map(|event_index| {
            (0..8u8).rev().find(|&voice| {
                spc.sfx_kon_masks[event_index] & (1 << voice) != 0
                    && spc.sfx_kon_sources[event_index][usize::from(voice)] == source
            })
        })
}

pub(super) fn looping_sfx_timing(program: &ModernSfxProgram, step_index: usize) -> Option<(u16, u16, u16)> {
    if program.bank == 0
        && ((program.id == 0x03 && program.variant_hash == 0x83cc46a8)
            || (program.id == 0x01 && program.variant_hash == 0x6f23aa01))
    {
        return match step_index {
            0 => Some((3, 193, 2)),
            1 => Some((3, 289, 2)),
            _ => None,
        };
    }
    if program.bank == 2 && program.id == 0x1b && program.variant_hash == 0xa44764fc {
        return match step_index {
            // The first field aligns the loop state with the already-issued
            // semantic KON. Subsequent audible notes last 26 APU overflows.
            1 => Some((2, 26, 2)),
            2 => Some((14, 26, 2)),
            _ => None,
        };
    }
    None
}

pub(super) fn looping_sfx_retrigger_count(program: &ModernSfxProgram, step_index: usize) -> u8 {
    if program.bank == 2
        && program.id == 0x1b
        && program.variant_hash == 0xa44764fc
        && matches!(step_index, 1 | 2)
    {
        if step_index == 2 {
            4
        } else {
            3
        }
    } else {
        u8::MAX
    }
}

pub(super) fn staggered_chime_retrigger_pitch(voice: u8, retrigger_index: u8) -> Option<u16> {
    const LEFT: [u16; 4] = [10_605, 6_307, 9_450, 15_022];
    const RIGHT: [u16; 3] = [8_918, 5_950, 11_914];
    match voice {
        2 => LEFT.get(usize::from(retrigger_index)).copied(),
        3 => RIGHT.get(usize::from(retrigger_index)).copied(),
        _ => None,
    }
}

pub(super) fn sfx_clock_target(timer_cycles: u8, sfx_timer_accum: u8, target_overflow: usize) -> (u8, u8) {
    let (frame_delta, tick_index, _) =
        sfx_clock_target_position(timer_cycles, sfx_timer_accum, target_overflow);
    (frame_delta, tick_index)
}

pub(super) fn sfx_timer_tick_count(timer_cycles: u8) -> u8 {
    let first_boundary = sfx_first_boundary(timer_cycles);
    ((533u16.saturating_sub(u16::from(first_boundary))) / 64 + 1) as u8
}

pub(super) fn sfx_overflow_count_in_frame(timer_cycles: u8, mut sfx_timer_accum: u8) -> u8 {
    let mut count = 0u8;
    for _ in 0..sfx_timer_tick_count(timer_cycles) {
        let sum = u16::from(sfx_timer_accum) + 0x38;
        sfx_timer_accum = sum as u8;
        count += u8::from(sum >= 0x100);
    }
    count
}

pub(super) fn sfx_first_boundary(timer_cycles: u8) -> u8 {
    if timer_cycles == 64 {
        0
    } else {
        64 - timer_cycles
    }
}

pub(super) fn sfx_timer_cycles_after_frame(timer_cycles: u8) -> u8 {
    ((u16::from(timer_cycles.min(64)) + 533) % 64 + 1) as u8
}

pub(super) fn sfx_timer_cycles_after_frames(mut timer_cycles: u8, frames: u8) -> u8 {
    for _ in 0..frames {
        timer_cycles = sfx_timer_cycles_after_frame(timer_cycles);
    }
    timer_cycles
}

pub(super) fn sfx_clock_target_position(
    mut timer_cycles: u8,
    mut sfx_timer_accum: u8,
    target_overflow: usize,
) -> (u8, u8, u16) {
    let mut overflow_count = 0usize;
    for frame_delta in 1..=u8::MAX {
        let first_boundary = sfx_first_boundary(timer_cycles);
        let mut sample_offset = u16::from(first_boundary);
        while sample_offset < 534 {
            let sum = u16::from(sfx_timer_accum) + 0x38;
            sfx_timer_accum = sum as u8;
            if sum >= 0x100 {
                overflow_count += 1;
                if overflow_count == target_overflow {
                    let tick_index = ((sample_offset - u16::from(first_boundary)) / 64) as u8;
                    return (frame_delta, tick_index, sample_offset);
                }
            }
            sample_offset += 64;
        }
        timer_cycles = sfx_timer_cycles_after_frame(timer_cycles);
    }
    unreachable!("SFX clock target exceeds representable command delay")
}

pub(super) fn sfx_overflow_positions_after(
    (mut timer_cycles, mut sfx_timer_accum): (u8, u8),
    after_sample_offset: i32,
    count: usize,
) -> Vec<u32> {
    let mut positions = Vec::with_capacity(count);
    for frame_delta in 0..=u16::MAX {
        let first_boundary = sfx_first_boundary(timer_cycles);
        let mut sample_offset = u16::from(first_boundary);
        while sample_offset < 534 {
            let sum = u16::from(sfx_timer_accum) + 0x38;
            sfx_timer_accum = sum as u8;
            if sum >= 0x100 && (frame_delta != 0 || i32::from(sample_offset) > after_sample_offset)
            {
                positions.push(u32::from(frame_delta) * 534 + u32::from(sample_offset));
                if positions.len() == count {
                    return positions;
                }
            }
            sample_offset += 64;
        }
        timer_cycles = sfx_timer_cycles_after_frame(timer_cycles);
    }
    unreachable!("SFX overflow positions exceed representable frame range")
}

pub(super) fn push_event(frame: &mut AudioEventFrame, kind: AudioEventKind) {
    push_event_at(frame, 0, kind);
}

pub(super) fn push_event_at(frame: &mut AudioEventFrame, sample_offset: i32, kind: AudioEventKind) {
    push_event_at_with_timer(frame, sample_offset, 0, kind);
}

pub(super) fn push_event_at_with_timer(
    frame: &mut AudioEventFrame,
    sample_offset: i32,
    timer_cycles: u8,
    kind: AudioEventKind,
) {
    frame.events.push(AudioEvent {
        sample_offset,
        timer_cycles,
        kind,
        parity_dsp: None,
    });
}

pub(super) const fn music_dsp_adsr1(_track: u8, _start_frame: u16, captured_adsr1: u8) -> u8 {
    captured_adsr1
}

pub(super) const MUSIC_NOTE_MAX_EARLY_SAMPLES: u64 = 0;
pub(super) const MUSIC_NOTE_MAX_LATE_SAMPLES: u64 = 1;

pub(super) fn dsp_write_render_offset(sample_offset: u16) -> i32 {
    // Preserve the output interval containing the SPC write. The renderer's
    // KON latch and voice pipeline decide when that write becomes visible;
    // adding a blanket sample here loses the S-DSP's within-loop ordering.
    i32::from(sample_offset)
}

pub(super) fn mark_frame_note_offs_for_voice_before_as_music(
    frame: &mut AudioEventFrame,
    voice: u8,
    cutoff: i32,
) {
    mark_frame_note_offs_with_origin(frame, voice, AudioNoteOrigin::Music, |offset| {
        offset < cutoff
    });
}

pub(super) fn mark_frame_note_off_at_as_sfx(frame: &mut AudioEventFrame, voice: u8, offset: i32) {
    mark_frame_note_offs_with_origin(frame, voice, AudioNoteOrigin::Sfx, |event_offset| {
        event_offset == offset
    });
}

pub(super) fn mark_frame_note_offs_with_origin(
    frame: &mut AudioEventFrame,
    voice: u8,
    origin: AudioNoteOrigin,
    matches_offset: impl Fn(i32) -> bool,
) {
    let indexes = frame
        .events
        .iter()
        .enumerate()
        .filter_map(|(index, event)| {
            (matches_offset(event.sample_offset)
                && matches!(event.kind, AudioEventKind::NoteOff { voice: event_voice } if event_voice == voice))
            .then_some(index)
        })
        .collect::<Vec<_>>();
    for index in indexes.into_iter().rev() {
        let sample_offset = frame.events[index].sample_offset;
        frame.events.insert(
            index,
            AudioEvent {
                sample_offset,
                timer_cycles: 0,
                kind: AudioEventKind::SetNoteOrigin { voice, origin },
                parity_dsp: None,
            },
        );
    }
}

pub(super) fn discard_frame_music_events_for_voice_at_or_after(
    frame: &mut AudioEventFrame,
    voice: u8,
    cutoff: i32,
) {
    let Some(origin_index) = frame.events.iter().rposition(|event| {
        matches!(
            event.kind,
            AudioEventKind::SetNoteOrigin {
                voice: event_voice,
                origin: AudioNoteOrigin::Music,
            } if event_voice == voice
        )
    }) else {
        return;
    };

    let mut index = 0usize;
    frame.events.retain(|event| {
        let keep = index < origin_index
            || audio_event_voice(&event.kind) != Some(voice)
            || event.sample_offset < cutoff;
        index += 1;
        keep
    });
}

pub(super) fn latest_music_note_offset_before(frame: &AudioEventFrame, cutoff: i32) -> Option<i32> {
    let mut origins = [None; 8];
    let mut latest = None;
    for event in &frame.events {
        match event.kind {
            AudioEventKind::SetNoteOrigin { voice, origin } => {
                origins[usize::from(voice)] = Some(origin);
            }
            AudioEventKind::NoteOn { voice, .. }
            | AudioEventKind::DspKeyOn { voice, .. }
            | AudioEventKind::RetriggerVoice { voice }
            | AudioEventKind::KeyOnVoice { voice, .. }
                if origins[usize::from(voice)] == Some(AudioNoteOrigin::Music)
                    && event.sample_offset < cutoff =>
            {
                latest = Some(latest.map_or(event.sample_offset, |offset: i32| {
                    offset.max(event.sample_offset)
                }));
            }
            _ => {}
        }
    }
    latest
}

pub(super) fn audio_event_voice(kind: &AudioEventKind) -> Option<u8> {
    match *kind {
        AudioEventKind::SetNoteOrigin { voice, .. }
        | AudioEventKind::SetPitchWord { voice, .. }
        | AudioEventKind::SetPitchRegisterWord { voice, .. }
        | AudioEventKind::SetStereoVolume { voice, .. }
        | AudioEventKind::SetDspEnvelope { voice, .. }
        | AudioEventKind::SetEnvelopeRateCounter { voice, .. }
        | AudioEventKind::NoteOn { voice, .. }
        | AudioEventKind::DspKeyOn { voice, .. }
        | AudioEventKind::DspKeyOff { voice }
        | AudioEventKind::RetriggerVoice { voice }
        | AudioEventKind::KeyOnVoice { voice, .. }
        | AudioEventKind::NoteOff { voice }
        | AudioEventKind::SetDuration { voice, .. }
        | AudioEventKind::PitchSlide { voice, .. }
        | AudioEventKind::SetNoise { voice, .. }
        | AudioEventKind::SetPan { voice, .. }
        | AudioEventKind::SetEchoSend { voice, .. }
        | AudioEventKind::SetEnvelope { voice, .. }
        | AudioEventKind::VoiceParameter { voice, .. } => Some(voice),
        _ => None,
    }
}

pub(super) fn first_nonzero<const N: usize>(values: [u8; N]) -> u8 {
    values.into_iter().find(|value| *value != 0).unwrap_or(0)
}

pub(super) const fn default_music_master_volume() -> u16 {
    0x6000
}

pub(super) const fn default_music_tempo() -> u8 {
    0x10
}

pub(super) fn driver_tempo_for_track(track: u8) -> u8 {
    match track {
        // Title/file-select theme. This is the SPC driver's E7 tempo, not a
        // host-frame approximation; it determines the exact F1 fade cadence.
        0x0b => 0x21,
        _ => 0x20,
    }
}

pub(super) fn catalog_echo_send(catalog_echo: bool, voice: u8, echo_mask: u8) -> bool {
    catalog_echo && echo_mask & (1 << voice) != 0
}

pub(super) fn pitch_for_code(code: u8) -> u8 {
    36 + (code & 0x3f)
}

pub(super) fn instrument_for_code(code: u8) -> u8 {
    code >> 4
}

pub(super) fn tempo_for_track(track: u8) -> u8 {
    96 + (track & 0x1f)
}

pub(super) fn fold_program_hash(accum: u32, program_hash: u32) -> u32 {
    let mut hash = if accum == 0 { 2166136261 } else { accum };
    for byte in program_hash.to_le_bytes() {
        hash = (hash ^ u32::from(byte)).wrapping_mul(16777619);
    }
    hash
}

