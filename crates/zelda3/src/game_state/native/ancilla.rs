//! Ancilla slot storage, WRAM aliases, and write-through access.

use super::sprites::{slot_fields, ActorDirection, FrameTimer, SlotWriter};
use crate::game_state::constants::{
    ANCILLA_A, ANCILLA_AUX_TIMER, ANCILLA_B, ANCILLA_DIRECTION, ANCILLA_FLOOR, ANCILLA_FLOOR2,
    ANCILLA_G, ANCILLA_H, ANCILLA_ITEM_TO_LINK, ANCILLA_K, ANCILLA_L, ANCILLA_NUMSPR,
    ANCILLA_OAM_IDX, ANCILLA_OBJPRIO, ANCILLA_R, ANCILLA_STEP, ANCILLA_S_PLAYER,
    ANCILLA_TILE_ATTRIBUTE, ANCILLA_TIMER, ANCILLA_TYPE, ANCILLA_T_PLAYER, ANCILLA_U,
    ANCILLA_WORK_BYTE_1, ANCILLA_WORK_BYTE_22, ANCILLA_WORK_BYTE_23, ANCILLA_WORK_BYTE_24,
    ANCILLA_WORK_BYTE_25, ANCILLA_WORK_BYTE_26, ANCILLA_WORK_BYTE_3, ANCILLA_WORK_BYTE_4,
    ANCILLA_X_HI, ANCILLA_X_LO, ANCILLA_X_SUBPIXEL, ANCILLA_X_VELOCITY, ANCILLA_Y_HI, ANCILLA_Y_LO,
    ANCILLA_Y_SUBPIXEL, ANCILLA_Y_VELOCITY, ANCILLA_Z, ANCILLA_Z_SUBPIXEL_PLAYER,
    ANCILLA_Z_VELOCITY, DOOR_DEBRIS_DIRECTION, DOOR_DEBRIS_X, DOOR_DEBRIS_Y,
};
use crate::game_state::native::ram_target::RamTarget;

pub(crate) const ANCILLA_SLOT_COUNT: usize = 10;

const ANCILLA_WORK_BASE: usize = ANCILLA_OBJPRIO;
const ANCILLA_WORK_END: usize = ANCILLA_NUMSPR + ANCILLA_SLOT_COUNT;
const ANCILLA_WORK_LEN: usize = ANCILLA_WORK_END - ANCILLA_WORK_BASE;
const ANCILLA_FIELD_BASES: &[usize] = &[
    ANCILLA_OBJPRIO,
    ANCILLA_U,
    ANCILLA_Z_VELOCITY,
    ANCILLA_Z,
    ANCILLA_Z_SUBPIXEL_PLAYER,
    ANCILLA_K,
    ANCILLA_L,
    ANCILLA_A,
    ANCILLA_B,
    ANCILLA_G,
    ANCILLA_WORK_BYTE_3,
    ANCILLA_WORK_BYTE_1,
    ANCILLA_S_PLAYER,
    ANCILLA_AUX_TIMER,
    // Door debris lives inside the ancilla RAM window on the hardware
    // ($03B6/$03BA/$03BE) and overlaps the aux timers and arr26; the bank
    // owns those cells so every alias is one byte.
    DOOR_DEBRIS_X,
    DOOR_DEBRIS_Y,
    DOOR_DEBRIS_DIRECTION,
    ANCILLA_H,
    ANCILLA_FLOOR2,
    ANCILLA_WORK_BYTE_23,
    ANCILLA_T_PLAYER,
    ANCILLA_WORK_BYTE_24,
    ANCILLA_TILE_ATTRIBUTE,
    ANCILLA_R,
    ANCILLA_WORK_BYTE_26,
    ANCILLA_WORK_BYTE_25,
    ANCILLA_WORK_BYTE_22,
    ANCILLA_WORK_BYTE_4,
    ANCILLA_Y_LO,
    ANCILLA_X_LO,
    ANCILLA_Y_HI,
    ANCILLA_X_HI,
    ANCILLA_Y_VELOCITY,
    ANCILLA_X_VELOCITY,
    ANCILLA_Y_SUBPIXEL,
    ANCILLA_X_SUBPIXEL,
    ANCILLA_TYPE,
    ANCILLA_STEP,
    ANCILLA_ITEM_TO_LINK,
    ANCILLA_TIMER,
    ANCILLA_DIRECTION,
    ANCILLA_FLOOR,
    ANCILLA_OAM_IDX,
    ANCILLA_NUMSPR,
];

