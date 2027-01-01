use super::sprites::AncillaSlotsState;
use crate::game_state::constants::{
    BEAMOS_LASER_HISTORY_X_HI, BEAMOS_LASER_HISTORY_X_LO, BEAMOS_LASER_HISTORY_Y_HI,
    BEAMOS_LASER_HISTORY_Y_LO, BLAST_WALL_CENTER_X, BLAST_WALL_CENTER_Y, BLAST_WALL_DIRECTION,
    BLAST_WALL_ENTRY_STATE, BLAST_WALL_EXPLOSION_PHASE, BLAST_WALL_EXPLOSION_TIMER,
    BLAST_WALL_FIREBALL_TIMER, BLAST_WALL_FRAGMENT_X, BLAST_WALL_FRAGMENT_Y,
    BLAST_WALL_SECONDARY_STATE, BOMBOS_BLAST_PHASE, BOMBOS_BLAST_RELEASE_COUNTDOWN,
    BOMBOS_BLAST_RELEASE_LOCKED, BOMBOS_BLAST_TIMER, BOMBOS_BLAST_X, BOMBOS_BLAST_Y,
    BOMBOS_FIRE_COLUMN_PHASE, BOMBOS_FIRE_COLUMN_RADIAL_ANGLE, BOMBOS_FIRE_COLUMN_RADIUS,
    BOMBOS_FIRE_COLUMN_SEED_X, BOMBOS_FIRE_COLUMN_SEED_Y, BOMBOS_FIRE_COLUMN_TIMER,
    BOMBOS_FIRE_COLUMN_X_HI, BOMBOS_FIRE_COLUMN_X_LO, BOMBOS_FIRE_COLUMN_Y_HI,
    BOMBOS_FIRE_COLUMN_Y_LO, BOMBOS_MODE, DIGGING_GAME_PRIZE_ATTEMPTS, DIGGING_GAME_PRIZE_SPAWNED,
    DOOR_DEBRIS_DIRECTION, DOOR_DEBRIS_X, DOOR_DEBRIS_Y, EFFECT_ANGLE_WORK, HAPPINESS_POND_ACTIVE,
    HAPPINESS_POND_ITEM_TO_LINK, HAPPINESS_POND_STEP, HAPPINESS_POND_TIMER, HAPPINESS_POND_X_HI,
    HAPPINESS_POND_X_LO, HAPPINESS_POND_X_SUBPIXEL, HAPPINESS_POND_X_VEL, HAPPINESS_POND_Y_HI,
    HAPPINESS_POND_Y_LO, HAPPINESS_POND_Y_SUBPIXEL, HAPPINESS_POND_Y_VEL, HAPPINESS_POND_Z,
    HAPPINESS_POND_Z_SUBPIXEL, HAPPINESS_POND_Z_VEL, MOLDORM_HISTORY_X_HI, MOLDORM_HISTORY_X_LO,
    MOLDORM_HISTORY_Y_HI, MOLDORM_HISTORY_Y_LO, QUAKE_ACTIVE_BOLT_LIMIT, QUAKE_BOLT_PHASE,
    QUAKE_BOLT_TIMER, QUAKE_ORIGIN_X, QUAKE_ORIGIN_Y, QUAKE_PENDING_STEP, QUAKE_SCREEN_SHAKE_Y,
    SKULL_WOODS_FIRE_INNER_X, SKULL_WOODS_FIRE_INNER_Y, SKULL_WOODS_FIRE_OUTER_X,
    SKULL_WOODS_FIRE_OUTER_Y, SKULL_WOODS_FIRE_STARTED, SWAMOLA_HISTORY_X_HI, SWAMOLA_HISTORY_X_LO,
    SWAMOLA_HISTORY_Y_HI, SWAMOLA_HISTORY_Y_LO, SWAMOLA_TARGET_X_HI, SWAMOLA_TARGET_X_LO,
    SWAMOLA_TARGET_Y_HI, SWAMOLA_TARGET_Y_LO, TOWER_SEAL_BASE_SPARKLE_X_HI,
    TOWER_SEAL_BASE_SPARKLE_X_LO, TOWER_SEAL_BASE_SPARKLE_Y_HI, TOWER_SEAL_BASE_SPARKLE_Y_LO,
    TOWER_SEAL_CENTER_X, TOWER_SEAL_CENTER_Y, TOWER_SEAL_ORBIT_ANGLE, TOWER_SEAL_RING_RADIUS,
    TOWER_SEAL_SPARKLE_PHASE, TOWER_SEAL_SPARKLE_TIMER, TOWER_SEAL_SPARKLE_X_HI,
    TOWER_SEAL_SPARKLE_X_LO, TOWER_SEAL_SPARKLE_Y_HI, TOWER_SEAL_SPARKLE_Y_LO,
    TOWER_SEAL_WAIT_COUNTDOWN, WEATHERVANE_ANIM_TIMER, WEATHERVANE_DRAW_STATE, WEATHERVANE_X_HI,
    WEATHERVANE_X_LO, WEATHERVANE_X_VELOCITY, WEATHERVANE_Y_HI, WEATHERVANE_Y_LO,
    WEATHERVANE_Y_VELOCITY, WEATHERVANE_Z, WEATHERVANE_Z_VELOCITY,
};
use crate::game_state::native::ram_target::RamTarget;
use crate::types::{read_le_u16, write_le_u16};

const DOOR_DEBRIS_BANK_LEN: usize = 10;
const BOMBOS_FIRE_COLUMN_SLOTS: usize = 16;
const BOMBOS_FIRE_COLUMN_SEED_SLOTS: usize = 4;
const BOMBOS_FIRE_COLUMN_Y_LOW_RADIAL_OFFSET: usize =
    BOMBOS_FIRE_COLUMN_Y_LO - BOMBOS_FIRE_COLUMN_RADIAL_ANGLE;
const BOMBOS_BLAST_SLOTS: usize = 16;
const QUAKE_BOLT_SLOTS: usize = 5;
const TOWER_SEAL_ORBIT_SLOTS: usize = 8;
const TOWER_SEAL_SPARKLE_SLOTS: usize = 24;
const HAPPINESS_POND_RUPEE_SLOTS: usize = 10;
const WEATHER_VANE_DEBRIS_SLOTS: usize = 12;
const MOLDORM_HISTORY_SLOTS: usize = 128;
const SWAMOLA_TARGET_SLOTS: usize = 6;
const SWAMOLA_HISTORY_SLOTS: usize = 192;
const BEAMOS_LASER_HISTORY_SLOTS: usize = 128;
const LANMOLA_SEGMENT_MOTION_SLOTS: usize = 192;
const ENTRANCE_EFFECT_PHASE_SLOTS: usize = 8;
const ENTRANCE_EFFECT_POSITION_SLOTS: usize = 8;
const BLAST_WALL_FIREBALL_SLOTS: usize = 16;

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct EffectState {
    pub(crate) angle_scratch: EffectAngleScratchState,
    pub(crate) quake_spell: QuakeSpellState,
    pub(crate) quake_bolts: QuakeBoltState,
    pub(crate) bombos_spell: BombosSpellState,
    pub(crate) tower_seal: TowerSealState,
    pub(crate) happiness_pond_rupees: HappinessPondRupeesState,
    pub(crate) weather_vane_debris: WeatherVaneDebrisState,
    pub(crate) sprite_histories: SpriteHistoryScratchState,
    pub(crate) entrance_effects: EntranceEffectState,
    pub(crate) digging_game_prize: DiggingGamePrizeState,
}

