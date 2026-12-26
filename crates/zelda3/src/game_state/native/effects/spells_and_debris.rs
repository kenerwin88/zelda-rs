//! Medallion spell scratch (Quake, Bombos, angle scratch), Happiness Pond rupees, and weathervane debris.

use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct EffectAngleScratchState {
    pub(super) angles: [u8; EFFECT_ANGLE_WORK_LEN],
}

pub(super) const EFFECT_ANGLE_WORK_LEN: usize = 9;

impl EffectAngleScratchState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut angles = [0; EFFECT_ANGLE_WORK_LEN];
        for (slot, value) in angles.iter_mut().enumerate() {
            *value = ram.get(EFFECT_ANGLE_WORK + slot).copied().unwrap_or(0);
        }
        Self { angles }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_range(
            EFFECT_ANGLE_WORK..EFFECT_ANGLE_WORK + EFFECT_ANGLE_WORK_LEN,
            &self.angles,
        );
    }

    pub(crate) fn angle(&self, slot: usize) -> u8 {
        self.angles.get(slot).copied().unwrap_or(0)
    }

    pub(crate) fn trailing_angle(&self) -> u8 {
        self.angle(4)
    }

    pub(crate) fn radial_radius(&self) -> u8 {
        self.angle(8)
    }

    pub(crate) fn set_angle(&mut self, slot: usize, value: u8) {
        if let Some(angle) = self.angles.get_mut(slot) {
            *angle = value;
        }
    }

    pub(crate) fn set_angles4(&mut self, values: &[u8], start: usize) {
        for slot in 0..4 {
            self.set_angle(slot, values[start + slot]);
        }
    }

    pub(crate) fn add_angle_mod64(&mut self, slot: usize, value: u8) -> u8 {
        let angle = self.angle(slot).wrapping_add(value) & 0x3f;
        self.set_angle(slot, angle);
        angle
    }

    pub(crate) fn set_trailing_angle(&mut self, value: u8) {
        self.set_angle(4, value);
    }

    pub(crate) fn add_trailing_angle_mod64(&mut self, value: u8) -> u8 {
        self.add_angle_mod64(4, value)
    }

    pub(crate) fn set_radial_radius(&mut self, value: u8) {
        self.set_angle(8, value);
    }
}

// The $7F58xx ancilla scratch is C-aliased across mutually-exclusive effects and is
// no longer bulk-projected (see EffectsState::write_to_ram). Re-read from RAM before
// mutating so a setter composes with whichever effect wrote the window last.
adopting_bridge!(NativeEffectAngleScratchBridgeMut, state: EffectAngleScratchState);

impl<'a> NativeEffectAngleScratchBridgeMut<'a> {
    forward_synced! {
        state;
        fn set_angle(slot: usize, value: u8);
        fn set_angles4(values: &[u8], start: usize);
        fn add_angle_mod64(slot: usize, value: u8) -> u8;
        fn set_trailing_angle(value: u8);
        fn add_trailing_angle_mod64(value: u8) -> u8;
        fn set_radial_radius(value: u8);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct QuakeBoltState {
    pub(super) timers: [u8; QUAKE_BOLT_SLOTS],
    pub(super) phases: [u8; QUAKE_BOLT_SLOTS],
}

impl QuakeBoltState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut state = Self::default();
        for slot in 0..QUAKE_BOLT_SLOTS {
            state.timers[slot] = ram.get(QUAKE_BOLT_TIMER + slot).copied().unwrap_or(0);
            state.phases[slot] = ram.get(QUAKE_BOLT_PHASE + slot).copied().unwrap_or(0);
        }
        state
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_range(
            QUAKE_BOLT_TIMER..QUAKE_BOLT_TIMER + QUAKE_BOLT_SLOTS,
            &self.timers,
        );
        ram.write_range(
            QUAKE_BOLT_PHASE..QUAKE_BOLT_PHASE + QUAKE_BOLT_SLOTS,
            &self.phases,
        );
    }

    pub(crate) fn slot(&self, slot: usize) -> QuakeBoltSlotState {
        QuakeBoltSlotState {
            timer: self.timer(slot),
            phase: self.phase(slot),
        }
    }

    pub(super) fn timer(&self, slot: usize) -> u8 {
        self.timers.get(slot).copied().unwrap_or(0)
    }

    pub(super) fn phase(&self, slot: usize) -> u8 {
        self.phases.get(slot).copied().unwrap_or(0)
    }

    pub(super) fn set_timer(&mut self, slot: usize, value: u8) {
        if let Some(timer) = self.timers.get_mut(slot) {
            *timer = value;
        }
    }

    pub(super) fn tick_timer(&mut self, slot: usize) -> u8 {
        let value = self.timer(slot).wrapping_sub(1);
        self.set_timer(slot, value);
        value
    }

    pub(super) fn set_phase(&mut self, slot: usize, value: u8) {
        if let Some(phase) = self.phases.get_mut(slot) {
            *phase = value;
        }
    }

    pub(super) fn advance_phase(&mut self, slot: usize) -> u8 {
        let value = self.phase(slot).wrapping_add(1);
        self.set_phase(slot, value);
        value
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct QuakeBoltSlotState {
    pub(super) timer: u8,
    pub(super) phase: u8,
}

impl QuakeBoltSlotState {
    pub(crate) fn timer(&self) -> u8 {
        self.timer
    }

    pub(crate) fn phase(&self) -> u8 {
        self.phase
    }
}

pub(crate) struct NativeQuakeBoltBridgeMut<'a> {
    pub(super) state: &'a mut QuakeBoltState,
    pub(super) ram: &'a mut [u8],
    pub(super) slot: usize,
}

impl<'a> NativeQuakeBoltBridgeMut<'a> {
    pub(crate) fn new(state: &'a mut QuakeBoltState, ram: &'a mut [u8], slot: usize) -> Self {
        *state = QuakeBoltState::load_from_ram(&*ram);
        // The $7F58xx ancilla scratch is C-aliased across mutually-exclusive effects and is
        // no longer bulk-projected (see EffectsState::write_to_ram). Re-read from RAM before
        // mutating so a setter composes with whichever effect wrote the window last.
        *state = QuakeBoltState::load_from_ram(ram);
        Self { state, ram, slot }
    }

    pub(super) fn sync(&mut self) {
        self.state
            .write_to_ram(&mut crate::game_state::native::ram_target::DiffTarget::new(
                self.ram,
            ));
        self.debug_assert_matches_ram();
    }