slot_fields! {
    AncillaSlotsState, AncillaFields, AncillaRef, AncillaMut;
    ancilla_type => set_ancilla_type: ANCILLA_TYPE,
    x_low => set_x_low: ANCILLA_X_LO,
    x_high => set_x_high: ANCILLA_X_HI,
    y_low => set_y_low: ANCILLA_Y_LO,
    y_high => set_y_high: ANCILLA_Y_HI,
    x_velocity => set_x_velocity: ANCILLA_X_VELOCITY,
    y_velocity => set_y_velocity: ANCILLA_Y_VELOCITY,
    z_velocity => set_z_velocity: ANCILLA_Z_VELOCITY,
    x_subpixel => set_x_subpixel: ANCILLA_X_SUBPIXEL,
    y_subpixel => set_y_subpixel: ANCILLA_Y_SUBPIXEL,
    z => set_z: ANCILLA_Z,
    z_subpixel => set_z_subpixel: ANCILLA_Z_SUBPIXEL_PLAYER,
    item_to_link => set_item_to_link: ANCILLA_ITEM_TO_LINK,
    timer as FrameTimer => set_timer: ANCILLA_TIMER,
    floor => set_floor: ANCILLA_FLOOR,
    object_priority => set_object_priority: ANCILLA_OBJPRIO,
    u => set_u: ANCILLA_U,
    num_sprites => set_num_sprites: ANCILLA_NUMSPR,
    direction as ActorDirection => set_direction: ANCILLA_DIRECTION,
    step => set_step: ANCILLA_STEP,
    work_byte_4 => set_work_byte_4: ANCILLA_WORK_BYTE_4,
    oam_index => set_oam_index: ANCILLA_OAM_IDX,
    @shared {
        floor2 => set_floor2: ANCILLA_FLOOR2,
        tile_attribute => set_tile_attribute: ANCILLA_TILE_ATTRIBUTE,
        aux_timer as FrameTimer => set_aux_timer: ANCILLA_AUX_TIMER,
        work_byte_3 => set_work_byte_3: ANCILLA_WORK_BYTE_3,
        work_byte_1 => set_work_byte_1: ANCILLA_WORK_BYTE_1,
        s_player => set_s_player: ANCILLA_S_PLAYER,
        t_player => set_t_player: ANCILLA_T_PLAYER,
        a => set_a: ANCILLA_A,
        b => set_b: ANCILLA_B,
        l => set_l: ANCILLA_L,
        h => set_h: ANCILLA_H,
        k => set_k: ANCILLA_K,
        g => set_g: ANCILLA_G,
        r => set_r: ANCILLA_R,
        work_byte_22 => set_work_byte_22: ANCILLA_WORK_BYTE_22,
        work_byte_23 => set_work_byte_23: ANCILLA_WORK_BYTE_23,
        work_byte_24 => set_work_byte_24: ANCILLA_WORK_BYTE_24,
        work_byte_25 => set_work_byte_25: ANCILLA_WORK_BYTE_25,
        work_byte_26 => set_work_byte_26: ANCILLA_WORK_BYTE_26,
    }
}

/// ANCILLA_G slot 9 (0x394 + 9 = 0x39d) is the same byte as GAME_OVER_LETTER_CURSOR / the
/// hookshot effect index — a deliberate C memory overlap (ancilla_arr_g has 10 entries and the
/// last one doubles as the effect index). That byte is owned by messaging here (set via
/// set_effect_index, read raw at ancilla.rs during a boomerang/hookshot throw), so the ancilla
/// bulk projection must not touch it or it re-stamps a stale frame-start value over messaging's
/// mid-frame write (f358784).
const ANCILLA_G_SLOT9_HOOKSHOT_EFFECT: usize = ANCILLA_G + (ANCILLA_SLOT_COUNT - 1);