impl EffectState {
    wram_fields! {
        ram;
        native {
            digging_game_prize: DiggingGamePrizeState::load_from_ram(ram),
        }
        mirrors {
            angle_scratch: EffectAngleScratchState::load_from_ram(ram),
            quake_spell: QuakeSpellState::load_from_ram(ram),
            quake_bolts: QuakeBoltState::load_from_ram(ram),
            bombos_spell: BombosSpellState::load_from_ram(ram),
            tower_seal: TowerSealState::load_from_ram(ram),
            happiness_pond_rupees: HappinessPondRupeesState::load_from_ram(ram),
            weather_vane_debris: WeatherVaneDebrisState::load_from_ram(ram),
            sprite_histories: SpriteHistoryScratchState::load_from_ram(ram),
            entrance_effects: EntranceEffectState::load_from_ram(ram),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        // NOTE: the $7F58xx ancilla scratch states (angle_scratch, quake_spell, quake_bolts,
        // bombos_spell, tower_seal, happiness_pond_rupees, weather_vane_debris, and
        // sprites.ether_orbit) are intentionally NOT bulk-projected here. C aliases that
        // window across mutually-exclusive effects — swordbeam_arr / ether_arr1 / quake_arr1
        // / bombos_arr1 / breaktowerseal_var3 / weathervane_arr3 / happiness_pond_y_vel all
        // name 0x15800 — and never re-stamps it: whichever effect is running owns it and the
        // rest lie dormant. Projecting all of them every frame made it last-writer-wins, and
        // ZELDA3_ASSERT_SCRATCH_CONFLICTS caught the real clobber: during a spin attack
        // (ancilla 0x2b, which drives swordbeam_arr) a stale quake_bolts re-stamped 0x15800
        // over the live sparkle angle. Each bridge is write-through and re-reads RAM before
        // mutating (see the reload in every NativeEffect*BridgeMut::new).
        // Sprite-history scratch banks overlap entrance/digging effect scratch banks.
        // Project them explicitly through SpriteHistoryScratchState when that domain is active.
        self.entrance_effects.write_to_ram(ram);
        // digging_game_prize shares the 0x1fe00 window -- write-through, not projected.
    }
}

#[path = "effects/spells_and_debris.rs"]
mod spells_and_debris;
pub(crate) use spells_and_debris::*;

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct SpriteHistoryScratchState {
    moldorm_x: Vec<u16>,
    moldorm_y: Vec<u16>,
    swamola_target_x: Vec<u16>,
    swamola_target_y: Vec<u16>,
    swamola_history_x: Vec<u16>,
    swamola_history_y: Vec<u16>,
    beamos_laser_x: Vec<u16>,
    beamos_laser_y: Vec<u16>,
    lanmola_z_offsets: Vec<u8>,
    lanmola_directions: Vec<u8>,
}

impl SpriteHistoryScratchState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            moldorm_x: read_split_word_bank(
                ram,
                MOLDORM_HISTORY_X_LO,
                MOLDORM_HISTORY_X_HI,
                MOLDORM_HISTORY_SLOTS,
            ),
            moldorm_y: read_split_word_bank(
                ram,
                MOLDORM_HISTORY_Y_LO,
                MOLDORM_HISTORY_Y_HI,
                MOLDORM_HISTORY_SLOTS,
            ),
            swamola_target_x: read_split_word_bank(
                ram,
                SWAMOLA_TARGET_X_LO,
                SWAMOLA_TARGET_X_HI,
                SWAMOLA_TARGET_SLOTS,
            ),
            swamola_target_y: read_split_word_bank(
                ram,
                SWAMOLA_TARGET_Y_LO,
                SWAMOLA_TARGET_Y_HI,
                SWAMOLA_TARGET_SLOTS,
            ),
            swamola_history_x: read_split_word_bank(
                ram,
                SWAMOLA_HISTORY_X_LO,
                SWAMOLA_HISTORY_X_HI,
                SWAMOLA_HISTORY_SLOTS,
            ),
            swamola_history_y: read_split_word_bank(
                ram,
                SWAMOLA_HISTORY_Y_LO,
                SWAMOLA_HISTORY_Y_HI,
                SWAMOLA_HISTORY_SLOTS,
            ),
            beamos_laser_x: read_split_word_bank(
                ram,
                BEAMOS_LASER_HISTORY_X_LO,
                BEAMOS_LASER_HISTORY_X_HI,
                BEAMOS_LASER_HISTORY_SLOTS,
            ),
            beamos_laser_y: read_split_word_bank(
                ram,
                BEAMOS_LASER_HISTORY_Y_LO,
                BEAMOS_LASER_HISTORY_Y_HI,
                BEAMOS_LASER_HISTORY_SLOTS,
            ),
            lanmola_z_offsets: read_byte_bank(
                ram,
                BEAMOS_LASER_HISTORY_X_HI,
                LANMOLA_SEGMENT_MOTION_SLOTS,
            ),
            lanmola_directions: read_byte_bank(
                ram,
                BEAMOS_LASER_HISTORY_Y_HI,
                LANMOLA_SEGMENT_MOTION_SLOTS,
            ),
        }
    }

    pub(crate) fn moldorm_history(&self, slot: usize) -> HistoryPositionState {
        history_position(&self.moldorm_x, &self.moldorm_y, slot)
    }

    pub(crate) fn swamola_target(&self, slot: usize) -> HistoryPositionState {
        history_position(&self.swamola_target_x, &self.swamola_target_y, slot)
    }

    pub(crate) fn swamola_history(&self, slot: usize) -> HistoryPositionState {
        history_position(&self.swamola_history_x, &self.swamola_history_y, slot)
    }

    pub(crate) fn beamos_laser_history(&self, slot: usize) -> HistoryPositionState {
        history_position(&self.beamos_laser_x, &self.beamos_laser_y, slot)
    }

    pub(crate) fn lanmola_segment_motion(&self, slot: usize) -> LanmolaSegmentMotionState {
        LanmolaSegmentMotionState {
            z_offset: self.lanmola_z_offsets.get(slot).copied().unwrap_or(0),
            direction: self.lanmola_directions.get(slot).copied().unwrap_or(0),
        }
    }

    fn set_moldorm_position(&mut self, slot: usize, x: u16, y: u16) {
        set_history_position(&mut self.moldorm_x, &mut self.moldorm_y, slot, x, y);
    }

    fn set_moldorm_low_position(&mut self, slot: usize, x_low: u8, y_low: u8) {
        set_history_low_position(&mut self.moldorm_x, &mut self.moldorm_y, slot, x_low, y_low);
    }

    fn set_swamola_target_position(&mut self, slot: usize, x: u16, y: u16) {
        set_history_position(
            &mut self.swamola_target_x,
            &mut self.swamola_target_y,
            slot,
            x,
            y,
        );
    }

    fn set_swamola_target_x_low(&mut self, slot: usize, value: u8) {
        set_word_low_byte(&mut self.swamola_target_x, slot, value);
    }

    fn set_swamola_target_y_low(&mut self, slot: usize, value: u8) {
        set_word_low_byte(&mut self.swamola_target_y, slot, value);
    }

    fn set_swamola_history_position(&mut self, slot: usize, x: u16, y: u16) {
        set_history_position(
            &mut self.swamola_history_x,
            &mut self.swamola_history_y,
            slot,
            x,
            y,
        );
    }

    fn set_beamos_laser_position(&mut self, slot: usize, x: u16, y: u16) {
        set_history_position(
            &mut self.beamos_laser_x,
            &mut self.beamos_laser_y,
            slot,
            x,
            y,
        );
        if let Some(value) = self.lanmola_z_offsets.get_mut(slot) {
            *value = (x >> 8) as u8;
        }
        if let Some(value) = self.lanmola_directions.get_mut(slot) {
            *value = (y >> 8) as u8;
        }
    }

    fn set_lanmola_z_offset(&mut self, slot: usize, value: u8) {
        if let Some(z_offset) = self.lanmola_z_offsets.get_mut(slot) {
            *z_offset = value;
        }
        set_word_high_byte(&mut self.beamos_laser_x, slot, value);
    }

    fn set_lanmola_direction(&mut self, slot: usize, value: u8) {
        if let Some(direction) = self.lanmola_directions.get_mut(slot) {
            *direction = value;
        }
        set_word_high_byte(&mut self.beamos_laser_y, slot, value);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct HistoryPositionState {
    x: u16,
    y: u16,
}

impl HistoryPositionState {
    pub(crate) fn x(&self) -> u16 {
        self.x
    }

    pub(crate) fn y(&self) -> u16 {
        self.y
    }

    pub(crate) fn x_low(&self) -> u8 {
        self.x as u8
    }

    pub(crate) fn y_low(&self) -> u8 {
        self.y as u8
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct LanmolaSegmentMotionState {
    z_offset: u8,
    direction: u8,
}

impl LanmolaSegmentMotionState {
    pub(crate) fn z_offset(&self) -> u8 {
        self.z_offset
    }

    pub(crate) fn direction(&self) -> u8 {
        self.direction
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct LanmolaFlatTrailEntry {
    x_low: u8,
    y_low: u8,
    z_offset: u8,
    direction: u8,
}

impl LanmolaFlatTrailEntry {
    pub(crate) fn x_low(&self) -> u8 {
        self.x_low
    }

    pub(crate) fn y_low(&self) -> u8 {
        self.y_low
    }

    pub(crate) fn z_offset(&self) -> u8 {
        self.z_offset
    }

    pub(crate) fn direction(&self) -> u8 {
        self.direction
    }
}

pub(crate) fn lanmola_flat_trail_entry_from_ram(ram: &[u8], slot: usize) -> LanmolaFlatTrailEntry {
    LanmolaFlatTrailEntry {
        x_low: ram[MOLDORM_HISTORY_X_LO + slot],
        y_low: ram[MOLDORM_HISTORY_Y_LO + slot],
        z_offset: ram[BEAMOS_LASER_HISTORY_X_HI + slot],
        direction: ram[BEAMOS_LASER_HISTORY_Y_HI + slot],
    }
}

fn history_position(xs: &[u16], ys: &[u16], slot: usize) -> HistoryPositionState {
    HistoryPositionState {
        x: xs.get(slot).copied().unwrap_or(0),
        y: ys.get(slot).copied().unwrap_or(0),
    }
}

fn set_history_position(xs: &mut [u16], ys: &mut [u16], slot: usize, x: u16, y: u16) {
    if let Some(value) = xs.get_mut(slot) {
        *value = x;
    }
    if let Some(value) = ys.get_mut(slot) {
        *value = y;
    }
}

fn set_history_low_position(xs: &mut [u16], ys: &mut [u16], slot: usize, x_low: u8, y_low: u8) {
    set_word_low_byte(xs, slot, x_low);
    set_word_low_byte(ys, slot, y_low);
}

fn set_word_low_byte(values: &mut [u16], slot: usize, low: u8) {
    if let Some(value) = values.get_mut(slot) {
        *value = (*value & 0xff00) | u16::from(low);
    }
}

fn set_word_high_byte(values: &mut [u16], slot: usize, high: u8) {
    if let Some(value) = values.get_mut(slot) {
        *value = (*value & 0x00ff) | (u16::from(high) << 8);
    }
}

pub(crate) struct NativeMoldormHistoryBridgeMut<'a> {
    state: &'a mut SpriteHistoryScratchState,
    ram: &'a mut [u8],
    slot: usize,
}

impl<'a> NativeMoldormHistoryBridgeMut<'a> {
    pub(crate) fn new(
        state: &'a mut SpriteHistoryScratchState,
        ram: &'a mut [u8],
        slot: usize,
    ) -> Self {
        Self { state, ram, slot }
    }

    fn sync(&mut self) {
        let position = self.state.moldorm_history(self.slot);
        write_split_u16(
            self.ram,
            MOLDORM_HISTORY_X_LO,
            MOLDORM_HISTORY_X_HI,
            self.slot,
            position.x(),
        );
        write_split_u16(
            self.ram,
            MOLDORM_HISTORY_Y_LO,
            MOLDORM_HISTORY_Y_HI,
            self.slot,
            position.y(),
        );
        self.debug_assert_matches_ram();
    }

    fn debug_assert_matches_ram(&self) {
        debug_assert_eq!(
            self.state.moldorm_history(self.slot),
            SpriteHistoryScratchState::load_from_ram(self.ram).moldorm_history(self.slot)
        );
    }

    pub(crate) fn set_position(&mut self, x: u16, y: u16) {
        self.state.set_moldorm_position(self.slot, x, y);
        self.sync();
    }

    /// Publish one byte of `SpritePrep_MiniMoldorm_bounce`'s history entry in
    /// the ROM's store order. This keeps the native shadow coherent when an
    /// NMI interrupts between the four split-coordinate stores.
    pub(crate) fn set_position_component(&mut self, component: u8, x: u16, y: u16) {
        let (base, value) = match component {
            0 => {
                set_word_low_byte(&mut self.state.moldorm_y, self.slot, y as u8);
                (MOLDORM_HISTORY_Y_LO, y as u8)
            }
            1 => {
                set_word_high_byte(&mut self.state.moldorm_y, self.slot, (y >> 8) as u8);
                (MOLDORM_HISTORY_Y_HI, (y >> 8) as u8)
            }
            2 => {
                set_word_low_byte(&mut self.state.moldorm_x, self.slot, x as u8);
                (MOLDORM_HISTORY_X_LO, x as u8)
            }
            3 => {
                set_word_high_byte(&mut self.state.moldorm_x, self.slot, (x >> 8) as u8);
                (MOLDORM_HISTORY_X_HI, (x >> 8) as u8)
            }
            _ => panic!("Moldorm history component must be in 0..4"),
        };
        self.ram[base + self.slot] = value;
        self.debug_assert_matches_ram();
    }

    pub(crate) fn set_low_position(&mut self, x_low: u8, y_low: u8) {
        self.state.set_moldorm_low_position(self.slot, x_low, y_low);
        // C writes ONLY the low byte of a trail entry (ram[MOLDORM_HISTORY_X_LO + slot]). The
        // full-u16 sync would also write ram[MOLDORM_HISTORY_X_HI + slot], but the lanmola packs
        // 192 flat single-byte slots over the moldorm 128-slot lo/hi split, so X_HI[slot] aliases
        // a DIFFERENT trail slot's low byte (slot 0's hi == slot 128's lo). Syncing the high byte
        // here clobbered a neighboring head's recorded position (f220638: k=0's sync re-stamped
        // slot 0's stale high over k=2's slot-128 low). Write low bytes only, like C.
        if let Some(b) = self.ram.get_mut(MOLDORM_HISTORY_X_LO + self.slot) {
            *b = x_low;
        }
        if let Some(b) = self.ram.get_mut(MOLDORM_HISTORY_Y_LO + self.slot) {
            *b = y_low;
        }
    }

    /// Publish only the X low byte of a flat Lanmola trail entry, as
    /// `Lanmola_Draw` stores it. Slots at or past the 128-slot Moldorm model
    /// (Lanmola heads 2 and 3) exist only in RAM, so the companion byte must
    /// never be re-read from the bounded native model.
    pub(crate) fn set_x_low(&mut self, x_low: u8) {
        set_word_low_byte(&mut self.state.moldorm_x, self.slot, x_low);
        if let Some(b) = self.ram.get_mut(MOLDORM_HISTORY_X_LO + self.slot) {
            *b = x_low;
        }
    }

    /// Publish only the Y low byte of a flat Lanmola trail entry.
    pub(crate) fn set_y_low(&mut self, y_low: u8) {
        set_word_low_byte(&mut self.state.moldorm_y, self.slot, y_low);
        if let Some(b) = self.ram.get_mut(MOLDORM_HISTORY_Y_LO + self.slot) {
            *b = y_low;
        }
    }
}

pub(crate) struct NativeSwamolaTargetBridgeMut<'a> {
    state: &'a mut SpriteHistoryScratchState,
    ram: &'a mut [u8],
    slot: usize,
}

impl<'a> NativeSwamolaTargetBridgeMut<'a> {
    pub(crate) fn new(
        state: &'a mut SpriteHistoryScratchState,
        ram: &'a mut [u8],
        slot: usize,
    ) -> Self {
        Self { state, ram, slot }
    }

    fn sync(&mut self) {
        let position = self.state.swamola_target(self.slot);
        write_split_u16(
            self.ram,
            SWAMOLA_TARGET_X_LO,
            SWAMOLA_TARGET_X_HI,
            self.slot,
            position.x(),
        );
        write_split_u16(
            self.ram,
            SWAMOLA_TARGET_Y_LO,
            SWAMOLA_TARGET_Y_HI,
            self.slot,
            position.y(),
        );
        self.debug_assert_matches_ram();
    }

    fn debug_assert_matches_ram(&self) {
        debug_assert_eq!(
            self.state.swamola_target(self.slot),
            SpriteHistoryScratchState::load_from_ram(self.ram).swamola_target(self.slot)
        );
    }

    pub(crate) fn set_position(&mut self, x: u16, y: u16) {
        self.state.set_swamola_target_position(self.slot, x, y);
        self.sync();
    }

    pub(crate) fn set_x_low(&mut self, value: u8) {
        self.state.set_swamola_target_x_low(self.slot, value);
        self.sync();
    }

    pub(crate) fn set_y_low(&mut self, value: u8) {
        self.state.set_swamola_target_y_low(self.slot, value);
        self.sync();
    }
}

pub(crate) struct NativeSwamolaHistoryBridgeMut<'a> {
    state: &'a mut SpriteHistoryScratchState,
    ram: &'a mut [u8],
    slot: usize,
}

impl<'a> NativeSwamolaHistoryBridgeMut<'a> {
    pub(crate) fn new(
        state: &'a mut SpriteHistoryScratchState,
        ram: &'a mut [u8],
        slot: usize,
    ) -> Self {
        Self { state, ram, slot }
    }

    fn sync(&mut self) {
        let position = self.state.swamola_history(self.slot);
        write_split_u16(
            self.ram,
            SWAMOLA_HISTORY_X_LO,
            SWAMOLA_HISTORY_X_HI,
            self.slot,
            position.x(),
        );
        write_split_u16(
            self.ram,
            SWAMOLA_HISTORY_Y_LO,
            SWAMOLA_HISTORY_Y_HI,
            self.slot,
            position.y(),
        );
        self.debug_assert_matches_ram();
    }

    fn debug_assert_matches_ram(&self) {
        debug_assert_eq!(
            self.state.swamola_history(self.slot),
            SpriteHistoryScratchState::load_from_ram(self.ram).swamola_history(self.slot)
        );
    }

    pub(crate) fn set_position(&mut self, x: u16, y: u16) {
        self.state.set_swamola_history_position(self.slot, x, y);
        self.sync();
    }
}

pub(crate) struct NativeBeamosLaserHistoryBridgeMut<'a> {
    state: &'a mut SpriteHistoryScratchState,
    ram: &'a mut [u8],
    slot: usize,
}

impl<'a> NativeBeamosLaserHistoryBridgeMut<'a> {
    pub(crate) fn new(
        state: &'a mut SpriteHistoryScratchState,
        ram: &'a mut [u8],
        slot: usize,
    ) -> Self {
        Self { state, ram, slot }
    }

    fn sync(&mut self) {
        let position = self.state.beamos_laser_history(self.slot);
        write_split_u16(
            self.ram,
            BEAMOS_LASER_HISTORY_X_LO,
            BEAMOS_LASER_HISTORY_X_HI,
            self.slot,
            position.x(),
        );
        write_split_u16(
            self.ram,
            BEAMOS_LASER_HISTORY_Y_LO,
            BEAMOS_LASER_HISTORY_Y_HI,
            self.slot,
            position.y(),
        );
        self.debug_assert_matches_ram();
    }

    fn debug_assert_matches_ram(&self) {
        debug_assert_eq!(
            self.state.beamos_laser_history(self.slot),
            SpriteHistoryScratchState::load_from_ram(self.ram).beamos_laser_history(self.slot)
        );
    }

    pub(crate) fn set_position(&mut self, x: u16, y: u16) {
        self.state.set_beamos_laser_position(self.slot, x, y);
        self.sync();
    }
}

pub(crate) struct NativeLanmolaSegmentMotionBridgeMut<'a> {
    state: &'a mut SpriteHistoryScratchState,
    ram: &'a mut [u8],
    slot: usize,
}