    pub(super) fn debug_assert_matches_ram(&self) {
        debug_assert_eq!(*self.state, QuakeBoltState::load_from_ram(self.ram));
    }

    pub(crate) fn set_timer(&mut self, value: u8) {
        self.state.set_timer(self.slot, value);
        self.sync();
    }

    pub(crate) fn tick_timer(&mut self) -> u8 {
        let value = self.state.tick_timer(self.slot);
        self.sync();
        value
    }

    pub(crate) fn set_phase(&mut self, value: u8) {
        self.state.set_phase(self.slot, value);
        self.sync();
    }

    pub(crate) fn advance_phase(&mut self) -> u8 {
        let value = self.state.advance_phase(self.slot);
        self.sync();
        value
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct QuakeSpellState {
    pub(super) active_bolt_limit: u8,
    pub(super) pending_step: u8,
    pub(super) origin_x: u16,
    pub(super) origin_y: u16,
    pub(super) screen_shake_y: u16,
}

impl QuakeSpellState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            active_bolt_limit: ram.get(QUAKE_ACTIVE_BOLT_LIMIT).copied().unwrap_or(0),
            pending_step: ram.get(QUAKE_PENDING_STEP).copied().unwrap_or(0),
            origin_x: read_le_u16(ram, QUAKE_ORIGIN_X),
            origin_y: read_le_u16(ram, QUAKE_ORIGIN_Y),
            screen_shake_y: read_le_u16(ram, QUAKE_SCREEN_SHAKE_Y),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_byte(QUAKE_ACTIVE_BOLT_LIMIT, self.active_bolt_limit);
        ram.write_byte(QUAKE_PENDING_STEP, self.pending_step);
        ram.write_word(QUAKE_ORIGIN_X, self.origin_x);
        ram.write_word(QUAKE_ORIGIN_Y, self.origin_y);
        ram.write_word(QUAKE_SCREEN_SHAKE_Y, self.screen_shake_y);
    }

    pub(crate) fn active_bolt_limit(&self) -> u8 {
        self.active_bolt_limit
    }

    pub(crate) fn pending_step(&self) -> u8 {
        self.pending_step
    }

    pub(crate) fn origin_x(&self) -> u16 {
        self.origin_x
    }

    pub(crate) fn origin_y(&self) -> u16 {
        self.origin_y
    }

    pub(crate) fn screen_shake_y(&self) -> u16 {
        self.screen_shake_y
    }

    pub(crate) fn set_active_bolt_limit(&mut self, value: u8) {
        self.active_bolt_limit = value;
    }

    pub(crate) fn set_pending_step(&mut self, value: u8) {
        self.pending_step = value;
    }

    pub(crate) fn set_origin(&mut self, x: u16, y: u16) {
        self.origin_x = x;
        self.origin_y = y;
    }

    pub(crate) fn set_screen_shake_y(&mut self, value: u16) {
        self.screen_shake_y = value;
    }

    pub(crate) fn invert_screen_shake_y(&mut self) -> u16 {
        let value = self.screen_shake_y;
        self.screen_shake_y = 0u16.wrapping_sub(value);
        value
    }
}

// The $7F58xx ancilla scratch is C-aliased across mutually-exclusive effects and is
// no longer bulk-projected (see EffectsState::write_to_ram). Re-read from RAM before
// mutating so a setter composes with whichever effect wrote the window last.
adopting_bridge!(NativeQuakeSpellBridgeMut, state: QuakeSpellState);

impl<'a> NativeQuakeSpellBridgeMut<'a> {
    forward_synced! {
        state;
        fn set_active_bolt_limit(value: u8);
        fn set_pending_step(value: u8);
        fn set_origin(x: u16, y: u16);
        fn set_screen_shake_y(value: u16);
        fn invert_screen_shake_y() -> u16;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct BombosSpellState {
    pub(super) mode: u8,
    pub(super) fire_column_radius: u8,
    pub(super) blast_release_locked: u8,
    pub(super) blast_release_countdown: u8,
    pub(super) fire_column_timers: [u8; BOMBOS_FIRE_COLUMN_SLOTS],
    pub(super) fire_column_phases: [u8; BOMBOS_FIRE_COLUMN_SLOTS],
    pub(super) fire_column_radial_angles: [u8; BOMBOS_FIRE_COLUMN_SLOTS],
    pub(super) fire_column_x: [u16; BOMBOS_FIRE_COLUMN_SLOTS],
    pub(super) fire_column_y: [u16; BOMBOS_FIRE_COLUMN_SLOTS],
    pub(super) blast_phases: [u8; BOMBOS_BLAST_SLOTS],
    pub(super) blast_timers: [u8; BOMBOS_BLAST_SLOTS],
    pub(super) fire_column_seed_x: [u16; BOMBOS_FIRE_COLUMN_SEED_SLOTS],
    pub(super) fire_column_seed_y: [u16; BOMBOS_FIRE_COLUMN_SEED_SLOTS],
    pub(super) blast_x: [u16; BOMBOS_BLAST_SLOTS],
    pub(super) blast_y: [u16; BOMBOS_BLAST_SLOTS],
}

impl BombosSpellState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut state = Self {
            mode: ram.get(BOMBOS_MODE).copied().unwrap_or(0),
            fire_column_radius: ram.get(BOMBOS_FIRE_COLUMN_RADIUS).copied().unwrap_or(0),
            blast_release_locked: ram.get(BOMBOS_BLAST_RELEASE_LOCKED).copied().unwrap_or(0),
            blast_release_countdown: ram
                .get(BOMBOS_BLAST_RELEASE_COUNTDOWN)
                .copied()
                .unwrap_or(0),
            fire_column_seed_x: read_word_bank::<BOMBOS_FIRE_COLUMN_SEED_SLOTS>(
                ram,
                BOMBOS_FIRE_COLUMN_SEED_X,
            ),
            fire_column_seed_y: read_word_bank::<BOMBOS_FIRE_COLUMN_SEED_SLOTS>(
                ram,
                BOMBOS_FIRE_COLUMN_SEED_Y,
            ),
            blast_x: read_word_bank::<BOMBOS_BLAST_SLOTS>(ram, BOMBOS_BLAST_X),
            blast_y: read_word_bank::<BOMBOS_BLAST_SLOTS>(ram, BOMBOS_BLAST_Y),
            ..Self::default()
        };
        for slot in 0..BOMBOS_FIRE_COLUMN_SLOTS {
            state.fire_column_timers[slot] = ram
                .get(BOMBOS_FIRE_COLUMN_TIMER + slot)
                .copied()
                .unwrap_or(0);
            state.fire_column_phases[slot] = ram
                .get(BOMBOS_FIRE_COLUMN_PHASE + slot)
                .copied()
                .unwrap_or(0);
            state.fire_column_radial_angles[slot] = ram
                .get(BOMBOS_FIRE_COLUMN_RADIAL_ANGLE + slot)
                .copied()
                .unwrap_or(0);
            state.fire_column_x[slot] =
                read_split_u16(ram, BOMBOS_FIRE_COLUMN_X_LO, BOMBOS_FIRE_COLUMN_X_HI, slot);
            state.fire_column_y[slot] =
                read_split_u16(ram, BOMBOS_FIRE_COLUMN_Y_LO, BOMBOS_FIRE_COLUMN_Y_HI, slot);
        }
        for slot in 0..BOMBOS_BLAST_SLOTS {
            state.blast_phases[slot] = ram.get(BOMBOS_BLAST_PHASE + slot).copied().unwrap_or(0);
            state.blast_timers[slot] = ram.get(BOMBOS_BLAST_TIMER + slot).copied().unwrap_or(0);
        }
        state
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_byte(BOMBOS_MODE, self.mode);
        ram.write_byte(BOMBOS_FIRE_COLUMN_RADIUS, self.fire_column_radius);
        ram.write_byte(BOMBOS_BLAST_RELEASE_LOCKED, self.blast_release_locked);
        ram.write_byte(BOMBOS_BLAST_RELEASE_COUNTDOWN, self.blast_release_countdown);
        for slot in 0..BOMBOS_FIRE_COLUMN_SLOTS {
            ram.write_byte(
                BOMBOS_FIRE_COLUMN_TIMER + slot,
                self.fire_column_timers[slot],
            );
            ram.write_byte(
                BOMBOS_FIRE_COLUMN_PHASE + slot,
                self.fire_column_phases[slot],
            );
            ram.write_byte(
                BOMBOS_FIRE_COLUMN_RADIAL_ANGLE + slot,
                self.fire_column_radial_angles[slot],
            );
            write_split_u16(
                ram,
                BOMBOS_FIRE_COLUMN_X_LO,
                BOMBOS_FIRE_COLUMN_X_HI,
                slot,
                self.fire_column_x[slot],
            );
            write_split_u16(
                ram,
                BOMBOS_FIRE_COLUMN_Y_LO,
                BOMBOS_FIRE_COLUMN_Y_HI,
                slot,
                self.fire_column_y[slot],
            );
        }
        ram.write_range(
            BOMBOS_BLAST_PHASE..(BOMBOS_BLAST_SLOTS + BOMBOS_BLAST_PHASE),
            &self.blast_phases[..BOMBOS_BLAST_SLOTS],
        );
        ram.write_range(
            BOMBOS_BLAST_TIMER..(BOMBOS_BLAST_SLOTS + BOMBOS_BLAST_TIMER),
            &self.blast_timers[..BOMBOS_BLAST_SLOTS],
        );
        write_word_bank(ram, BOMBOS_FIRE_COLUMN_SEED_X, self.fire_column_seed_x);
        write_word_bank(ram, BOMBOS_FIRE_COLUMN_SEED_Y, self.fire_column_seed_y);
        write_word_bank(ram, BOMBOS_BLAST_X, self.blast_x);
        write_word_bank(ram, BOMBOS_BLAST_Y, self.blast_y);
    }