/// ANCILLA_R (0x3ea) is only a 5-slot array in the C (ancilla_arr_r[5], bounded below by
/// LINK_SOMETHING_WITH_HOOKSHOT 0x3e9 and above by LINK_FORCE_HOLD_SWORD_UP 0x3ef). Slots 5-9
/// (0x3ef-0x3f3) are FOREIGN Link/game vars — LINK_FORCE_HOLD_SWORD_UP, FLUTE_COUNTDOWN,
/// MOVING_FLOOR_BG_CHECK_FLAGS, and LINK_ON_CONVEYOR_BELT (0x3f3 == ANCILLA_R+9). Projecting our
/// stale R[5..9] over them re-stamps mid-frame writes (f843633: the spin-charge ancilla in slot 9
/// re-stamped 0x3f3 with the stale conveyor value after link-main cleared it). Same overlap class
/// as ANCILLA_G[9] (f358784).
const ANCILLA_R_REAL_SLOT_COUNT: usize = 5;
fn is_ancilla_r_overflow(offset: usize) -> bool {
    (ANCILLA_R + ANCILLA_R_REAL_SLOT_COUNT..ANCILLA_R + ANCILLA_SLOT_COUNT).contains(&offset)
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(from = "AncillaSlotImage", into = "AncillaSlotImage")]
pub(crate) struct AncillaSlotsState {
    slots: [AncillaFields; ANCILLA_SLOT_COUNT],
    shared: [u8; ANCILLA_R + ANCILLA_SLOT_COUNT - ANCILLA_K],
}

impl Default for AncillaSlotsState {
    fn default() -> Self {
        Self {
            slots: std::array::from_fn(|_| AncillaFields::default()),
            shared: [0; ANCILLA_R + ANCILLA_SLOT_COUNT - ANCILLA_K],
        }
    }
}

// Preserve the existing serialized byte window, including the gaps between fields.
#[derive(serde::Serialize, serde::Deserialize)]
struct AncillaSlotImage {
    work: Vec<u8>,
}

impl From<AncillaSlotImage> for AncillaSlotsState {
    fn from(image: AncillaSlotImage) -> Self {
        Self::read(|offset| {
            image
                .work
                .get(offset - ANCILLA_WORK_BASE)
                .copied()
                .unwrap_or(0)
        })
    }
}

impl From<AncillaSlotsState> for AncillaSlotImage {
    fn from(state: AncillaSlotsState) -> Self {
        let mut work = vec![0; ANCILLA_WORK_LEN];
        for (base, slot) in AncillaSlotsState::fields() {
            work[base + slot - ANCILLA_WORK_BASE] = state.byte(slot, base);
        }
        Self { work }
    }
}

fn owned(offset: usize) -> bool {
    offset != ANCILLA_G_SLOT9_HOOKSHOT_EFFECT && !is_ancilla_r_overflow(offset)
}

impl AncillaSlotsState {
    fn fields() -> impl Iterator<Item = (usize, usize)> {
        ANCILLA_FIELD_BASES
            .iter()
            .map(|&base| (base, ANCILLA_SLOT_COUNT))
            .flat_map(|(base, width)| (0..width).map(move |slot| (base, slot)))
    }

    fn read(byte: impl Fn(usize) -> u8) -> Self {
        let mut state = Self::default();
        for (base, slot) in Self::fields() {
            if owned(base + slot) {
                state.set_byte(slot, base, byte(base + slot));
            }
        }
        state
    }

    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self::read(|offset| ram.get(offset).copied().unwrap_or(0))
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        for (base, slot) in Self::fields() {
            if owned(base + slot) {
                ram.write_byte(base + slot, self.byte(slot, base));
            }
        }
    }

    pub(crate) fn shared_byte(&self, offset: usize) -> u8 {
        self.shared[offset - ANCILLA_K]
    }

    pub(crate) fn set_shared_byte(&mut self, offset: usize, value: u8) {
        self.shared[offset - ANCILLA_K] = value;
    }

    pub(crate) fn shared_word(&self, offset: usize) -> u16 {
        u16::from_le_bytes([self.shared_byte(offset), self.shared_byte(offset + 1)])
    }
}

impl SlotWriter for AncillaMut<'_> {
    fn byte(&self, base: usize) -> u8 {
        self.state.byte(self.slot, base)
    }

    fn set_byte(&mut self, base: usize, value: u8) {
        let offset = base + self.slot;

        self.state.set_byte(self.slot, base, value);
        if owned(offset) {
            self.ram[offset] = value;
        }
    }
}

impl AncillaRef<'_> {
    pub(crate) fn is_active(&self) -> bool {
        self.ancilla_type != 0
    }

    pub(crate) fn ab_word(&self) -> u16 {
        u16::from(self.a()) | (u16::from(self.b()) << 8)
    }

    pub(crate) fn a_word(&self) -> u16 {
        self.bank.shared_word(ANCILLA_A + self.slot)
    }
}