impl<'a> NativeLanmolaSegmentMotionBridgeMut<'a> {
    pub(crate) fn new(
        state: &'a mut SpriteHistoryScratchState,
        ram: &'a mut [u8],
        slot: usize,
    ) -> Self {
        Self { state, ram, slot }
    }

    fn sync(&mut self) {
        let motion = self.state.lanmola_segment_motion(self.slot);
        self.ram[BEAMOS_LASER_HISTORY_X_HI + self.slot] = motion.z_offset();
        self.ram[BEAMOS_LASER_HISTORY_Y_HI + self.slot] = motion.direction();
        self.debug_assert_matches_ram();
    }

    fn debug_assert_matches_ram(&self) {
        debug_assert_eq!(
            self.state.lanmola_segment_motion(self.slot),
            SpriteHistoryScratchState::load_from_ram(self.ram).lanmola_segment_motion(self.slot)
        );
    }

    pub(crate) fn set_z_offset(&mut self, value: u8) {
        self.state.set_lanmola_z_offset(self.slot, value);
        self.sync();
    }

    pub(crate) fn set_direction(&mut self, value: u8) {
        self.state.set_lanmola_direction(self.slot, value);
        self.sync();
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct TowerSealState {
    ring_radius: u8,
    center_x: u16,
    center_y: u16,
    wait_countdown: u8,
    orbit_angles: [u8; TOWER_SEAL_ORBIT_SLOTS],
    base_sparkle_x: [u16; TOWER_SEAL_ORBIT_SLOTS],
    base_sparkle_y: [u16; TOWER_SEAL_ORBIT_SLOTS],
    sparkle_phases: [u8; TOWER_SEAL_SPARKLE_SLOTS],
    sparkle_timers: [u8; TOWER_SEAL_SPARKLE_SLOTS],
    sparkle_x: [u16; TOWER_SEAL_SPARKLE_SLOTS],
    sparkle_y: [u16; TOWER_SEAL_SPARKLE_SLOTS],
}

impl TowerSealState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut state = Self {
            ring_radius: ram.get(TOWER_SEAL_RING_RADIUS).copied().unwrap_or(0),
            center_x: read_le_u16(ram, TOWER_SEAL_CENTER_X),
            center_y: read_le_u16(ram, TOWER_SEAL_CENTER_Y),
            wait_countdown: ram.get(TOWER_SEAL_WAIT_COUNTDOWN).copied().unwrap_or(0),
            ..Self::default()
        };
        for slot in 0..TOWER_SEAL_ORBIT_SLOTS {
            state.orbit_angles[slot] = ram.get(TOWER_SEAL_ORBIT_ANGLE + slot).copied().unwrap_or(0);
            state.base_sparkle_x[slot] = read_split_u16(
                ram,
                TOWER_SEAL_BASE_SPARKLE_X_LO,
                TOWER_SEAL_BASE_SPARKLE_X_HI,
                slot,
            );
            state.base_sparkle_y[slot] = read_split_u16(
                ram,
                TOWER_SEAL_BASE_SPARKLE_Y_LO,
                TOWER_SEAL_BASE_SPARKLE_Y_HI,
                slot,
            );
        }
        for slot in 0..TOWER_SEAL_SPARKLE_SLOTS {
            state.sparkle_phases[slot] = ram
                .get(TOWER_SEAL_SPARKLE_PHASE + slot)
                .copied()
                .unwrap_or(0);
            state.sparkle_timers[slot] = ram
                .get(TOWER_SEAL_SPARKLE_TIMER + slot)
                .copied()
                .unwrap_or(0);
            state.sparkle_x[slot] =
                read_split_u16(ram, TOWER_SEAL_SPARKLE_X_LO, TOWER_SEAL_SPARKLE_X_HI, slot);
            state.sparkle_y[slot] =
                read_split_u16(ram, TOWER_SEAL_SPARKLE_Y_LO, TOWER_SEAL_SPARKLE_Y_HI, slot);
        }
        state
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_byte(TOWER_SEAL_RING_RADIUS, self.ring_radius);
        ram.write_word(TOWER_SEAL_CENTER_X, self.center_x);
        ram.write_word(TOWER_SEAL_CENTER_Y, self.center_y);
        ram.write_byte(TOWER_SEAL_WAIT_COUNTDOWN, self.wait_countdown);
    }