    pub(crate) fn mode(&self) -> u8 {
        self.mode
    }

    pub(crate) fn fire_column_radius(&self) -> u8 {
        self.fire_column_radius
    }

    pub(crate) fn blast_release_locked(&self) -> bool {
        self.blast_release_locked != 0
    }

    pub(crate) fn fire_column(&self, slot: usize) -> BombosFireColumnState {
        BombosFireColumnState {
            timer: self.fire_column_timers.get(slot).copied().unwrap_or(0),
            phase: self.fire_column_phases.get(slot).copied().unwrap_or(0),
            radial_angle: self
                .fire_column_radial_angles
                .get(slot)
                .copied()
                .unwrap_or(0),
            x: self.fire_column_x.get(slot).copied().unwrap_or(0),
            y: self.fire_column_y.get(slot).copied().unwrap_or(0),
        }
    }

    pub(crate) fn blast(&self, slot: usize) -> BombosBlastState {
        BombosBlastState {
            phase: self.blast_phases.get(slot).copied().unwrap_or(0),
            timer: self.blast_timers.get(slot).copied().unwrap_or(0),
        }
    }

    pub(crate) fn fire_column_seed_x(&self, slot: usize) -> u16 {
        self.fire_column_seed_x.get(slot).copied().unwrap_or(0)
    }

    pub(crate) fn fire_column_seed_y(&self, slot: usize) -> u16 {
        self.fire_column_seed_y.get(slot).copied().unwrap_or(0)
    }

    pub(crate) fn blast_x(&self, slot: usize) -> u16 {
        self.blast_x.get(slot).copied().unwrap_or(0)
    }

    pub(crate) fn blast_y(&self, slot: usize) -> u16 {
        self.blast_y.get(slot).copied().unwrap_or(0)
    }

    pub(crate) fn set_mode(&mut self, value: u8) {
        self.mode = value;
    }

    pub(crate) fn set_fire_column_radius(&mut self, value: u8) {
        self.fire_column_radius = value;
    }

    pub(crate) fn grow_fire_column_radius(&mut self, value: u8, limit: u8) -> u8 {
        let next = self.fire_column_radius.wrapping_add(value);
        let radius = if next >= limit { limit } else { next };
        self.fire_column_radius = radius;
        radius
    }

    pub(crate) fn set_blast_release_locked(&mut self, value: bool) {
        self.blast_release_locked = u8::from(value);
    }

    pub(crate) fn set_blast_release_countdown(&mut self, value: u8) {
        self.blast_release_countdown = value;
    }

    pub(crate) fn tick_blast_release_countdown(&mut self) -> u8 {
        self.blast_release_countdown = self.blast_release_countdown.wrapping_sub(1);
        self.blast_release_countdown
    }

    pub(crate) fn set_fire_column_seed_position(&mut self, slot: usize, x: u16, y: u16) {
        if let Some(seed_x) = self.fire_column_seed_x.get_mut(slot) {
            *seed_x = x;
        }
        if let Some(seed_y) = self.fire_column_seed_y.get_mut(slot) {
            *seed_y = y;
        }
    }