impl AncillaMut<'_> {
    pub(crate) fn increment_ancilla_type(&mut self) -> u8 {
        self.add_byte(ANCILLA_TYPE, 1)
    }

    pub(crate) fn clear(&mut self) {
        self.set_ancilla_type(0);
    }

    pub(crate) fn set_x(&mut self, value: u16) {
        self.set_position(ANCILLA_X_LO, ANCILLA_X_HI, value);
    }

    pub(crate) fn set_y(&mut self, value: u16) {
        self.set_position(ANCILLA_Y_LO, ANCILLA_Y_HI, value);
    }

    pub(crate) fn x_velocity(&self) -> u8 {
        self.byte(ANCILLA_X_VELOCITY)
    }

    pub(crate) fn y_velocity(&self) -> u8 {
        self.byte(ANCILLA_Y_VELOCITY)
    }

    pub(crate) fn add_x_velocity(&mut self, value: u8) -> u8 {
        self.add_byte(ANCILLA_X_VELOCITY, value)
    }

    pub(crate) fn add_y_velocity(&mut self, value: u8) -> u8 {
        self.add_byte(ANCILLA_Y_VELOCITY, value)
    }

    pub(crate) fn subtract_y_velocity(&mut self, value: u8) {
        self.subtract_byte(ANCILLA_Y_VELOCITY, value);
    }

    pub(crate) fn negate_x_velocity(&mut self) {
        self.set_byte(
            ANCILLA_X_VELOCITY,
            self.byte(ANCILLA_X_VELOCITY).wrapping_neg(),
        );
    }

    pub(crate) fn negate_y_velocity(&mut self) {
        self.set_byte(
            ANCILLA_Y_VELOCITY,
            self.byte(ANCILLA_Y_VELOCITY).wrapping_neg(),
        );
    }

    pub(crate) fn add_z_velocity(&mut self, value: u8) {
        self.add_byte(ANCILLA_Z_VELOCITY, value);
    }

    pub(crate) fn tick_z_velocity(&mut self) -> u8 {
        self.subtract_byte(ANCILLA_Z_VELOCITY, 1)
    }

    pub(crate) fn move_x(&mut self) {
        self.move_axis24(
            ANCILLA_X_SUBPIXEL,
            ANCILLA_X_LO,
            ANCILLA_X_HI,
            ANCILLA_X_VELOCITY,
        );
    }

    pub(crate) fn move_y(&mut self) {
        self.move_axis24(
            ANCILLA_Y_SUBPIXEL,
            ANCILLA_Y_LO,
            ANCILLA_Y_HI,
            ANCILLA_Y_VELOCITY,
        );
    }

    pub(crate) fn move_z(&mut self) {
        self.move_axis16(ANCILLA_Z_SUBPIXEL_PLAYER, ANCILLA_Z, ANCILLA_Z_VELOCITY);
    }

    pub(crate) fn advance_item_to_link(&mut self) -> u8 {
        self.add_byte(ANCILLA_ITEM_TO_LINK, 1)
    }

    pub(crate) fn add_item_to_link(&mut self, value: u8) {
        self.add_byte(ANCILLA_ITEM_TO_LINK, value);
    }

    pub(crate) fn retreat_item_to_link(&mut self) -> u8 {
        self.subtract_byte(ANCILLA_ITEM_TO_LINK, 1)
    }

    pub(crate) fn toggle_item_to_link_bit0(&mut self) -> u8 {
        self.xor_byte(ANCILLA_ITEM_TO_LINK, 1)
    }

    pub(crate) fn tick_timer(&mut self) -> u8 {
        self.subtract_byte(ANCILLA_TIMER, 1)
    }

    pub(crate) fn xor_object_priority(&mut self, value: u8) {
        self.xor_byte(ANCILLA_OBJPRIO, value);
    }

    pub(crate) fn or_direction(&mut self, value: u8) {
        self.or_byte(ANCILLA_DIRECTION, value);
    }

    pub(crate) fn and_direction(&mut self, value: u8) {
        self.and_byte(ANCILLA_DIRECTION, value);
    }

    pub(crate) fn advance_step(&mut self) -> u8 {
        self.add_byte(ANCILLA_STEP, 1)
    }

    pub(crate) fn add_step(&mut self, value: u8) {
        self.add_byte(ANCILLA_STEP, value);
    }

    pub(crate) fn retreat_step(&mut self) -> u8 {
        self.subtract_byte(ANCILLA_STEP, 1)
    }

    pub(crate) fn add_aux_timer(&mut self, value: u8) {
        self.add_byte(ANCILLA_AUX_TIMER, value);
    }

    pub(crate) fn tick_aux_timer(&mut self) -> u8 {
        self.subtract_byte(ANCILLA_AUX_TIMER, 1)
    }

    pub(crate) fn add_work_byte_3(&mut self, value: u8) {
        self.add_byte(ANCILLA_WORK_BYTE_3, value);
    }

    pub(crate) fn subtract_work_byte_1(&mut self, value: u8) {
        self.subtract_byte(ANCILLA_WORK_BYTE_1, value);
    }

    pub(crate) fn advance_a(&mut self) -> u8 {
        self.add_byte(ANCILLA_A, 1)
    }

    pub(crate) fn set_a_word(&mut self, value: u16) {
        let [lo, hi] = value.to_le_bytes();
        self.set_a(lo);
        self.set_byte(ANCILLA_A + 1, hi);
    }

    pub(crate) fn advance_l(&mut self) -> u8 {
        self.add_byte(ANCILLA_L, 1)
    }

    pub(crate) fn add_l(&mut self, value: u8) {
        self.add_byte(ANCILLA_L, value);
    }

    pub(crate) fn retreat_l(&mut self) -> u8 {
        self.subtract_byte(ANCILLA_L, 1)
    }

    pub(crate) fn toggle_k_bit0(&mut self) -> u8 {
        self.xor_byte(ANCILLA_K, 1)
    }

    pub(crate) fn advance_k(&mut self) -> u8 {
        self.add_byte(ANCILLA_K, 1)
    }

    pub(crate) fn add_k(&mut self, value: u8) {
        self.add_byte(ANCILLA_K, value);
    }

    pub(crate) fn retreat_k(&mut self) -> u8 {
        self.subtract_byte(ANCILLA_K, 1)
    }

    pub(crate) fn tick_k(&mut self) -> u8 {
        self.subtract_byte(ANCILLA_K, 1)
    }

    pub(crate) fn subtract_g(&mut self, value: u8) {
        self.subtract_byte(ANCILLA_G, value);
    }

    pub(crate) fn tick_g(&mut self) -> u8 {
        self.subtract_byte(ANCILLA_G, 1)
    }

    pub(crate) fn add_r(&mut self, value: u8) {
        self.add_byte(ANCILLA_R, value);
    }

    pub(crate) fn tick_s_player(&mut self) -> u8 {
        self.subtract_byte(ANCILLA_S_PLAYER, 1)
    }

    pub(crate) fn subtract_u(&mut self, value: u8) {
        self.subtract_byte(ANCILLA_U, value);
    }

    pub(crate) fn advance_work_byte_1_mod4(&mut self) -> u8 {
        self.add_work_byte_1_mod4(1)
    }

    pub(crate) fn add_work_byte_1_mod4(&mut self, value: u8) -> u8 {
        let next = self.byte(ANCILLA_WORK_BYTE_1).wrapping_add(value) & 3;
        self.set_work_byte_1(next);
        next
    }

    pub(crate) fn tick_work_byte_3(&mut self) -> u8 {
        self.subtract_byte(ANCILLA_WORK_BYTE_3, 1)
    }

    pub(crate) fn advance_work_byte_3(&mut self) -> u8 {
        self.add_byte(ANCILLA_WORK_BYTE_3, 1)
    }

    pub(crate) fn subtract_work_byte_4(&mut self, value: u8) {
        self.subtract_byte(ANCILLA_WORK_BYTE_4, value);
    }

    pub(crate) fn subtract_work_byte_22(&mut self, value: u8) {
        self.subtract_byte(ANCILLA_WORK_BYTE_22, value);
    }

    pub(crate) fn add_work_byte_23(&mut self, value: u8) {
        self.add_byte(ANCILLA_WORK_BYTE_23, value);
    }

    pub(crate) fn add_work_byte_24(&mut self, value: u8) {
        self.add_byte(ANCILLA_WORK_BYTE_24, value);
    }

    pub(crate) fn advance_work_byte_25(&mut self) -> u8 {
        self.add_byte(ANCILLA_WORK_BYTE_25, 1)
    }

    pub(crate) fn retreat_work_byte_25(&mut self) -> u8 {
        self.subtract_byte(ANCILLA_WORK_BYTE_25, 1)
    }

    pub(crate) fn advance_work_byte_4(&mut self) -> u8 {
        self.add_byte(ANCILLA_WORK_BYTE_4, 1)
    }
}

// State-v2 audit: cartridge fields (including targeted/mode-gated writes)
// are covered by wram_image; recurse only to classify native children.
non_wram_hash! { AncillaSlotsState {
    wram: [slots, shared],
    children: [],
    metadata: [],
} }