    fn write_transient_slots_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        for slot in 0..TOWER_SEAL_ORBIT_SLOTS {
            ram.write_byte(TOWER_SEAL_ORBIT_ANGLE + slot, self.orbit_angles[slot]);
            write_split_u16(
                ram,
                TOWER_SEAL_BASE_SPARKLE_X_LO,
                TOWER_SEAL_BASE_SPARKLE_X_HI,
                slot,
                self.base_sparkle_x[slot],
            );
            write_split_u16(
                ram,
                TOWER_SEAL_BASE_SPARKLE_Y_LO,
                TOWER_SEAL_BASE_SPARKLE_Y_HI,
                slot,
                self.base_sparkle_y[slot],
            );
        }
        for slot in 0..TOWER_SEAL_SPARKLE_SLOTS {
            ram.write_byte(TOWER_SEAL_SPARKLE_PHASE + slot, self.sparkle_phases[slot]);
            ram.write_byte(TOWER_SEAL_SPARKLE_TIMER + slot, self.sparkle_timers[slot]);
            write_split_u16(
                ram,
                TOWER_SEAL_SPARKLE_X_LO,
                TOWER_SEAL_SPARKLE_X_HI,
                slot,
                self.sparkle_x[slot],
            );
            write_split_u16(
                ram,
                TOWER_SEAL_SPARKLE_Y_LO,
                TOWER_SEAL_SPARKLE_Y_HI,
                slot,
                self.sparkle_y[slot],
            );
        }
    }

    pub(crate) fn ring_radius(&self) -> u8 {
        self.ring_radius
    }

    pub(crate) fn center_x(&self) -> u16 {
        self.center_x
    }

    pub(crate) fn center_y(&self) -> u16 {
        self.center_y
    }

    pub(crate) fn orbit(&self, slot: usize) -> TowerSealOrbitState {
        TowerSealOrbitState {
            angle: self.orbit_angle(slot),
        }
    }

    pub(crate) fn sparkle(&self, slot: usize) -> TowerSealSparkleState {
        TowerSealSparkleState {
            phase: self.sparkle_phase(slot),
            x: self.sparkle_x.get(slot).copied().unwrap_or(0),
            y: self.sparkle_y.get(slot).copied().unwrap_or(0),
        }
    }

    pub(crate) fn set_ring_radius(&mut self, value: u8) {
        self.ring_radius = value;
    }

    pub(crate) fn set_center(&mut self, x: u16, y: u16) {
        self.center_x = x;
        self.center_y = y;
    }

    pub(crate) fn tick_wait_countdown(&mut self) -> u8 {
        self.wait_countdown = self.wait_countdown.wrapping_sub(1);
        self.wait_countdown
    }

    pub(crate) fn set_wait_countdown(&mut self, value: u8) {
        self.wait_countdown = value;
    }

    fn orbit_angle(&self, slot: usize) -> u8 {
        self.orbit_angles.get(slot).copied().unwrap_or(0)
    }

    fn set_orbit_angle(&mut self, slot: usize, value: u8) {
        if let Some(angle) = self.orbit_angles.get_mut(slot) {
            *angle = value;
        }
    }

    fn advance_orbit_angle_mod64(&mut self, slot: usize) -> u8 {
        let angle = self.orbit_angle(slot).wrapping_add(1) & 0x3f;
        self.set_orbit_angle(slot, angle);
        angle
    }

    fn set_base_sparkle_position(&mut self, slot: usize, x: u16, y: u16) {
        if let Some(base_x) = self.base_sparkle_x.get_mut(slot) {
            *base_x = x;
        }
        if let Some(base_y) = self.base_sparkle_y.get_mut(slot) {
            *base_y = y;
        }
    }

    fn base_sparkle_position(&self, base: usize) -> (u16, u16) {
        (
            self.base_sparkle_x.get(base).copied().unwrap_or(0),
            self.base_sparkle_y.get(base).copied().unwrap_or(0),
        )
    }

    fn sparkle_phase(&self, slot: usize) -> u8 {
        self.sparkle_phases.get(slot).copied().unwrap_or(0)
    }

    fn set_sparkle_phase(&mut self, slot: usize, value: u8) {
        if let Some(phase) = self.sparkle_phases.get_mut(slot) {
            *phase = value;
        }
    }

    fn set_sparkle_timer(&mut self, slot: usize, value: u8) {
        if let Some(timer) = self.sparkle_timers.get_mut(slot) {
            *timer = value;
        }
    }

    fn tick_sparkle_timer(&mut self, slot: usize) -> u8 {
        let timer = self
            .sparkle_timers
            .get(slot)
            .copied()
            .unwrap_or(0)
            .wrapping_sub(1);
        self.set_sparkle_timer(slot, timer);
        timer
    }

    fn advance_sparkle_phase(&mut self, slot: usize) -> u8 {
        let phase = self.sparkle_phase(slot).wrapping_add(1);
        self.set_sparkle_phase(slot, phase);
        phase
    }

    fn set_sparkle_position(&mut self, slot: usize, x: u16, y: u16) {
        if let Some(sparkle_x) = self.sparkle_x.get_mut(slot) {
            *sparkle_x = x;
        }
        if let Some(sparkle_y) = self.sparkle_y.get_mut(slot) {
            *sparkle_y = y;
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct TowerSealOrbitState {
    angle: u8,
}

impl TowerSealOrbitState {
    pub(crate) fn angle(&self) -> u8 {
        self.angle
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct TowerSealSparkleState {
    phase: u8,
    x: u16,
    y: u16,
}

impl TowerSealSparkleState {
    pub(crate) fn phase(&self) -> u8 {
        self.phase
    }

    pub(crate) fn is_free(&self) -> bool {
        self.phase == 0xff
    }

    pub(crate) fn x(&self) -> u16 {
        self.x
    }

    pub(crate) fn y(&self) -> u16 {
        self.y
    }
}

// The $7F58xx ancilla scratch is C-aliased across mutually-exclusive effects and is
// no longer bulk-projected (see EffectsState::write_to_ram). Re-read from RAM before
// mutating so a setter composes with whichever effect wrote the window last.
adopting_bridge!(NativeTowerSealBridgeMut, state: TowerSealState);

impl<'a> NativeTowerSealBridgeMut<'a> {
    forward_synced! {
        state;
        fn set_ring_radius(value: u8);
        fn set_center(x: u16, y: u16);
        fn tick_wait_countdown() -> u8;
        fn set_wait_countdown(value: u8);
    }
}

pub(crate) struct NativeTowerSealOrbitBridgeMut<'a> {
    state: &'a mut TowerSealState,
    ram: &'a mut [u8],
    slot: usize,
}

impl<'a> NativeTowerSealOrbitBridgeMut<'a> {
    pub(crate) fn new(state: &'a mut TowerSealState, ram: &'a mut [u8], slot: usize) -> Self {
        // The $7F58xx ancilla scratch is C-aliased across mutually-exclusive effects and is
        // no longer bulk-projected (see EffectsState::write_to_ram). Re-read from RAM before
        // mutating so a setter composes with whichever effect wrote the window last.
        *state = TowerSealState::load_from_ram(ram);
        Self { state, ram, slot }
    }

    fn sync(&mut self) {
        self.state.write_transient_slots_to_ram(self.ram);
        self.debug_assert_matches_ram();
    }

    fn debug_assert_matches_ram(&self) {
        debug_assert_eq!(*self.state, TowerSealState::load_from_ram(self.ram));
    }

    pub(crate) fn set_angle(&mut self, value: u8) {
        self.state.set_orbit_angle(self.slot, value);
        self.sync();
    }

    pub(crate) fn advance_angle_mod64(&mut self) -> u8 {
        let angle = self.state.advance_orbit_angle_mod64(self.slot);
        self.sync();
        angle
    }

    pub(crate) fn set_base_sparkle_position(&mut self, x: u16, y: u16) {
        self.state.set_base_sparkle_position(self.slot, x, y);
        self.sync();
    }
}

pub(crate) struct NativeTowerSealSparkleBridgeMut<'a> {
    state: &'a mut TowerSealState,
    ram: &'a mut [u8],
    slot: usize,
}

impl<'a> NativeTowerSealSparkleBridgeMut<'a> {
    pub(crate) fn new(state: &'a mut TowerSealState, ram: &'a mut [u8], slot: usize) -> Self {
        // The $7F58xx ancilla scratch is C-aliased across mutually-exclusive effects and is
        // no longer bulk-projected (see EffectsState::write_to_ram). Re-read from RAM before
        // mutating so a setter composes with whichever effect wrote the window last.
        *state = TowerSealState::load_from_ram(ram);
        Self { state, ram, slot }
    }

    fn sync(&mut self) {
        self.state.write_transient_slots_to_ram(self.ram);
        self.debug_assert_matches_ram();
    }

    fn debug_assert_matches_ram(&self) {
        debug_assert_eq!(*self.state, TowerSealState::load_from_ram(self.ram));
    }

    pub(crate) fn set_phase(&mut self, value: u8) {
        self.state.set_sparkle_phase(self.slot, value);
        self.sync();
    }

    pub(crate) fn set_timer(&mut self, value: u8) {
        self.state.set_sparkle_timer(self.slot, value);
        self.sync();
    }

    pub(crate) fn tick_timer(&mut self) -> u8 {
        let timer = self.state.tick_sparkle_timer(self.slot);
        self.sync();
        timer
    }

    pub(crate) fn advance_phase(&mut self) -> u8 {
        let phase = self.state.advance_sparkle_phase(self.slot);
        self.sync();
        phase
    }

    pub(crate) fn set_position(&mut self, x: u16, y: u16) {
        self.state.set_sparkle_position(self.slot, x, y);
        self.sync();
    }

    pub(crate) fn base_sparkle_position(&self, base: usize) -> (u16, u16) {
        self.state.base_sparkle_position(base)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct EntranceEffectState {
    phases: [u8; ENTRANCE_EFFECT_PHASE_SLOTS],
    timers: [u8; ENTRANCE_EFFECT_PHASE_SLOTS],
    state: u8,
    secondary_state: u8,
    center_y: u16,
    center_x: u16,
    direction: u8,
    y_positions: [u16; ENTRANCE_EFFECT_POSITION_SLOTS],
    x_positions: [u16; ENTRANCE_EFFECT_POSITION_SLOTS],
    fireball_timers: [u8; BLAST_WALL_FIREBALL_SLOTS],
}

impl EntranceEffectState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut state = Self {
            state: ram.get(BLAST_WALL_ENTRY_STATE).copied().unwrap_or(0),
            secondary_state: ram.get(BLAST_WALL_SECONDARY_STATE).copied().unwrap_or(0),
            center_y: read_le_u16(ram, BLAST_WALL_CENTER_Y),
            center_x: read_le_u16(ram, BLAST_WALL_CENTER_X),
            direction: ram.get(BLAST_WALL_DIRECTION).copied().unwrap_or(0),
            ..Self::default()
        };
        for slot in 0..ENTRANCE_EFFECT_PHASE_SLOTS {
            state.phases[slot] = ram
                .get(BLAST_WALL_EXPLOSION_PHASE + slot)
                .copied()
                .unwrap_or(0);
            state.timers[slot] = ram
                .get(BLAST_WALL_EXPLOSION_TIMER + slot)
                .copied()
                .unwrap_or(0);
            state.y_positions[slot] = read_le_u16(ram, BLAST_WALL_FRAGMENT_Y + slot * 2);
            state.x_positions[slot] = read_le_u16(ram, BLAST_WALL_FRAGMENT_X + slot * 2);
        }
        for slot in 0..BLAST_WALL_FIREBALL_SLOTS {
            state.fireball_timers[slot] = ram
                .get(BLAST_WALL_FIREBALL_TIMER + slot)
                .copied()
                .unwrap_or(0);
        }
        state
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        for slot in 0..ENTRANCE_EFFECT_PHASE_SLOTS {
            ram.write_byte(BLAST_WALL_EXPLOSION_PHASE + slot, self.phases[slot]);
            ram.write_byte(BLAST_WALL_EXPLOSION_TIMER + slot, self.timers[slot]);
            ram.write_word(BLAST_WALL_FRAGMENT_Y + slot * 2, self.y_positions[slot]);
            ram.write_word(BLAST_WALL_FRAGMENT_X + slot * 2, self.x_positions[slot]);
        }
        ram.write_byte(BLAST_WALL_ENTRY_STATE, self.state);
        ram.write_byte(BLAST_WALL_SECONDARY_STATE, self.secondary_state);
        ram.write_word(BLAST_WALL_CENTER_Y, self.center_y);
        ram.write_word(BLAST_WALL_CENTER_X, self.center_x);
        ram.write_byte(BLAST_WALL_DIRECTION, self.direction);
        ram.write_range(
            BLAST_WALL_FIREBALL_TIMER..(BLAST_WALL_FIREBALL_SLOTS + BLAST_WALL_FIREBALL_TIMER),
            &self.fireball_timers[..BLAST_WALL_FIREBALL_SLOTS],
        );
    }

    #[cfg(test)]
    pub(crate) fn skull_woods_fire(&self) -> SkullWoodsFireState {
        SkullWoodsFireState {
            entrance_opening_started: self.state,
            inner_x: self.center_x,
            inner_y: self.center_y,
            outer_x: self.x_positions[3],
            outer_y: self.y_positions[3],
        }
    }

    #[cfg(test)]
    pub(crate) fn blast_wall(&self) -> BlastWallState {
        BlastWallState {
            entry_state: self.state,
            secondary_state: self.secondary_state,
            direction: self.direction,
            center_x: self.center_x,
            center_y: self.center_y,
        }
    }

    pub(crate) fn blast_wall_direction(&self) -> u8 {
        self.direction
    }

    pub(crate) fn skull_woods_fire_has_started_entrance_opening(&self) -> bool {
        self.state != 0
    }

    pub(crate) fn skull_woods_fire_inner_x(&self) -> u16 {
        self.center_x
    }

    pub(crate) fn skull_woods_fire_slot(&self, slot: usize) -> SkullWoodsFireSlotState {
        SkullWoodsFireSlotState {
            phase: self.phases.get(slot).copied().unwrap_or(0),
            x: self.x_positions.get(slot).copied().unwrap_or(0),
            y: self.y_positions.get(slot).copied().unwrap_or(0),
        }
    }

    pub(crate) fn blast_wall_explosion_slot(&self, slot: usize) -> BlastWallExplosionSlotState {
        BlastWallExplosionSlotState {
            phase: self.phases.get(slot).copied().unwrap_or(0),
            timer: self.timers.get(slot).copied().unwrap_or(0),
        }
    }

    pub(crate) fn blast_wall_fragment_slot(&self, slot: usize) -> BlastWallFragmentSlotState {
        BlastWallFragmentSlotState {
            x: self.x_positions.get(slot).copied().unwrap_or(0),
            y: self.y_positions.get(slot).copied().unwrap_or(0),
        }
    }

    pub(crate) fn blast_wall_fireball_slot(&self, slot: usize) -> BlastWallFireballSlotState {
        BlastWallFireballSlotState {
            timer: self.fireball_timers.get(slot).copied().unwrap_or(0),
        }
    }

    fn set_phase(&mut self, slot: usize, value: u8) {
        if let Some(phase) = self.phases.get_mut(slot) {
            *phase = value;
        }
    }

    fn advance_phase(&mut self, slot: usize) -> u8 {
        let phase = self.phases.get(slot).copied().unwrap_or(0).wrapping_add(1);
        self.set_phase(slot, phase);
        phase
    }

    fn set_timer(&mut self, slot: usize, value: u8) {
        if let Some(timer) = self.timers.get_mut(slot) {
            *timer = value;
        }
    }

    fn tick_timer(&mut self, slot: usize) -> u8 {
        let timer = self.timers.get(slot).copied().unwrap_or(0).wrapping_sub(1);
        self.set_timer(slot, timer);
        timer
    }

    fn set_position(&mut self, slot: usize, x: u16, y: u16) {
        if let Some(position) = self.x_positions.get_mut(slot) {
            *position = x;
        }
        if let Some(position) = self.y_positions.get_mut(slot) {
            *position = y;
        }
    }

    fn offset_position(&mut self, slot: usize, x_delta: i16, y_delta: i16) -> (u16, u16) {
        let x = self
            .x_positions
            .get(slot)
            .copied()
            .unwrap_or(0)
            .wrapping_add(x_delta as u16);
        let y = self
            .y_positions
            .get(slot)
            .copied()
            .unwrap_or(0)
            .wrapping_add(y_delta as u16);
        self.set_position(slot, x, y);
        (x, y)
    }

    fn set_fireball_timer(&mut self, slot: usize, value: u8) {
        if let Some(timer) = self.fireball_timers.get_mut(slot) {
            *timer = value;
        }
    }

    fn tick_fireball_timer(&mut self, slot: usize) -> u8 {
        let timer = self
            .fireball_timers
            .get(slot)
            .copied()
            .unwrap_or(0)
            .wrapping_sub(1);
        self.set_fireball_timer(slot, timer);
        timer
    }

    fn clear_entrance_opening_started(&mut self) {
        self.state = 0;
    }

    fn set_entrance_opening_started(&mut self) {
        self.state = 1;
    }

    fn set_inner_position(&mut self, x: u16, y: u16) {
        self.center_x = x;
        self.center_y = y;
    }

    fn set_outer_position(&mut self, x: u16, y: u16) {
        self.set_position(3, x, y);
    }

    fn retreat_inner_y(&mut self, value: u16) -> u16 {
        self.center_y = self.center_y.wrapping_sub(value);
        self.center_y
    }

    fn clear_entry_state(&mut self) {
        self.state = 0;
    }

    fn set_blast_wall_direction(&mut self, value: u8) {
        self.direction = value;
    }

    fn set_blast_wall_center(&mut self, x: u16, y: u16) {
        self.center_x = x;
        self.center_y = y;
    }

    fn clear_secondary_state(&mut self) {
        self.secondary_state = 0;
    }

    fn offset_center(&mut self, x_delta: i8, y_delta: i8) -> (u16, u16) {
        self.center_y = self.center_y.wrapping_add(y_delta as i16 as u16);
        self.center_x = self.center_x.wrapping_add(x_delta as i16 as u16);
        (self.center_x, self.center_y)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct SkullWoodsFireState {
    entrance_opening_started: u8,
    inner_x: u16,
    inner_y: u16,
    outer_x: u16,
    outer_y: u16,
}

impl SkullWoodsFireState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            entrance_opening_started: ram.get(SKULL_WOODS_FIRE_STARTED).copied().unwrap_or(0),
            inner_x: read_le_u16(ram, SKULL_WOODS_FIRE_INNER_X),
            inner_y: read_le_u16(ram, SKULL_WOODS_FIRE_INNER_Y),
            outer_x: read_le_u16(ram, SKULL_WOODS_FIRE_OUTER_X),
            outer_y: read_le_u16(ram, SKULL_WOODS_FIRE_OUTER_Y),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_byte(SKULL_WOODS_FIRE_STARTED, self.entrance_opening_started);
        ram.write_word(SKULL_WOODS_FIRE_INNER_X, self.inner_x);
        ram.write_word(SKULL_WOODS_FIRE_INNER_Y, self.inner_y);
        ram.write_word(SKULL_WOODS_FIRE_OUTER_X, self.outer_x);
        ram.write_word(SKULL_WOODS_FIRE_OUTER_Y, self.outer_y);
    }

    #[cfg(test)]
    pub(crate) fn has_started_entrance_opening(&self) -> bool {
        self.entrance_opening_started != 0
    }

    pub(crate) fn inner_x(&self) -> u16 {
        self.inner_x
    }

    pub(crate) fn inner_y(&self) -> u16 {
        self.inner_y
    }

    pub(crate) fn clear_entrance_opening_started(&mut self) {
        self.entrance_opening_started = 0;
    }

    pub(crate) fn set_inner_position(&mut self, x: u16, y: u16) {
        self.inner_x = x;
        self.inner_y = y;
    }

    pub(crate) fn set_outer_position(&mut self, x: u16, y: u16) {
        self.outer_x = x;
        self.outer_y = y;
    }

    pub(crate) fn retreat_inner_y(&mut self, value: u16) -> u16 {
        self.inner_y = self.inner_y.wrapping_sub(value);
        self.inner_y
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct SkullWoodsFireSlotState {
    phase: u8,
    x: u16,
    y: u16,
}

impl SkullWoodsFireSlotState {
    pub(crate) fn phase(&self) -> u8 {
        self.phase
    }

    pub(crate) fn is_finished(&self) -> bool {
        (self.phase() as i8).is_negative()
    }

    pub(crate) fn x(&self) -> u16 {
        self.x
    }

    pub(crate) fn y(&self) -> u16 {
        self.y
    }
}

adopting_bridge!(NativeSkullWoodsFireBridgeMut, state: EntranceEffectState);

impl<'a> NativeSkullWoodsFireBridgeMut<'a> {
    forward_synced! {
        state;
        fn clear_entrance_opening_started();
        fn set_entrance_opening_started();
        fn set_inner_position(x: u16, y: u16);
        fn set_outer_position(x: u16, y: u16);
        fn retreat_inner_y(value: u16) -> u16;
    }
}

pub(crate) struct NativeSkullWoodsFireSlotBridgeMut<'a> {
    state: &'a mut EntranceEffectState,
    ram: &'a mut [u8],
    slot: usize,
}

impl<'a> NativeSkullWoodsFireSlotBridgeMut<'a> {
    pub(crate) fn new(state: &'a mut EntranceEffectState, ram: &'a mut [u8], slot: usize) -> Self {
        *state = EntranceEffectState::load_from_ram(&*ram);
        Self { state, ram, slot }
    }

    fn sync(&mut self) {
        self.state
            .write_to_ram(&mut crate::game_state::native::ram_target::DiffTarget::new(
                self.ram,
            ));
        self.debug_assert_matches_ram();
    }

    fn debug_assert_matches_ram(&self) {
        debug_assert_eq!(*self.state, EntranceEffectState::load_from_ram(self.ram));
    }

    pub(crate) fn set_phase(&mut self, value: u8) {
        self.state.set_phase(self.slot, value);
        self.sync();
    }

    pub(crate) fn advance_phase(&mut self) -> u8 {
        let phase = self.state.advance_phase(self.slot);
        self.sync();
        phase
    }

    pub(crate) fn set_timer(&mut self, value: u8) {
        self.state.set_timer(self.slot, value);
        self.sync();
    }

    pub(crate) fn tick_timer(&mut self) -> u8 {
        let timer = self.state.tick_timer(self.slot);
        self.sync();
        timer
    }

    pub(crate) fn set_position(&mut self, x: u16, y: u16) {
        self.state.set_position(self.slot, x, y);
        self.sync();
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct BlastWallState {
    entry_state: u8,
    secondary_state: u8,
    direction: u8,
    center_x: u16,
    center_y: u16,
}

impl BlastWallState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            entry_state: ram.get(BLAST_WALL_ENTRY_STATE).copied().unwrap_or(0),
            secondary_state: ram.get(BLAST_WALL_SECONDARY_STATE).copied().unwrap_or(0),
            direction: ram.get(BLAST_WALL_DIRECTION).copied().unwrap_or(0),
            center_x: read_le_u16(ram, BLAST_WALL_CENTER_X),
            center_y: read_le_u16(ram, BLAST_WALL_CENTER_Y),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_byte(BLAST_WALL_ENTRY_STATE, self.entry_state);
        ram.write_byte(BLAST_WALL_SECONDARY_STATE, self.secondary_state);
        ram.write_byte(BLAST_WALL_DIRECTION, self.direction);
        ram.write_word(BLAST_WALL_CENTER_X, self.center_x);
        ram.write_word(BLAST_WALL_CENTER_Y, self.center_y);
    }

    pub(crate) fn direction(&self) -> u8 {
        self.direction
    }

    pub(crate) fn center_x(&self) -> u16 {
        self.center_x
    }

    pub(crate) fn center_y(&self) -> u16 {
        self.center_y
    }

    pub(crate) fn clear_entry_state(&mut self) {
        self.entry_state = 0;
    }

    pub(crate) fn clear_secondary_state(&mut self) {
        self.secondary_state = 0;
    }

    pub(crate) fn offset_center(&mut self, x_delta: i8, y_delta: i8) -> (u16, u16) {
        self.center_y = self.center_y.wrapping_add(y_delta as i16 as u16);
        self.center_x = self.center_x.wrapping_add(x_delta as i16 as u16);
        (self.center_x, self.center_y)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct BlastWallExplosionSlotState {
    phase: u8,
    timer: u8,
}

impl BlastWallExplosionSlotState {
    pub(crate) fn phase(&self) -> u8 {
        self.phase
    }

    pub(crate) fn timer(&self) -> u8 {
        self.timer
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct BlastWallFragmentSlotState {
    x: u16,
    y: u16,
}

impl BlastWallFragmentSlotState {
    pub(crate) fn x(&self) -> u16 {
        self.x
    }

    pub(crate) fn y(&self) -> u16 {
        self.y
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct BlastWallFireballSlotState {
    timer: u8,
}

impl BlastWallFireballSlotState {
    pub(crate) fn timer(&self) -> u8 {
        self.timer
    }
}

adopting_bridge!(NativeBlastWallBridgeMut, state: EntranceEffectState);

impl<'a> NativeBlastWallBridgeMut<'a> {
    forward_synced! {
        state;
        fn clear_entry_state();
        fn clear_secondary_state();
        fn offset_center(x_delta: i8, y_delta: i8) -> (u16, u16);
    }

    /// The blast-wall room tag stores the direction as a word of the dialogue buffer, so
    /// the byte above it is cleared as the original's word store did.
    pub(crate) fn set_direction(&mut self, value: u8) {
        self.state.set_blast_wall_direction(value);
        write_le_u16(self.ram, BLAST_WALL_DIRECTION, u16::from(value));
        self.debug_assert_matches_ram();
    }

    /// The room tag stores the center x word, then the y word.
    pub(crate) fn set_center(&mut self, x: u16, y: u16) {
        self.state.set_blast_wall_center(x, y);
        write_le_u16(self.ram, BLAST_WALL_CENTER_X, x);
        write_le_u16(self.ram, BLAST_WALL_CENTER_Y, y);
        self.debug_assert_matches_ram();
    }
}

pub(crate) struct NativeBlastWallExplosionBridgeMut<'a> {
    state: &'a mut EntranceEffectState,
    ram: &'a mut [u8],
    slot: usize,
}

impl<'a> NativeBlastWallExplosionBridgeMut<'a> {
    pub(crate) fn new(state: &'a mut EntranceEffectState, ram: &'a mut [u8], slot: usize) -> Self {
        *state = EntranceEffectState::load_from_ram(&*ram);
        Self { state, ram, slot }
    }

    fn sync(&mut self) {
        self.state
            .write_to_ram(&mut crate::game_state::native::ram_target::DiffTarget::new(
                self.ram,
            ));
        self.debug_assert_matches_ram();
    }

    fn debug_assert_matches_ram(&self) {
        debug_assert_eq!(*self.state, EntranceEffectState::load_from_ram(self.ram));
    }

    pub(crate) fn set_phase(&mut self, value: u8) {
        self.state.set_phase(self.slot, value);
        self.sync();
    }

    pub(crate) fn advance_phase(&mut self) -> u8 {
        let phase = self.state.advance_phase(self.slot);
        self.sync();
        phase
    }

    pub(crate) fn set_timer(&mut self, value: u8) {
        self.state.set_timer(self.slot, value);
        self.sync();
    }

    pub(crate) fn tick_timer(&mut self) -> u8 {
        let timer = self.state.tick_timer(self.slot);
        self.sync();
        timer
    }
}

pub(crate) struct NativeBlastWallFragmentBridgeMut<'a> {
    state: &'a mut EntranceEffectState,
    ram: &'a mut [u8],
    slot: usize,
}

impl<'a> NativeBlastWallFragmentBridgeMut<'a> {
    pub(crate) fn new(state: &'a mut EntranceEffectState, ram: &'a mut [u8], slot: usize) -> Self {
        *state = EntranceEffectState::load_from_ram(&*ram);
        Self { state, ram, slot }
    }

    fn sync(&mut self) {
        self.state
            .write_to_ram(&mut crate::game_state::native::ram_target::DiffTarget::new(
                self.ram,
            ));
        self.debug_assert_matches_ram();
    }

    fn debug_assert_matches_ram(&self) {
        debug_assert_eq!(*self.state, EntranceEffectState::load_from_ram(self.ram));
    }

    pub(crate) fn set_position(&mut self, x: u16, y: u16) {
        self.state.set_position(self.slot, x, y);
        self.sync();
    }

    pub(crate) fn offset(&mut self, x_delta: i16, y_delta: i16) -> (u16, u16) {
        let position = self.state.offset_position(self.slot, x_delta, y_delta);
        self.sync();
        position
    }
}

pub(crate) struct NativeBlastWallFireballBridgeMut<'a> {
    state: &'a mut EntranceEffectState,
    ram: &'a mut [u8],
    slot: usize,
}

impl<'a> NativeBlastWallFireballBridgeMut<'a> {
    pub(crate) fn new(state: &'a mut EntranceEffectState, ram: &'a mut [u8], slot: usize) -> Self {
        *state = EntranceEffectState::load_from_ram(&*ram);
        Self { state, ram, slot }
    }

    fn sync(&mut self) {
        self.state
            .write_to_ram(&mut crate::game_state::native::ram_target::DiffTarget::new(
                self.ram,
            ));
        self.debug_assert_matches_ram();
    }

    fn debug_assert_matches_ram(&self) {
        debug_assert_eq!(*self.state, EntranceEffectState::load_from_ram(self.ram));
    }

    pub(crate) fn set_timer(&mut self, value: u8) {
        self.state.set_fireball_timer(self.slot, value);
        self.sync();
    }

    pub(crate) fn tick_timer(&mut self) -> u8 {
        let timer = self.state.tick_fireball_timer(self.slot);
        self.sync();
        timer
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct DiggingGamePrizeState {
    attempts: u8,
    spawned_marker: u8,
}

impl DiggingGamePrizeState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            attempts: ram.get(DIGGING_GAME_PRIZE_ATTEMPTS).copied().unwrap_or(0),
            spawned_marker: ram.get(DIGGING_GAME_PRIZE_SPAWNED).copied().unwrap_or(0),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_byte(DIGGING_GAME_PRIZE_ATTEMPTS, self.attempts);
        ram.write_byte(DIGGING_GAME_PRIZE_SPAWNED, self.spawned_marker);
    }

    pub(crate) fn attempts(&self) -> u8 {
        self.attempts
    }

    pub(crate) fn spawned_marker(&self) -> u8 {
        self.spawned_marker
    }

    pub(crate) fn increment_attempts(&mut self) {
        self.attempts = self.attempts.wrapping_add(1);
    }

    pub(crate) fn mark_spawned(&mut self) {
        self.spawned_marker = 0xeb;
    }

    pub(crate) fn clear_prize_spawned(&mut self) {
        self.spawned_marker = 0;
    }
}

// Shared 0x1fe00 window: re-read before mutating.
/// Door debris (`door_debris_x/y/direction`) is RAM-resident: the ROM keeps
/// it at $03B6/$03BA/$03BE inside the ancilla window, overlapping the ancilla
/// aux timers and `ancilla_arr26`, so `AncillaSlotsState` owns those cells and
/// `NativeDoorDebrisBridgeMut` writes through.
fn read_word_bank<const N: usize>(ram: &[u8], base: usize) -> [u16; N] {
    let mut bank = [0; N];
    for (slot, value) in bank.iter_mut().enumerate() {
        *value = read_le_u16(ram, base + slot * 2);
    }
    bank
}

fn write_word_bank<const N: usize, R: RamTarget + ?Sized>(
    ram: &mut R,
    base: usize,
    bank: [u16; N],
) {
    for (slot, value) in bank.iter().copied().enumerate() {
        ram.write_word(base + slot * 2, value);
    }
}

fn read_split_u16(ram: &[u8], low_base: usize, high_base: usize, slot: usize) -> u16 {
    u16::from(ram.get(low_base + slot).copied().unwrap_or(0))
        | (u16::from(ram.get(high_base + slot).copied().unwrap_or(0)) << 8)
}

fn read_split_word_bank(ram: &[u8], low_base: usize, high_base: usize, len: usize) -> Vec<u16> {
    let mut bank = Vec::with_capacity(len);
    for slot in 0..len {
        bank.push(read_split_u16(ram, low_base, high_base, slot));
    }
    bank
}

fn read_byte_bank(ram: &[u8], base: usize, len: usize) -> Vec<u8> {
    let mut bank = Vec::with_capacity(len);
    for slot in 0..len {
        bank.push(ram.get(base + slot).copied().unwrap_or(0));
    }
    bank
}

fn write_split_u16<R: RamTarget + ?Sized>(
    ram: &mut R,
    low_base: usize,
    high_base: usize,
    slot: usize,
    value: u16,
) {
    ram.write_byte(low_base + slot, value as u8);
    ram.write_byte(high_base + slot, (value >> 8) as u8);
}

pub(crate) struct NativeDoorDebrisBridgeMut<'a> {
    ancilla: &'a mut AncillaSlotsState,
    ram: &'a mut [u8],
}

impl<'a> NativeDoorDebrisBridgeMut<'a> {
    pub(crate) fn new(ancilla: &'a mut AncillaSlotsState, ram: &'a mut [u8]) -> Self {
        Self { ancilla, ram }
    }

    /// One byte of the door-debris arrays: written to RAM and to the owning
    /// ancilla bank cell (`$03B6..$03C7` are all bank cells).
    fn write(&mut self, address: usize, value: u8) {
        self.ram[address] = value;
        self.ancilla.set_shared_byte(address, value);
    }

    pub(crate) fn set_direction(&mut self, slot: usize, value: u8) {
        if slot < DOOR_DEBRIS_BANK_LEN {
            self.write(DOOR_DEBRIS_DIRECTION + slot, value);
        }
    }

    pub(crate) fn set_y_low_and_x_low_from_word(&mut self, slot: usize, value: u16) {
        if slot < DOOR_DEBRIS_BANK_LEN {
            self.write(DOOR_DEBRIS_Y + slot, value as u8);
            self.write(DOOR_DEBRIS_X + slot, (value >> 8) as u8);
        }
    }

    pub(crate) fn set_x_word(&mut self, slot: usize, value: u16) {
        if slot * 2 + 1 < DOOR_DEBRIS_BANK_LEN {
            self.write(DOOR_DEBRIS_X + slot * 2, value as u8);
            self.write(DOOR_DEBRIS_X + slot * 2 + 1, (value >> 8) as u8);
        }
    }

    pub(crate) fn set_y_word(&mut self, slot: usize, value: u16) {
        if slot * 2 + 1 < DOOR_DEBRIS_BANK_LEN {
            self.write(DOOR_DEBRIS_Y + slot * 2, value as u8);
            self.write(DOOR_DEBRIS_Y + slot * 2 + 1, (value >> 8) as u8);
        }
    }
}

// State-v2 audit: cartridge fields (including targeted/mode-gated writes)
// are covered by wram_image; recurse only to classify native children.
non_wram_hash! { EffectState {
    wram: [],
    children: [
        angle_scratch, quake_spell, quake_bolts, bombos_spell, tower_seal,
        happiness_pond_rupees, weather_vane_debris, sprite_histories, entrance_effects,
        digging_game_prize,
    ],
    metadata: [],
} }
non_wram_hash! { DiggingGamePrizeState {
    wram: [attempts, spawned_marker],
    children: [],
    metadata: [],
} }
non_wram_hash! { EntranceEffectState {
    wram: [
        phases, timers, state, secondary_state, center_y, center_x, direction, y_positions,
        x_positions, fireball_timers,
    ],
    children: [],
    metadata: [],
} }
non_wram_hash! { SpriteHistoryScratchState {
    wram: [
        moldorm_x, moldorm_y, swamola_target_x, swamola_target_y, swamola_history_x,
        swamola_history_y, beamos_laser_x, beamos_laser_y, lanmola_z_offsets,
        lanmola_directions,
    ],
    children: [],
    metadata: [],
} }
non_wram_hash! { WeatherVaneDebrisState {
    wram: [y, x, z, y_velocity, x_velocity, z_velocity, animation_timer, draw_state],
    children: [],
    metadata: [],
} }
non_wram_hash! { HappinessPondRupeesState {
    wram: [
        active, y_low, y_high, x_low, x_high, z, y_velocity, x_velocity, z_velocity, y_subpixel,
        x_subpixel, z_subpixel, item_to_link, timer, step,
    ],
    children: [],
    metadata: [],
} }
non_wram_hash! { TowerSealState {
    wram: [
        ring_radius, center_x, center_y, wait_countdown, orbit_angles, base_sparkle_x,
        base_sparkle_y, sparkle_phases, sparkle_timers, sparkle_x, sparkle_y,
    ],
    children: [],
    metadata: [],
} }
non_wram_hash! { BombosSpellState {
    wram: [
        mode, fire_column_radius, blast_release_locked, blast_release_countdown,
        fire_column_timers, fire_column_phases, fire_column_radial_angles, fire_column_x,
        fire_column_y, blast_phases, blast_timers, fire_column_seed_x, fire_column_seed_y,
        blast_x, blast_y,
    ],
    children: [],
    metadata: [],
} }
non_wram_hash! { QuakeBoltState {
    wram: [timers, phases],
    children: [],
    metadata: [],
} }
non_wram_hash! { QuakeSpellState {
    wram: [active_bolt_limit, pending_step, origin_x, origin_y, screen_shake_y],
    children: [],
    metadata: [],
} }
non_wram_hash! { EffectAngleScratchState {
    wram: [angles],
    children: [],
    metadata: [],
} }