    pub(crate) fn set_blast_position(&mut self, slot: usize, x: u16, y: u16) {
        if let Some(blast_x) = self.blast_x.get_mut(slot) {
            *blast_x = x;
        }
        if let Some(blast_y) = self.blast_y.get_mut(slot) {
            *blast_y = y;
        }
    }

    pub(super) fn set_fire_column_timer(&mut self, slot: usize, value: u8) {
        if let Some(timer) = self.fire_column_timers.get_mut(slot) {
            *timer = value;
        }
    }

    pub(super) fn tick_fire_column_timer(&mut self, slot: usize) -> u8 {
        let value = self
            .fire_column_timers
            .get(slot)
            .copied()
            .unwrap_or(0)
            .wrapping_sub(1);
        self.set_fire_column_timer(slot, value);
        value
    }

    pub(super) fn set_fire_column_phase(&mut self, slot: usize, value: u8) {
        if let Some(phase) = self.fire_column_phases.get_mut(slot) {
            *phase = value;
        }
    }

    pub(super) fn advance_fire_column_phase(&mut self, slot: usize) -> u8 {
        let value = self
            .fire_column_phases
            .get(slot)
            .copied()
            .unwrap_or(0)
            .wrapping_add(1);
        self.set_fire_column_phase(slot, value);
        value
    }

    pub(super) fn set_fire_column_radial_angle(&mut self, slot: usize, value: u8) {
        if let Some(angle) = self.fire_column_radial_angles.get_mut(slot) {
            *angle = value;
        }
        if let Some(position_slot) = slot.checked_sub(BOMBOS_FIRE_COLUMN_Y_LOW_RADIAL_OFFSET) {
            if let Some(y) = self.fire_column_y.get_mut(position_slot) {
                *y = (*y & 0xff00) | u16::from(value);
            }
        }
    }

    pub(super) fn add_fire_column_radial_angle(&mut self, slot: usize, value: u8) -> u8 {
        let angle = self
            .fire_column_radial_angles
            .get(slot)
            .copied()
            .unwrap_or(0)
            .wrapping_add(value);
        self.set_fire_column_radial_angle(slot, angle);
        angle
    }

    pub(super) fn set_fire_column_position(&mut self, slot: usize, x: u16, y: u16) {
        if let Some(position) = self.fire_column_x.get_mut(slot) {
            *position = x;
        }
        if let Some(position) = self.fire_column_y.get_mut(slot) {
            *position = y;
        }
        let radial_slot = slot + BOMBOS_FIRE_COLUMN_Y_LOW_RADIAL_OFFSET;
        if let Some(angle) = self.fire_column_radial_angles.get_mut(radial_slot) {
            *angle = y as u8;
        }
    }

    pub(super) fn set_blast_timer(&mut self, slot: usize, value: u8) {
        if let Some(timer) = self.blast_timers.get_mut(slot) {
            *timer = value;
        }
    }

    pub(super) fn tick_blast_timer(&mut self, slot: usize) -> u8 {
        let value = self
            .blast_timers
            .get(slot)
            .copied()
            .unwrap_or(0)
            .wrapping_sub(1);
        self.set_blast_timer(slot, value);
        value
    }

    pub(super) fn set_blast_phase(&mut self, slot: usize, value: u8) {
        if let Some(phase) = self.blast_phases.get_mut(slot) {
            *phase = value;
        }
    }

    pub(super) fn advance_blast_phase(&mut self, slot: usize) -> u8 {
        let value = self
            .blast_phases
            .get(slot)
            .copied()
            .unwrap_or(0)
            .wrapping_add(1);
        self.set_blast_phase(slot, value);
        value
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct BombosFireColumnState {
    pub(super) timer: u8,
    pub(super) phase: u8,
    pub(super) radial_angle: u8,
    pub(super) x: u16,
    pub(super) y: u16,
}

impl BombosFireColumnState {
    pub(crate) fn timer(&self) -> u8 {
        self.timer
    }

    pub(crate) fn phase(&self) -> u8 {
        self.phase
    }

    pub(crate) fn radial_angle(&self) -> u8 {
        self.radial_angle
    }

    pub(crate) fn x(&self) -> u16 {
        self.x
    }

    pub(crate) fn y(&self) -> u16 {
        self.y
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct BombosBlastState {
    pub(super) phase: u8,
    pub(super) timer: u8,
}

impl BombosBlastState {
    pub(crate) fn phase(&self) -> u8 {
        self.phase
    }

    pub(crate) fn timer(&self) -> u8 {
        self.timer
    }
}

// The $7F58xx ancilla scratch is C-aliased across mutually-exclusive effects and is
// no longer bulk-projected (see EffectsState::write_to_ram). Re-read from RAM before
// mutating so a setter composes with whichever effect wrote the window last.
adopting_bridge!(NativeBombosSpellBridgeMut, state: BombosSpellState);

impl<'a> NativeBombosSpellBridgeMut<'a> {
    forward_synced! {
        state;
        fn set_mode(value: u8);
        fn set_fire_column_radius(value: u8);
        fn grow_fire_column_radius(value: u8, limit: u8) -> u8;
        fn set_blast_release_locked(value: bool);
        fn set_blast_release_countdown(value: u8);
        fn tick_blast_release_countdown() -> u8;
        fn set_fire_column_seed_position(slot: usize, x: u16, y: u16);
        fn set_blast_position(slot: usize, x: u16, y: u16);
    }
}

pub(crate) struct NativeBombosFireColumnBridgeMut<'a> {
    pub(super) state: &'a mut BombosSpellState,
    pub(super) ram: &'a mut [u8],
    pub(super) slot: usize,
}

impl<'a> NativeBombosFireColumnBridgeMut<'a> {
    pub(crate) fn new(state: &'a mut BombosSpellState, ram: &'a mut [u8], slot: usize) -> Self {
        *state = BombosSpellState::load_from_ram(&*ram);
        // The $7F58xx ancilla scratch is C-aliased across mutually-exclusive effects and is
        // no longer bulk-projected (see EffectsState::write_to_ram). Re-read from RAM before
        // mutating so a setter composes with whichever effect wrote the window last.
        *state = BombosSpellState::load_from_ram(ram);
        Self { state, ram, slot }
    }

    pub(super) fn sync(&mut self) {
        self.state
            .write_to_ram(&mut crate::game_state::native::ram_target::DiffTarget::new(
                self.ram,
            ));
        self.debug_assert_matches_ram();
    }

    pub(super) fn debug_assert_matches_ram(&self) {
        debug_assert_eq!(*self.state, BombosSpellState::load_from_ram(self.ram));
    }

    pub(crate) fn set_timer(&mut self, value: u8) {
        self.state.set_fire_column_timer(self.slot, value);
        self.sync();
    }

    pub(crate) fn tick_timer(&mut self) -> u8 {
        let value = self.state.tick_fire_column_timer(self.slot);
        self.sync();
        value
    }

    pub(crate) fn set_phase(&mut self, value: u8) {
        self.state.set_fire_column_phase(self.slot, value);
        self.sync();
    }

    pub(crate) fn advance_phase(&mut self) -> u8 {
        let value = self.state.advance_fire_column_phase(self.slot);
        self.sync();
        value
    }

    pub(crate) fn add_radial_angle(&mut self, value: u8) -> u8 {
        let angle = self.state.add_fire_column_radial_angle(self.slot, value);
        self.sync();
        angle
    }

    pub(crate) fn set_radial_angle(&mut self, value: u8) {
        self.state.set_fire_column_radial_angle(self.slot, value);
        self.sync();
    }

    pub(crate) fn set_position(&mut self, x: u16, y: u16) {
        self.state.set_fire_column_position(self.slot, x, y);
        self.sync();
    }
}

pub(crate) struct NativeBombosBlastBridgeMut<'a> {
    pub(super) state: &'a mut BombosSpellState,
    pub(super) ram: &'a mut [u8],
    pub(super) slot: usize,
}

impl<'a> NativeBombosBlastBridgeMut<'a> {
    pub(crate) fn new(state: &'a mut BombosSpellState, ram: &'a mut [u8], slot: usize) -> Self {
        *state = BombosSpellState::load_from_ram(&*ram);
        // The $7F58xx ancilla scratch is C-aliased across mutually-exclusive effects and is
        // no longer bulk-projected (see EffectsState::write_to_ram). Re-read from RAM before
        // mutating so a setter composes with whichever effect wrote the window last.
        *state = BombosSpellState::load_from_ram(ram);
        Self { state, ram, slot }
    }

    pub(super) fn sync(&mut self) {
        self.state
            .write_to_ram(&mut crate::game_state::native::ram_target::DiffTarget::new(
                self.ram,
            ));
        self.debug_assert_matches_ram();
    }

    pub(super) fn debug_assert_matches_ram(&self) {
        debug_assert_eq!(*self.state, BombosSpellState::load_from_ram(self.ram));
    }

    pub(crate) fn set_phase(&mut self, value: u8) {
        self.state.set_blast_phase(self.slot, value);
        self.sync();
    }

    pub(crate) fn advance_phase(&mut self) -> u8 {
        let value = self.state.advance_blast_phase(self.slot);
        self.sync();
        value
    }

    pub(crate) fn set_timer(&mut self, value: u8) {
        self.state.set_blast_timer(self.slot, value);
        self.sync();
    }

    pub(crate) fn tick_timer(&mut self) -> u8 {
        let value = self.state.tick_blast_timer(self.slot);
        self.sync();
        value
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct HappinessPondRupeesState {
    pub(super) active: [u8; HAPPINESS_POND_RUPEE_SLOTS],
    pub(super) y_low: [u8; HAPPINESS_POND_RUPEE_SLOTS],
    pub(super) y_high: [u8; HAPPINESS_POND_RUPEE_SLOTS],
    pub(super) x_low: [u8; HAPPINESS_POND_RUPEE_SLOTS],
    pub(super) x_high: [u8; HAPPINESS_POND_RUPEE_SLOTS],
    pub(super) z: [u8; HAPPINESS_POND_RUPEE_SLOTS],
    pub(super) y_velocity: [u8; HAPPINESS_POND_RUPEE_SLOTS],
    pub(super) x_velocity: [u8; HAPPINESS_POND_RUPEE_SLOTS],
    pub(super) z_velocity: [u8; HAPPINESS_POND_RUPEE_SLOTS],
    pub(super) y_subpixel: [u8; HAPPINESS_POND_RUPEE_SLOTS],
    pub(super) x_subpixel: [u8; HAPPINESS_POND_RUPEE_SLOTS],
    pub(super) z_subpixel: [u8; HAPPINESS_POND_RUPEE_SLOTS],
    pub(super) item_to_link: [u8; HAPPINESS_POND_RUPEE_SLOTS],
    pub(super) timer: [u8; HAPPINESS_POND_RUPEE_SLOTS],
    pub(super) step: [u8; HAPPINESS_POND_RUPEE_SLOTS],
}

impl HappinessPondRupeesState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut state = Self::default();
        for slot in 0..HAPPINESS_POND_RUPEE_SLOTS {
            state.active[slot] = ram.get(HAPPINESS_POND_ACTIVE + slot).copied().unwrap_or(0);
            state.y_low[slot] = ram.get(HAPPINESS_POND_Y_LO + slot).copied().unwrap_or(0);
            state.y_high[slot] = ram.get(HAPPINESS_POND_Y_HI + slot).copied().unwrap_or(0);
            state.x_low[slot] = ram.get(HAPPINESS_POND_X_LO + slot).copied().unwrap_or(0);
            state.x_high[slot] = ram.get(HAPPINESS_POND_X_HI + slot).copied().unwrap_or(0);
            state.z[slot] = ram.get(HAPPINESS_POND_Z + slot).copied().unwrap_or(0);
            state.y_velocity[slot] = ram.get(HAPPINESS_POND_Y_VEL + slot).copied().unwrap_or(0);
            state.x_velocity[slot] = ram.get(HAPPINESS_POND_X_VEL + slot).copied().unwrap_or(0);
            state.z_velocity[slot] = ram.get(HAPPINESS_POND_Z_VEL + slot).copied().unwrap_or(0);
            state.y_subpixel[slot] = ram
                .get(HAPPINESS_POND_Y_SUBPIXEL + slot)
                .copied()
                .unwrap_or(0);
            state.x_subpixel[slot] = ram
                .get(HAPPINESS_POND_X_SUBPIXEL + slot)
                .copied()
                .unwrap_or(0);
            state.z_subpixel[slot] = ram
                .get(HAPPINESS_POND_Z_SUBPIXEL + slot)
                .copied()
                .unwrap_or(0);
            state.item_to_link[slot] = ram
                .get(HAPPINESS_POND_ITEM_TO_LINK + slot)
                .copied()
                .unwrap_or(0);
            state.timer[slot] = ram.get(HAPPINESS_POND_TIMER + slot).copied().unwrap_or(0);
            state.step[slot] = ram.get(HAPPINESS_POND_STEP + slot).copied().unwrap_or(0);
        }
        state
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_range(
            HAPPINESS_POND_ACTIVE..(HAPPINESS_POND_RUPEE_SLOTS + HAPPINESS_POND_ACTIVE),
            &self.active[..HAPPINESS_POND_RUPEE_SLOTS],
        );
        ram.write_range(
            HAPPINESS_POND_Y_LO..(HAPPINESS_POND_RUPEE_SLOTS + HAPPINESS_POND_Y_LO),
            &self.y_low[..HAPPINESS_POND_RUPEE_SLOTS],
        );
        ram.write_range(
            HAPPINESS_POND_Y_HI..(HAPPINESS_POND_RUPEE_SLOTS + HAPPINESS_POND_Y_HI),
            &self.y_high[..HAPPINESS_POND_RUPEE_SLOTS],
        );
        ram.write_range(
            HAPPINESS_POND_X_LO..(HAPPINESS_POND_RUPEE_SLOTS + HAPPINESS_POND_X_LO),
            &self.x_low[..HAPPINESS_POND_RUPEE_SLOTS],
        );
        ram.write_range(
            HAPPINESS_POND_X_HI..(HAPPINESS_POND_RUPEE_SLOTS + HAPPINESS_POND_X_HI),
            &self.x_high[..HAPPINESS_POND_RUPEE_SLOTS],
        );
        ram.write_range(
            HAPPINESS_POND_Z..(HAPPINESS_POND_RUPEE_SLOTS + HAPPINESS_POND_Z),
            &self.z[..HAPPINESS_POND_RUPEE_SLOTS],
        );
        ram.write_range(
            HAPPINESS_POND_Y_VEL..(HAPPINESS_POND_RUPEE_SLOTS + HAPPINESS_POND_Y_VEL),
            &self.y_velocity[..HAPPINESS_POND_RUPEE_SLOTS],
        );
        ram.write_range(
            HAPPINESS_POND_X_VEL..(HAPPINESS_POND_RUPEE_SLOTS + HAPPINESS_POND_X_VEL),
            &self.x_velocity[..HAPPINESS_POND_RUPEE_SLOTS],
        );
        ram.write_range(
            HAPPINESS_POND_Z_VEL..(HAPPINESS_POND_RUPEE_SLOTS + HAPPINESS_POND_Z_VEL),
            &self.z_velocity[..HAPPINESS_POND_RUPEE_SLOTS],
        );
        ram.write_range(
            HAPPINESS_POND_Y_SUBPIXEL..(HAPPINESS_POND_RUPEE_SLOTS + HAPPINESS_POND_Y_SUBPIXEL),
            &self.y_subpixel[..HAPPINESS_POND_RUPEE_SLOTS],
        );
        ram.write_range(
            HAPPINESS_POND_X_SUBPIXEL..(HAPPINESS_POND_RUPEE_SLOTS + HAPPINESS_POND_X_SUBPIXEL),
            &self.x_subpixel[..HAPPINESS_POND_RUPEE_SLOTS],
        );
        ram.write_range(
            HAPPINESS_POND_Z_SUBPIXEL..(HAPPINESS_POND_RUPEE_SLOTS + HAPPINESS_POND_Z_SUBPIXEL),
            &self.z_subpixel[..HAPPINESS_POND_RUPEE_SLOTS],
        );
        ram.write_range(
            HAPPINESS_POND_ITEM_TO_LINK..(HAPPINESS_POND_RUPEE_SLOTS + HAPPINESS_POND_ITEM_TO_LINK),
            &self.item_to_link[..HAPPINESS_POND_RUPEE_SLOTS],
        );
        ram.write_range(
            HAPPINESS_POND_TIMER..(HAPPINESS_POND_RUPEE_SLOTS + HAPPINESS_POND_TIMER),
            &self.timer[..HAPPINESS_POND_RUPEE_SLOTS],
        );
        ram.write_range(
            HAPPINESS_POND_STEP..(HAPPINESS_POND_RUPEE_SLOTS + HAPPINESS_POND_STEP),
            &self.step[..HAPPINESS_POND_RUPEE_SLOTS],
        );
    }

    pub(crate) fn rupee(&self, slot: usize) -> HappinessPondRupeeSlotState {
        HappinessPondRupeeSlotState {
            active: self.active.get(slot).copied().unwrap_or(0),
            snapshot: self.snapshot(slot),
        }
    }

    pub(super) fn clear(&mut self, slot: usize) {
        if let Some(active) = self.active.get_mut(slot) {
            *active = 0;
        }
    }

    pub(super) fn initialize(
        &mut self,
        slot: usize,
        x: u16,
        y: u16,
        x_velocity: u8,
        y_velocity: u8,
        z_velocity: u8,
    ) {
        if slot >= HAPPINESS_POND_RUPEE_SLOTS {
            return;
        }
        self.active[slot] = 1;
        self.z_velocity[slot] = z_velocity;
        self.y_velocity[slot] = y_velocity;
        self.x_velocity[slot] = x_velocity;
        self.z[slot] = 0;
        self.step[slot] = 0;
        self.timer[slot] = 16;
        self.item_to_link[slot] = 53;
        self.x_low[slot] = x as u8;
        self.x_high[slot] = (x >> 8) as u8;
        self.y_low[slot] = y as u8;
        self.y_high[slot] = (y >> 8) as u8;
    }

    pub(super) fn store_snapshot(&mut self, slot: usize, state: HappinessPondRupeeSnapshot) {
        if slot >= HAPPINESS_POND_RUPEE_SLOTS {
            return;
        }
        self.y_low[slot] = state.y_low;
        self.y_high[slot] = state.y_high;
        self.x_low[slot] = state.x_low;
        self.x_high[slot] = state.x_high;
        self.z[slot] = state.z;
        self.y_velocity[slot] = state.y_velocity;
        self.x_velocity[slot] = state.x_velocity;
        self.z_velocity[slot] = state.z_velocity;
        self.y_subpixel[slot] = state.y_subpixel;
        self.x_subpixel[slot] = state.x_subpixel;
        self.z_subpixel[slot] = state.z_subpixel;
        self.item_to_link[slot] = state.item_to_link;
        self.timer[slot] = state.timer;
        self.step[slot] = state.step;
    }

    pub(super) fn snapshot(&self, slot: usize) -> HappinessPondRupeeSnapshot {
        HappinessPondRupeeSnapshot {
            y_low: self.y_low.get(slot).copied().unwrap_or(0),
            y_high: self.y_high.get(slot).copied().unwrap_or(0),
            x_low: self.x_low.get(slot).copied().unwrap_or(0),
            x_high: self.x_high.get(slot).copied().unwrap_or(0),
            z: self.z.get(slot).copied().unwrap_or(0),
            y_velocity: self.y_velocity.get(slot).copied().unwrap_or(0),
            x_velocity: self.x_velocity.get(slot).copied().unwrap_or(0),
            z_velocity: self.z_velocity.get(slot).copied().unwrap_or(0),
            y_subpixel: self.y_subpixel.get(slot).copied().unwrap_or(0),
            x_subpixel: self.x_subpixel.get(slot).copied().unwrap_or(0),
            z_subpixel: self.z_subpixel.get(slot).copied().unwrap_or(0),
            item_to_link: self.item_to_link.get(slot).copied().unwrap_or(0),
            timer: self.timer.get(slot).copied().unwrap_or(0).saturating_sub(1),
            step: self.step.get(slot).copied().unwrap_or(0),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct HappinessPondRupeeSlotState {
    pub(super) active: u8,
    pub(super) snapshot: HappinessPondRupeeSnapshot,
}

impl HappinessPondRupeeSlotState {
    pub(crate) fn is_active(&self) -> bool {
        self.active != 0
    }

    pub(crate) fn step(&self) -> u8 {
        self.snapshot.step
    }

    pub(crate) fn snapshot(&self) -> HappinessPondRupeeSnapshot {
        self.snapshot
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct HappinessPondRupeeSnapshot {
    pub(crate) y_low: u8,
    pub(crate) y_high: u8,
    pub(crate) x_low: u8,
    pub(crate) x_high: u8,
    pub(crate) z: u8,
    pub(crate) y_velocity: u8,
    pub(crate) x_velocity: u8,
    pub(crate) z_velocity: u8,
    pub(crate) y_subpixel: u8,
    pub(crate) x_subpixel: u8,
    pub(crate) z_subpixel: u8,
    pub(crate) item_to_link: u8,
    pub(crate) timer: u8,
    pub(crate) step: u8,
}

pub(crate) struct NativeHappinessPondRupeeBridgeMut<'a> {
    pub(super) state: &'a mut HappinessPondRupeesState,
    pub(super) ram: &'a mut [u8],
    pub(super) slot: usize,
}

impl<'a> NativeHappinessPondRupeeBridgeMut<'a> {
    pub(crate) fn new(
        state: &'a mut HappinessPondRupeesState,
        ram: &'a mut [u8],
        slot: usize,
    ) -> Self {
        *state = HappinessPondRupeesState::load_from_ram(&*ram);
        // The $7F58xx ancilla scratch is C-aliased across mutually-exclusive effects and is
        // no longer bulk-projected (see EffectsState::write_to_ram). Re-read from RAM before
        // mutating so a setter composes with whichever effect wrote the window last.
        *state = HappinessPondRupeesState::load_from_ram(ram);
        Self { state, ram, slot }
    }

    pub(super) fn sync(&mut self) {
        self.state
            .write_to_ram(&mut crate::game_state::native::ram_target::DiffTarget::new(
                self.ram,
            ));
        self.debug_assert_matches_ram();
    }

    pub(super) fn debug_assert_matches_ram(&self) {
        debug_assert_eq!(
            *self.state,
            HappinessPondRupeesState::load_from_ram(self.ram)
        );
    }

    pub(crate) fn clear(&mut self) {
        self.state.clear(self.slot);
        self.sync();
    }

    pub(crate) fn initialize(
        &mut self,
        x: u16,
        y: u16,
        x_velocity: u8,
        y_velocity: u8,
        z_velocity: u8,
    ) {
        self.state
            .initialize(self.slot, x, y, x_velocity, y_velocity, z_velocity);
        self.sync();
    }

    pub(crate) fn store_snapshot(&mut self, state: HappinessPondRupeeSnapshot) {
        self.state.store_snapshot(self.slot, state);
        self.sync();
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct WeatherVaneDebrisState {
    pub(super) y: [u16; WEATHER_VANE_DEBRIS_SLOTS],
    pub(super) x: [u16; WEATHER_VANE_DEBRIS_SLOTS],
    pub(super) z: [u8; WEATHER_VANE_DEBRIS_SLOTS],
    pub(super) y_velocity: [u8; WEATHER_VANE_DEBRIS_SLOTS],
    pub(super) x_velocity: [u8; WEATHER_VANE_DEBRIS_SLOTS],
    pub(super) z_velocity: [u8; WEATHER_VANE_DEBRIS_SLOTS],
    pub(super) animation_timer: [u8; WEATHER_VANE_DEBRIS_SLOTS],
    pub(super) draw_state: [u8; WEATHER_VANE_DEBRIS_SLOTS],
}

impl WeatherVaneDebrisState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut state = Self::default();
        for slot in 0..WEATHER_VANE_DEBRIS_SLOTS {
            state.y[slot] = read_split_u16(ram, WEATHERVANE_Y_LO, WEATHERVANE_Y_HI, slot);
            state.x[slot] = read_split_u16(ram, WEATHERVANE_X_LO, WEATHERVANE_X_HI, slot);
            state.z[slot] = ram.get(WEATHERVANE_Z + slot).copied().unwrap_or(0);
            state.y_velocity[slot] = ram.get(WEATHERVANE_Y_VELOCITY + slot).copied().unwrap_or(0);
            state.x_velocity[slot] = ram.get(WEATHERVANE_X_VELOCITY + slot).copied().unwrap_or(0);
            state.z_velocity[slot] = ram.get(WEATHERVANE_Z_VELOCITY + slot).copied().unwrap_or(0);
            state.animation_timer[slot] =
                ram.get(WEATHERVANE_ANIM_TIMER + slot).copied().unwrap_or(0);
            state.draw_state[slot] = ram.get(WEATHERVANE_DRAW_STATE + slot).copied().unwrap_or(0);
        }
        state
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        for slot in 0..WEATHER_VANE_DEBRIS_SLOTS {
            write_split_u16(ram, WEATHERVANE_Y_LO, WEATHERVANE_Y_HI, slot, self.y[slot]);
            write_split_u16(ram, WEATHERVANE_X_LO, WEATHERVANE_X_HI, slot, self.x[slot]);
            ram.write_byte(WEATHERVANE_Z + slot, self.z[slot]);
            ram.write_byte(WEATHERVANE_Y_VELOCITY + slot, self.y_velocity[slot]);
            ram.write_byte(WEATHERVANE_X_VELOCITY + slot, self.x_velocity[slot]);
            ram.write_byte(WEATHERVANE_Z_VELOCITY + slot, self.z_velocity[slot]);
            ram.write_byte(WEATHERVANE_ANIM_TIMER + slot, self.animation_timer[slot]);
            ram.write_byte(WEATHERVANE_DRAW_STATE + slot, self.draw_state[slot]);
        }
    }

    pub(crate) fn debris(&self, slot: usize) -> WeatherVaneDebrisSlotState {
        WeatherVaneDebrisSlotState {
            snapshot: self.snapshot(slot),
        }
    }

    pub(super) fn initialize(
        &mut self,
        slot: usize,
        x: u16,
        y: u16,
        x_velocity: u8,
        y_velocity: u8,
        z_velocity: u8,
        z: u8,
        draw_state: u8,
    ) {
        if slot >= WEATHER_VANE_DEBRIS_SLOTS {
            return;
        }
        self.y_velocity[slot] = y_velocity;
        self.x_velocity[slot] = x_velocity;
        self.z_velocity[slot] = z_velocity;
        self.y[slot] = y;
        self.x[slot] = x;
        self.z[slot] = z;
        self.animation_timer[slot] = 1;
        self.draw_state[slot] = draw_state;
    }

    pub(super) fn tick_animation(&mut self, slot: usize) -> u8 {
        if slot >= WEATHER_VANE_DEBRIS_SLOTS {
            return 0;
        }
        let timer = self.animation_timer[slot].wrapping_sub(1);
        self.animation_timer[slot] = timer;
        if (timer as i8).is_negative() {
            self.animation_timer[slot] = 1;
            self.draw_state[slot] ^= 1;
        }
        self.draw_state[slot]
    }

    pub(super) fn tick_z_velocity(&mut self, slot: usize) -> u8 {
        if slot >= WEATHER_VANE_DEBRIS_SLOTS {
            return 0;
        }
        self.z_velocity[slot] = self.z_velocity[slot].wrapping_sub(1);
        self.z_velocity[slot]
    }

    pub(super) fn mark_finished_if_landed(&mut self, slot: usize, z: u8) {
        if slot < WEATHER_VANE_DEBRIS_SLOTS && z >= 0xf0 {
            self.draw_state[slot] = 0xff;
        }
    }

    pub(super) fn save_position(&mut self, slot: usize, x: u16, y: u16, z: u8) {
        if slot >= WEATHER_VANE_DEBRIS_SLOTS {
            return;
        }
        self.y[slot] = y;
        self.x[slot] = x;
        self.z[slot] = z;
    }

    pub(super) fn snapshot(&self, slot: usize) -> WeatherVaneDebrisSnapshot {
        WeatherVaneDebrisSnapshot {
            y: self.y.get(slot).copied().unwrap_or(0),
            x: self.x.get(slot).copied().unwrap_or(0),
            z: self.z.get(slot).copied().unwrap_or(0),
            y_velocity: self.y_velocity.get(slot).copied().unwrap_or(0),
            x_velocity: self.x_velocity.get(slot).copied().unwrap_or(0),
            z_velocity: self.z_velocity.get(slot).copied().unwrap_or(0),
            draw_state: self.draw_state.get(slot).copied().unwrap_or(0),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct WeatherVaneDebrisSlotState {
    pub(super) snapshot: WeatherVaneDebrisSnapshot,
}

impl WeatherVaneDebrisSlotState {
    pub(crate) fn is_finished(&self) -> bool {
        self.snapshot.draw_state == 0xff
    }

    pub(crate) fn snapshot(&self) -> WeatherVaneDebrisSnapshot {
        self.snapshot
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct WeatherVaneDebrisSnapshot {
    pub(crate) y: u16,
    pub(crate) x: u16,
    pub(crate) z: u8,
    pub(crate) y_velocity: u8,
    pub(crate) x_velocity: u8,
    pub(crate) z_velocity: u8,
    pub(crate) draw_state: u8,
}

pub(crate) struct NativeWeatherVaneDebrisBridgeMut<'a> {
    pub(super) state: &'a mut WeatherVaneDebrisState,
    pub(super) ram: &'a mut [u8],
    pub(super) slot: usize,
}

impl<'a> NativeWeatherVaneDebrisBridgeMut<'a> {
    pub(crate) fn new(
        state: &'a mut WeatherVaneDebrisState,
        ram: &'a mut [u8],
        slot: usize,
    ) -> Self {
        *state = WeatherVaneDebrisState::load_from_ram(&*ram);
        // The $7F58xx ancilla scratch is C-aliased across mutually-exclusive effects and is
        // no longer bulk-projected (see EffectsState::write_to_ram). Re-read from RAM before
        // mutating so a setter composes with whichever effect wrote the window last.
        *state = WeatherVaneDebrisState::load_from_ram(ram);
        Self { state, ram, slot }
    }

    pub(super) fn sync(&mut self) {
        self.state
            .write_to_ram(&mut crate::game_state::native::ram_target::DiffTarget::new(
                self.ram,
            ));
        self.debug_assert_matches_ram();
    }

    pub(super) fn debug_assert_matches_ram(&self) {
        debug_assert_eq!(*self.state, WeatherVaneDebrisState::load_from_ram(self.ram));
    }

    pub(crate) fn initialize(
        &mut self,
        x: u16,
        y: u16,
        x_velocity: u8,
        y_velocity: u8,
        z_velocity: u8,
        z: u8,
        draw_state: u8,
    ) {
        self.state.initialize(
            self.slot, x, y, x_velocity, y_velocity, z_velocity, z, draw_state,
        );
        self.sync();
    }

    pub(crate) fn tick_animation(&mut self) -> u8 {
        let draw_state = self.state.tick_animation(self.slot);
        self.sync();
        draw_state
    }

    pub(crate) fn tick_z_velocity(&mut self) -> u8 {
        let z_velocity = self.state.tick_z_velocity(self.slot);
        self.sync();
        z_velocity
    }

    pub(crate) fn mark_finished_if_landed(&mut self, z: u8) {
        self.state.mark_finished_if_landed(self.slot, z);
        self.sync();
    }

    pub(crate) fn save_position(&mut self, x: u16, y: u16, z: u8) {
        self.state.save_position(self.slot, x, y, z);
        self.sync();
    }
}

