//! Live sprite fields, shared slot operations, boss home positions, and cached sprites.

use super::*;

/// These bytes can hold actor-specific phases and sentinel values too.
/// Keep every bit on import, including values outside the cardinal directions.
macro_rules! actor_byte {
    ($name:ident, $raw:ident) => {
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
        pub(crate) struct $name(u8);

        impl $name {
            pub(crate) fn $raw(self) -> u8 {
                self.0
            }
        }

        impl From<u8> for $name {
            fn from(value: u8) -> Self {
                Self(value)
            }
        }

        impl From<$name> for u8 {
            fn from(value: $name) -> Self {
                value.0
            }
        }
    };
}

actor_byte!(FrameTimer, remaining);
actor_byte!(ActorDirection, raw);
actor_byte!(SpriteOamFlags, bits);

impl FrameTimer {
    pub(crate) fn expired(self) -> bool {
        self.0 == 0
    }
    pub(crate) fn is_active(self) -> bool {
        self.0 != 0
    }
}

impl ActorDirection {
    pub(crate) fn index(self) -> usize {
        usize::from(self.0)
    }
    pub(crate) fn opposite(self) -> u8 {
        self.0 ^ 1
    }
}

impl SpriteOamFlags {
    pub(crate) fn without_flips(self) -> u8 {
        self.0 & 0x3f
    }
    pub(crate) fn flips(self) -> u8 {
        self.0 & 0xc0
    }
}

/// Each ordinary byte has one native field. Shared bytes keep a single
/// addressable home because several different slots can name the same byte.
/// The read handle borrows the fields. Only the write handle updates WRAM.
macro_rules! slot_fields {
    (@type) => { u8 };
    (@type $ty:ident) => { $ty };
    ($bank:ident, $fields:ident, $view:ident, $writer:ident;
     $( $field:ident $(as $ty:ident)? => $set:ident: $base:ident, )*
     @shared { $( $alias:ident $(as $alias_ty:ident)? => $set_alias:ident: $shared:ident, )* }
    ) => {
        #[derive(Clone, Debug, Default, PartialEq, Eq)]
        pub(crate) struct $fields {
            $(pub(crate) $field: slot_fields!(@type $($ty)?),)*
        }

        pub(crate) struct $view<'a> {
            bank: &'a $bank,
            slot: usize,
        }

        impl std::ops::Deref for $view<'_> {
            type Target = $fields;

            fn deref(&self) -> &Self::Target {
                &self.bank.slots[self.slot]
            }
        }

        impl $view<'_> {
            $(pub(crate) fn $alias(&self) -> slot_fields!(@type $($alias_ty)?) {
                self.bank.shared_byte($shared + self.slot).into()
            })*

            pub(crate) fn x(&self) -> u16 {
                u16::from_le_bytes([self.x_low, self.x_high])
            }

            pub(crate) fn y(&self) -> u16 {
                u16::from_le_bytes([self.y_low, self.y_high])
            }
        }

        impl $bank {
            pub(crate) fn slot(&self, slot: usize) -> $view<'_> {
                $view { bank: self, slot }
            }

            pub(crate) fn slot_mut<'a>(&'a mut self, ram: &'a mut [u8], slot: usize) -> $writer<'a> {
                $writer { state: self, ram, slot }
            }

            fn byte(&self, slot: usize, base: usize) -> u8 {
                match base {
                    $($base => self.slots[slot].$field.into(),)*
                    _ => self.shared_byte(base + slot),
                }
            }

            fn set_byte(&mut self, slot: usize, base: usize, value: u8) {
                match base {
                    $($base => self.slots[slot].$field = value.into(),)*
                    _ => self.set_shared_byte(base + slot, value),
                }
            }
        }

        pub(crate) struct $writer<'a> {
            state: &'a mut $bank,
            ram: &'a mut [u8],
            slot: usize,
        }

        impl $writer<'_> {
            pub(crate) fn set_xy(&mut self, x: u16, y: u16) {
                self.set_x(x);
                self.set_y(y);
            }

            pub(crate) fn set_velocity_xy(&mut self, x: u8, y: u8) {
                self.set_x_velocity(x);
                self.set_y_velocity(y);
            }

            // Some callers write Y first. Keep that order in the WRAM mirror too.
            pub(crate) fn set_velocity_yx(&mut self, y: u8, x: u8) {
                self.set_y_velocity(y);
                self.set_x_velocity(x);
            }


            $(pub(crate) fn $set(&mut self, value: u8) {
                self.set_byte($base, value);
            })*
            $(pub(crate) fn $set_alias(&mut self, value: u8) {
                self.set_byte($shared, value);
            })*
        }
    };
}
pub(crate) use slot_fields;

/// Shared sprite and effect arithmetic. Preserve the byte order of the
/// 8.8 / 8.16 fixed-point axis moves the ROM performs with `ADC` chains.
pub(crate) trait SlotWriter {
    fn byte(&self, offset: usize) -> u8;
    fn set_byte(&mut self, offset: usize, value: u8);

    fn add_byte(&mut self, base: usize, value: u8) -> u8 {
        let next = self.byte(base).wrapping_add(value);
        self.set_byte(base, next);
        next
    }

    fn subtract_byte(&mut self, base: usize, value: u8) -> u8 {
        self.add_byte(base, value.wrapping_neg())
    }

    fn xor_byte(&mut self, base: usize, value: u8) -> u8 {
        let next = self.byte(base) ^ value;
        self.set_byte(base, next);
        next
    }

    fn and_byte(&mut self, base: usize, value: u8) {
        self.set_byte(base, self.byte(base) & value);
    }

    fn or_byte(&mut self, base: usize, value: u8) {
        self.set_byte(base, self.byte(base) | value);
    }

    fn set_position(&mut self, low: usize, high: usize, value: u16) {
        let [lo, hi] = value.to_le_bytes();
        self.set_byte(low, lo);
        self.set_byte(high, hi);
    }

    fn move_axis24(
        &mut self,
        subpixel_offset: usize,
        low_offset: usize,
        high_offset: usize,
        velocity_offset: usize,
    ) {
        let pos = u32::from(self.byte(subpixel_offset))
            | (u32::from(self.byte(low_offset)) << 8)
            | (u32::from(self.byte(high_offset)) << 16);
        let delta = ((self.byte(velocity_offset) as i8 as i32) << 4) as u32;
        let moved = pos.wrapping_add(delta);
        self.set_byte(subpixel_offset, moved as u8);
        self.set_byte(low_offset, (moved >> 8) as u8);
        self.set_byte(high_offset, (moved >> 16) as u8);
    }

    fn move_axis16(&mut self, subpixel_offset: usize, offset: usize, velocity_offset: usize) {
        let pos = (u16::from(self.byte(offset)) << 8) | u16::from(self.byte(subpixel_offset));
        let delta = ((self.byte(velocity_offset) as i8 as i32) << 4) as u16;
        let moved = pos.wrapping_add(delta);
        self.set_byte(subpixel_offset, moved as u8);
        self.set_byte(offset, (moved >> 8) as u8);
    }
}

slot_fields! {
    SpriteSlotsState, SpriteFields, SpriteRef, SpriteMut;
    sprite_type => set_sprite_type: SPRITE_TYPE,
    state => set_state: SPRITE_STATE,
    x_low => set_x_low: SPRITE_X_LO,
    x_high => set_x_high: SPRITE_X_HI,
    y_low => set_y_low: SPRITE_Y_LO,
    y_high => set_y_high: SPRITE_Y_HI,
    x_velocity => set_x_velocity: SPRITE_X_VELOCITY,
    y_velocity => set_y_velocity: SPRITE_Y_VELOCITY,
    z_velocity => set_z_velocity: SPRITE_Z_VELOCITY,
    x_recoil => set_x_recoil: SPRITE_X_RECOIL,
    y_recoil => set_y_recoil: SPRITE_Y_RECOIL,
    x_subpixel => set_x_subpixel: SPRITE_X_SUBPIXEL,
    y_subpixel => set_y_subpixel: SPRITE_Y_SUBPIXEL,
    z => set_z: SPRITE_Z,
    z_subpixel => set_z_subpixel: SPRITE_Z_SUBPIXEL,
    ai_state => set_ai_state: SPRITE_AI_STATE,
    a => set_a: SPRITE_A,
    c => set_c: SPRITE_C,
    b => set_b: SPRITE_B,
    e => set_e: SPRITE_E,
    f => set_f: SPRITE_F,
    g => set_g: SPRITE_G,
    graphics => set_graphics: SPRITE_GRAPHICS,
    direction as ActorDirection => set_direction: SPRITE_D,
    subtype => set_subtype: SPRITE_SUBTYPE,
    delay_main as FrameTimer => set_delay_main: SPRITE_DELAY_MAIN,
    delay_aux1 as FrameTimer => set_delay_aux1: SPRITE_DELAY_AUX1,
    delay_aux4 as FrameTimer => set_delay_aux4: SPRITE_DELAY_AUX4,
    delay_aux2 as FrameTimer => set_delay_aux2: SPRITE_DELAY_AUX2,
    flags2 => set_flags2: SPRITE_FLAGS2,
    flags => set_flags: SPRITE_FLAGS,
    flags3 => set_flags3: SPRITE_FLAGS3,
    wall_collision => set_wall_collision: SPRITE_WALL_COLLISION,
    anim_clock => set_anim_clock: SPRITE_ANIM_CLOCK,
    delay_aux3 as FrameTimer => set_delay_aux3: SPRITE_DELAY_AUX3,
    flags4 => set_flags4: SPRITE_FLAGS4,
    flags5 => set_flags5: SPRITE_FLAGS5,
    health => set_health: SPRITE_HEALTH,
    hit_timer as FrameTimer => set_hit_timer: SPRITE_HIT_TIMER,
    pause => set_pause: SPRITE_PAUSE,
    stunned => set_stunned: SPRITE_STUNNED,
    ignore_projectile => set_ignore_projectile: SPRITE_IGNORE_PROJECTILE,
    draw_work_byte_2 => set_draw_work_byte_2: SPRITE_DRAW_WORK_BYTE_2,
    deflection_bits => set_deflection_bits: SPRITE_DEFL_BITS,
    bump_damage => set_bump_damage: SPRITE_BUMP_DAMAGE,
    incoming_damage => set_incoming_damage: SPRITE_INCOMING_DAMAGE,
    floor => set_floor: SPRITE_FLOOR,
    room => set_room: SPRITE_ROOM,
    die_action => set_die_action: SPRITE_DIE_ACTION,
    draw_i => set_draw_i: SPRITE_DRAW_I,
    draw_work_byte_3 => set_draw_work_byte_3: SPRITE_DRAW_WORK_BYTE_3,
    draw_work_byte_4 => set_draw_work_byte_4: SPRITE_DRAW_WORK_BYTE_4,
    draw_work_byte_5 => set_draw_work_byte_5: SPRITE_DRAW_WORK_BYTE_5,
    draw_work_byte_1 => set_draw_work_byte_1: SPRITE_DRAW_WORK_BYTE_1,
    head_direction => set_head_direction: SPRITE_HEAD_DIR,
    oam_flags as SpriteOamFlags => set_oam_flags: SPRITE_OAM_FLAGS,
    object_priority => set_object_priority: SPRITE_OBJ_PRIO,
    subtype2 => set_subtype2: SPRITE_SUBTYPE2,
    @shared {
        n => set_n: SPRITE_N,
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(from = "SpriteSlotImage", into = "SpriteSlotImage")]
pub(crate) struct SpriteSlotsState {
    pub(super) slots: [SpriteFields; SPRITE_SLOT_COUNT],
    pub(super) shared: [u8; 2 * SPRITE_SLOT_COUNT],
}

impl Default for SpriteSlotsState {
    fn default() -> Self {
        Self {
            slots: std::array::from_fn(|_| SpriteFields::default()),
            shared: [0; 2 * SPRITE_SLOT_COUNT],
        }
    }
}

// Preserve the existing serialized byte window, including the gaps between fields.
#[derive(serde::Serialize, serde::Deserialize)]
struct SpriteSlotImage {
    work: Vec<u8>,
}

impl From<SpriteSlotImage> for SpriteSlotsState {
    fn from(image: SpriteSlotImage) -> Self {
        Self::read(|offset| {
            image
                .work
                .get(offset - SPRITE_SLOTS_WORK_BASE)
                .copied()
                .unwrap_or(0)
        })
    }
}

impl From<SpriteSlotsState> for SpriteSlotImage {
    fn from(state: SpriteSlotsState) -> Self {
        let mut work = vec![0; SPRITE_SLOTS_WORK_LEN];
        for (base, slot) in SpriteSlotsState::fields() {
            work[base + slot - SPRITE_SLOTS_WORK_BASE] = state.byte(slot, base);
        }
        Self { work }
    }
}

impl SpriteSlotsState {
    fn fields() -> impl Iterator<Item = (usize, usize)> {
        SPRITE_SLOTS_FIELD_RANGES
            .iter()
            .copied()
            .flat_map(|(base, width)| (0..width).map(move |slot| (base, slot)))
    }

    fn read(byte: impl Fn(usize) -> u8) -> Self {
        let mut state = Self::default();
        for (base, slot) in Self::fields() {
            state.set_byte(slot, base, byte(base + slot));
        }
        state
    }

    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self::read(|offset| ram.get(offset).copied().unwrap_or(0))
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        for (base, slot) in Self::fields() {
            ram.write_byte(base + slot, self.byte(slot, base));
        }
    }

    pub(crate) fn shared_byte(&self, offset: usize) -> u8 {
        self.shared[offset - SPRITE_N]
    }

    pub(crate) fn set_shared_byte(&mut self, offset: usize, value: u8) {
        self.shared[offset - SPRITE_N] = value;
    }

    pub(crate) fn shared_word(&self, offset: usize) -> u16 {
        u16::from_le_bytes([self.shared_byte(offset), self.shared_byte(offset + 1)])
    }
}

impl SlotWriter for SpriteMut<'_> {
    fn byte(&self, base: usize) -> u8 {
        self.state.byte(self.slot, base)
    }

    fn set_byte(&mut self, base: usize, value: u8) {
        let offset = base + self.slot;
        crate::types::ww_check(offset, 1, "SpriteSlotsState::set_byte_at", u32::from(value));
        self.state.set_byte(self.slot, base, value);
        self.ram[offset] = value;
    }
}

impl<'a> SpriteRef<'a> {
    /// The Somaria platform and pipe travellers keep their last pipe tile in
    /// the E slot; after an endpoint the original parks a direction there,
    /// which imports as a non-pipe identity and forces a fresh probe.
    pub(crate) fn somaria_pipe(&self) -> NativeTile {
        NativeTile::from_cartridge(self.e)
    }
}

impl<'a> SpriteMut<'a> {
    pub(crate) fn set_somaria_pipe(&mut self, tile: NativeTile) {
        self.set_e(tile.cartridge_attribute());
    }
}

impl SpriteRef<'_> {
    // Indoor byte IDs and outdoor word IDs share the same 32 bytes.
    pub(crate) fn n_word(&self) -> u16 {
        self.bank.shared_word(SPRITE_N + self.slot * 2)
    }
}

pub(super) const SPRITE_PREP_RUNTIME_STATE_SOURCE_ORDER: [usize; 40] = [
    SPRITE_PAUSE,
    SPRITE_E,
    SPRITE_X_VELOCITY,
    SPRITE_Y_VELOCITY,
    SPRITE_Z_VELOCITY,
    SPRITE_X_SUBPIXEL,
    SPRITE_Y_SUBPIXEL,
    SPRITE_Z_SUBPIXEL,
    SPRITE_AI_STATE,
    SPRITE_GRAPHICS,
    SPRITE_D,
    SPRITE_DELAY_MAIN,
    SPRITE_DELAY_AUX1,
    SPRITE_DELAY_AUX2,
    SPRITE_DELAY_AUX4,
    SPRITE_HEAD_DIR,
    SPRITE_ANIM_CLOCK,
    SPRITE_G,
    SPRITE_HIT_TIMER,
    SPRITE_WALL_COLLISION,
    SPRITE_Z,
    SPRITE_HEALTH,
    SPRITE_F,
    SPRITE_X_RECOIL,
    SPRITE_Y_RECOIL,
    SPRITE_A,
    SPRITE_B,
    SPRITE_C,
    SPRITE_DRAW_WORK_BYTE_2,
    SPRITE_SUBTYPE2,
    SPRITE_IGNORE_PROJECTILE,
    SPRITE_OBJ_PRIO,
    SPRITE_OAM_FLAGS,
    SPRITE_STUNNED,
    SPRITE_INCOMING_DAMAGE,
    SPRITE_DRAW_WORK_BYTE_3,
    SPRITE_DRAW_WORK_BYTE_4,
    SPRITE_DRAW_WORK_BYTE_5,
    SPRITE_DRAW_WORK_BYTE_1,
    SPRITE_DRAW_I,
];

impl SpriteMut<'_> {
    pub(crate) fn view(&self) -> SpriteRef<'_> {
        self.state.slot(self.slot)
    }

    pub(crate) fn increment_state(&mut self) {
        self.add_byte(SPRITE_STATE, 1);
    }

    pub(crate) fn clear(&mut self) {
        self.set_state(0);
    }

    pub(crate) fn x_velocity(&self) -> u8 {
        self.byte(SPRITE_X_VELOCITY)
    }

    pub(crate) fn y_velocity(&self) -> u8 {
        self.byte(SPRITE_Y_VELOCITY)
    }

    pub(crate) fn add_x_velocity(&mut self, value: u8) {
        self.add_byte(SPRITE_X_VELOCITY, value);
    }

    pub(crate) fn add_y_velocity(&mut self, value: u8) {
        self.add_byte(SPRITE_Y_VELOCITY, value);
    }

    pub(crate) fn subtract_x_velocity(&mut self, value: u8) {
        self.subtract_byte(SPRITE_X_VELOCITY, value);
    }

    pub(crate) fn subtract_y_velocity(&mut self, value: u8) {
        self.subtract_byte(SPRITE_Y_VELOCITY, value);
    }

    pub(crate) fn xor_x_velocity(&mut self, value: u8) {
        self.xor_byte(SPRITE_X_VELOCITY, value);
    }

    pub(crate) fn xor_y_velocity(&mut self, value: u8) {
        self.xor_byte(SPRITE_Y_VELOCITY, value);
    }

    pub(crate) fn increment_ai_state(&mut self) {
        self.add_byte(SPRITE_AI_STATE, 1);
    }

    pub(crate) fn decrement_ai_state(&mut self) {
        self.subtract_byte(SPRITE_AI_STATE, 1);
    }

    pub(crate) fn add_ai_state(&mut self, value: u8) {
        self.add_byte(SPRITE_AI_STATE, value);
    }

    pub(crate) fn tick_delays_before_hit(&mut self) {
        for base in [
            SPRITE_DELAY_MAIN,
            SPRITE_DELAY_AUX1,
            SPRITE_DELAY_AUX2,
            SPRITE_DELAY_AUX3,
        ] {
            let delay = self.state.byte(self.slot, base);
            if delay != 0 {
                self.set_byte(base, delay - 1);
            }
        }
    }

    pub(crate) fn tick_delay_after_hit(&mut self) {
        let delay = self.byte(SPRITE_DELAY_AUX4);
        if delay != 0 {
            self.set_delay_aux4(delay - 1);
        }
    }

    pub(crate) fn increment_delay_main(&mut self) {
        self.add_byte(SPRITE_DELAY_MAIN, 1);
    }

    pub(crate) fn add_delay_main(&mut self, value: u8) {
        self.add_byte(SPRITE_DELAY_MAIN, value);
    }

    pub(crate) fn subtract_delay_main(&mut self, value: u8) {
        self.subtract_byte(SPRITE_DELAY_MAIN, value);
    }

    pub(crate) fn increment_graphics(&mut self) {
        self.add_byte(SPRITE_GRAPHICS, 1);
    }

    pub(crate) fn add_graphics(&mut self, value: u8) {
        self.add_byte(SPRITE_GRAPHICS, value);
    }

    pub(crate) fn decrement_graphics(&mut self) {
        self.subtract_byte(SPRITE_GRAPHICS, 1);
    }

    pub(crate) fn xor_graphics(&mut self, value: u8) {
        self.xor_byte(SPRITE_GRAPHICS, value);
    }

    pub(crate) fn add_direction(&mut self, value: u8) {
        self.add_byte(SPRITE_D, value);
    }

    pub(crate) fn and_direction(&mut self, value: u8) {
        self.and_byte(SPRITE_D, value);
    }

    pub(crate) fn increment_direction(&mut self) {
        self.add_byte(SPRITE_D, 1);
    }

    pub(crate) fn xor_direction(&mut self, value: u8) {
        self.xor_byte(SPRITE_D, value);
    }

    pub(crate) fn and_oam_flags(&mut self, value: u8) {
        self.and_byte(SPRITE_OAM_FLAGS, value);
    }

    pub(crate) fn xor_oam_flags(&mut self, value: u8) {
        self.xor_byte(SPRITE_OAM_FLAGS, value);
    }

    pub(crate) fn or_oam_flags(&mut self, value: u8) {
        self.or_byte(SPRITE_OAM_FLAGS, value);
    }

    pub(crate) fn increment_a(&mut self) {
        self.add_byte(SPRITE_A, 1);
    }

    pub(crate) fn add_a(&mut self, value: u8) {
        self.add_byte(SPRITE_A, value);
    }

    pub(crate) fn decrement_a(&mut self) {
        self.subtract_byte(SPRITE_A, 1);
    }

    pub(crate) fn subtract_a(&mut self, value: u8) {
        self.subtract_byte(SPRITE_A, value);
    }

    pub(crate) fn xor_a(&mut self, value: u8) {
        self.xor_byte(SPRITE_A, value);
    }

    pub(crate) fn increment_head_direction(&mut self) {
        self.add_byte(SPRITE_HEAD_DIR, 1);
    }

    pub(crate) fn add_head_direction(&mut self, value: u8) {
        self.add_byte(SPRITE_HEAD_DIR, value);
    }

    pub(crate) fn decrement_head_direction(&mut self) {
        self.subtract_byte(SPRITE_HEAD_DIR, 1);
    }

    pub(crate) fn increment_head_direction_mod16(&mut self) {
        let next = self.byte(SPRITE_HEAD_DIR).wrapping_add(1) & 15;
        self.set_byte(SPRITE_HEAD_DIR, next);
    }

    pub(crate) fn set_x(&mut self, value: u16) {
        self.set_position(SPRITE_X_LO, SPRITE_X_HI, value);
    }

    pub(crate) fn set_y(&mut self, value: u16) {
        self.set_position(SPRITE_Y_LO, SPRITE_Y_HI, value);
    }

    pub(crate) fn add_subtype2(&mut self, value: u8) {
        self.add_byte(SPRITE_SUBTYPE2, value);
    }

    pub(crate) fn increment_subtype2(&mut self) {
        self.add_byte(SPRITE_SUBTYPE2, 1);
    }

    pub(crate) fn increment_ignore_projectile(&mut self) {
        self.add_byte(SPRITE_IGNORE_PROJECTILE, 1);
    }

    pub(crate) fn apply_gravity(&mut self, value: u8) {
        self.subtract_byte(SPRITE_Z_VELOCITY, value);
    }

    pub(crate) fn add_x_low(&mut self, value: u8) {
        self.add_byte(SPRITE_X_LO, value);
    }

    pub(crate) fn or_flags3(&mut self, value: u8) {
        self.or_byte(SPRITE_FLAGS3, value);
    }

    pub(crate) fn add_b(&mut self, value: u8) {
        self.add_byte(SPRITE_B, value);
    }

    pub(crate) fn add_g(&mut self, value: u8) {
        self.add_byte(SPRITE_G, value);
    }

    pub(crate) fn and_flags3(&mut self, value: u8) {
        self.and_byte(SPRITE_FLAGS3, value);
    }

    pub(crate) fn set_n_word(&mut self, value: u16) {
        let offset = SPRITE_N + self.slot * 2;
        for (address, byte) in [offset, offset + 1].into_iter().zip(value.to_le_bytes()) {
            crate::types::ww_check(address, 1, "SpriteSlotsState::set_byte_at", u32::from(byte));
            self.state.set_shared_byte(address, byte);
            self.ram[address] = byte;
        }
    }

    pub(crate) fn or_object_priority(&mut self, value: u8) {
        self.or_byte(SPRITE_OBJ_PRIO, value);
    }

    pub(crate) fn add_flags2(&mut self, value: u8) {
        self.add_byte(SPRITE_FLAGS2, value);
    }

    pub(crate) fn add_y_low(&mut self, value: u8) {
        self.add_byte(SPRITE_Y_LO, value);
    }

    pub(crate) fn add_z_velocity(&mut self, value: u8) {
        self.add_byte(SPRITE_Z_VELOCITY, value);
    }

    pub(crate) fn add_c(&mut self, value: u8) {
        self.add_byte(SPRITE_C, value);
    }

    pub(crate) fn or_deflection_bits(&mut self, value: u8) {
        self.or_byte(SPRITE_DEFL_BITS, value);
    }

    pub(crate) fn and_flags2(&mut self, value: u8) {
        self.and_byte(SPRITE_FLAGS2, value);
    }

    pub(crate) fn increment_g(&mut self) {
        self.add_byte(SPRITE_G, 1);
    }

    pub(crate) fn subtract_y_low(&mut self, value: u8) {
        self.subtract_byte(SPRITE_Y_LO, value);
    }

    pub(crate) fn add_z(&mut self, value: u8) {
        self.add_byte(SPRITE_Z, value);
    }

    pub(crate) fn clear_flags3_bits(&mut self, mask: u8) {
        let next = self.byte(SPRITE_FLAGS3) & !mask;
        self.set_byte(SPRITE_FLAGS3, next);
    }

    pub(crate) fn decrement_subtype2(&mut self) -> u8 {
        self.subtract_byte(SPRITE_SUBTYPE2, 1)
    }

    pub(crate) fn or_flags2(&mut self, value: u8) {
        self.or_byte(SPRITE_FLAGS2, value);
    }

    pub(crate) fn or_object_priority_bits(&mut self, value: u8) {
        self.or_byte(SPRITE_OBJ_PRIO, value);
    }

    pub(crate) fn subtract_flags2(&mut self, value: u8) {
        self.subtract_byte(SPRITE_FLAGS2, value);
    }

    pub(crate) fn add_subtype(&mut self, value: u8) {
        self.add_byte(SPRITE_SUBTYPE, value);
    }

    pub(crate) fn decrement_z_velocity(&mut self) {
        self.subtract_byte(SPRITE_Z_VELOCITY, 1);
    }

    pub(crate) fn increment_anim_clock(&mut self) {
        self.add_byte(SPRITE_ANIM_CLOCK, 1);
    }

    pub(crate) fn increment_b(&mut self) {
        self.add_byte(SPRITE_B, 1);
    }

    pub(crate) fn increment_c(&mut self) {
        self.add_byte(SPRITE_C, 1);
    }

    pub(crate) fn increment_e(&mut self) -> u8 {
        self.add_byte(SPRITE_E, 1)
    }

    pub(crate) fn negate_x_velocity(&mut self) {
        let next = self.byte(SPRITE_X_VELOCITY).wrapping_neg();
        self.set_byte(SPRITE_X_VELOCITY, next);
    }

    pub(crate) fn negate_y_velocity(&mut self) {
        let next = self.byte(SPRITE_Y_VELOCITY).wrapping_neg();
        self.set_byte(SPRITE_Y_VELOCITY, next);
    }

    pub(crate) fn increment_flags4(&mut self) {
        self.add_byte(SPRITE_FLAGS4, 1);
    }

    pub(crate) fn and_deflection_bits(&mut self, value: u8) {
        self.and_byte(SPRITE_DEFL_BITS, value);
    }

    pub(crate) fn and_flags5(&mut self, value: u8) {
        self.and_byte(SPRITE_FLAGS5, value);
    }

    pub(crate) fn decrement_g(&mut self) {
        self.subtract_byte(SPRITE_G, 1);
    }

    pub(crate) fn masked_or_oam_flags(&mut self, mask: u8, value: u8) {
        let next = (self.byte(SPRITE_OAM_FLAGS) & mask) | value;
        self.set_byte(SPRITE_OAM_FLAGS, next);
    }

    pub(crate) fn or_wall_collision(&mut self, value: u8) {
        self.or_byte(SPRITE_WALL_COLLISION, value);
    }

    pub(crate) fn subtract_b(&mut self, value: u8) {
        self.subtract_byte(SPRITE_B, value);
    }

    pub(crate) fn and_object_priority(&mut self, value: u8) {
        self.and_byte(SPRITE_OBJ_PRIO, value);
    }

    pub(crate) fn decrement_c(&mut self) {
        self.subtract_byte(SPRITE_C, 1);
    }

    pub(crate) fn decrement_subtype(&mut self) {
        self.subtract_byte(SPRITE_SUBTYPE, 1);
    }

    pub(crate) fn increment_subtype(&mut self) {
        self.add_byte(SPRITE_SUBTYPE, 1);
    }

    pub(crate) fn masked_or_flags2(&mut self, mask: u8, value: u8) {
        let next = (self.byte(SPRITE_FLAGS2) & mask) | value;
        self.set_byte(SPRITE_FLAGS2, next);
    }

    pub(crate) fn masked_or_flags3(&mut self, mask: u8, value: u8) {
        let next = (self.byte(SPRITE_FLAGS3) & mask) | value;
        self.set_byte(SPRITE_FLAGS3, next);
    }

    pub(crate) fn or_hit_timer(&mut self, value: u8) {
        self.or_byte(SPRITE_HIT_TIMER, value);
    }

    pub(crate) fn subtract_x_low(&mut self, value: u8) {
        self.subtract_byte(SPRITE_X_LO, value);
    }

    pub(crate) fn xor_flags3(&mut self, value: u8) {
        self.xor_byte(SPRITE_FLAGS3, value);
    }

    pub(crate) fn add_e(&mut self, value: u8) {
        self.add_byte(SPRITE_E, value);
    }

    pub(crate) fn and_bump_damage(&mut self, value: u8) {
        self.and_byte(SPRITE_BUMP_DAMAGE, value);
    }

    pub(crate) fn and_subtype(&mut self, value: u8) {
        self.and_byte(SPRITE_SUBTYPE, value);
    }

    pub(crate) fn clear_deflection_bits(&mut self, mask: u8) {
        let next = self.byte(SPRITE_DEFL_BITS) & !mask;
        self.set_byte(SPRITE_DEFL_BITS, next);
    }

    pub(crate) fn clear_object_priority_bits(&mut self, mask: u8) {
        let next = self.byte(SPRITE_OBJ_PRIO) & !mask;
        self.set_byte(SPRITE_OBJ_PRIO, next);
    }

    pub(crate) fn clear_prep_runtime_state_prefix(&mut self, completed_stores: u8) {
        let completed_stores = usize::from(completed_stores);
        assert!(
            completed_stores <= SPRITE_PREP_RUNTIME_STATE_SOURCE_ORDER.len(),
            "SpritePrep_ResetProperties prefix exceeds its source store count",
        );
        for &base in &SPRITE_PREP_RUNTIME_STATE_SOURCE_ORDER[..completed_stores] {
            self.set_byte(base, 0);
        }
    }

    pub(crate) fn clear_prep_runtime_state_from(&mut self, completed_stores: u8) {
        const TOTAL_STORES: u8 = SPRITE_PREP_RUNTIME_STATE_SOURCE_ORDER.len() as u8;
        assert!(
            completed_stores <= TOTAL_STORES,
            "SpritePrep_ResetProperties continuation exceeds its source store count",
        );
        for &base in &SPRITE_PREP_RUNTIME_STATE_SOURCE_ORDER[usize::from(completed_stores)..] {
            self.set_byte(base, 0);
        }
    }

    pub(crate) fn clear_prep_runtime_state(&mut self) {
        self.clear_prep_runtime_state_prefix(40);
    }

    pub(crate) fn decrement_anim_clock(&mut self) {
        self.subtract_byte(SPRITE_ANIM_CLOCK, 1);
    }

    pub(crate) fn decrement_f(&mut self) {
        self.subtract_byte(SPRITE_F, 1);
    }

    pub(crate) fn decrement_health(&mut self) {
        self.subtract_byte(SPRITE_HEALTH, 1);
    }

    pub(crate) fn decrement_z_subpixel(&mut self) -> u8 {
        self.subtract_byte(SPRITE_Z_SUBPIXEL, 1)
    }

    pub(crate) fn increment_die_action(&mut self) {
        self.add_byte(SPRITE_DIE_ACTION, 1);
    }

    pub(crate) fn increment_draw_work_byte_3(&mut self) {
        self.add_byte(SPRITE_DRAW_WORK_BYTE_3, 1);
    }

    pub(crate) fn masked_or_flags(&mut self, mask: u8, value: u8) {
        let next = (self.byte(SPRITE_FLAGS) & mask) | value;
        self.set_byte(SPRITE_FLAGS, next);
    }

    pub(crate) fn negate_z_subpixel(&mut self) {
        let next = self.byte(SPRITE_Z_SUBPIXEL).wrapping_neg();
        self.set_byte(SPRITE_Z_SUBPIXEL, next);
    }

    pub(crate) fn negate_z_velocity(&mut self) {
        let next = self.byte(SPRITE_Z_VELOCITY).wrapping_neg();
        self.set_byte(SPRITE_Z_VELOCITY, next);
    }

    pub(crate) fn or_flags4(&mut self, value: u8) {
        self.or_byte(SPRITE_FLAGS4, value);
    }

    pub(crate) fn subtract_f(&mut self, value: u8) {
        self.subtract_byte(SPRITE_F, value);
    }

    pub(crate) fn subtract_g(&mut self, value: u8) {
        self.subtract_byte(SPRITE_G, value);
    }

    pub(crate) fn subtract_subtype2(&mut self, value: u8) {
        self.subtract_byte(SPRITE_SUBTYPE2, value);
    }

    pub(crate) fn xor_b(&mut self, value: u8) {
        self.xor_byte(SPRITE_B, value);
    }

    pub(crate) fn xor_c(&mut self, value: u8) {
        self.xor_byte(SPRITE_C, value);
    }

    pub(crate) fn and_x_velocity(&mut self, value: u8) {
        self.and_byte(SPRITE_X_VELOCITY, value);
    }

    pub(crate) fn and_y_velocity(&mut self, value: u8) {
        self.and_byte(SPRITE_Y_VELOCITY, value);
    }

    pub(crate) fn decrement_e(&mut self) -> u8 {
        self.subtract_byte(SPRITE_E, 1)
    }

    pub(crate) fn decrement_stunned(&mut self) {
        self.subtract_byte(SPRITE_STUNNED, 1);
    }

    pub(crate) fn decrement_wall_collision(&mut self) {
        self.subtract_byte(SPRITE_WALL_COLLISION, 1);
    }

    pub(crate) fn halve_delay_main(&mut self) {
        let next = self.byte(SPRITE_DELAY_MAIN) >> 1;
        self.set_byte(SPRITE_DELAY_MAIN, next);
    }

    pub(crate) fn halve_x_velocity(&mut self) {
        let next = ((self.byte(SPRITE_X_VELOCITY) as i8) >> 1) as u8;
        self.set_byte(SPRITE_X_VELOCITY, next);
    }

    pub(crate) fn halve_y_velocity(&mut self) {
        let next = ((self.byte(SPRITE_Y_VELOCITY) as i8) >> 1) as u8;
        self.set_byte(SPRITE_Y_VELOCITY, next);
    }

    pub(crate) fn increment_z_subpixel(&mut self) -> u8 {
        self.add_byte(SPRITE_Z_SUBPIXEL, 1)
    }

    pub(crate) fn shift_x_velocity_left(&mut self, amount: u32) {
        let next = self.byte(SPRITE_X_VELOCITY)
            .wrapping_shl(amount);
        self.set_byte(SPRITE_X_VELOCITY, next);
    }

    pub(crate) fn shift_y_velocity_left(&mut self, amount: u32) {
        let next = self.byte(SPRITE_Y_VELOCITY)
            .wrapping_shl(amount);
        self.set_byte(SPRITE_Y_VELOCITY, next);
    }

    pub(crate) fn set_velocity(&mut self, projected: crate::types::ProjectSpeedRet) {
        self.set_velocity_xy(projected.x, projected.y);
    }

    pub(crate) fn stop_moving(&mut self) {
        self.set_velocity_xy(0, 0);
    }

    pub(crate) fn stop_moving_y_first(&mut self) {
        self.set_velocity_yx(0, 0);
    }

    pub(crate) fn reverse_velocity(&mut self) {
        self.negate_x_velocity();
        self.negate_y_velocity();
    }

    pub(crate) fn halve_velocity(&mut self) {
        self.halve_x_velocity();
        self.halve_y_velocity();
    }

    pub(crate) fn bounce_at_quarter_speed(&mut self) {
        self.set_z_velocity(self.view().z_velocity.wrapping_neg() >> 2);
    }

    /// Step each axis by one using the signed, wrapping byte difference.
    pub(crate) fn approach_velocity(&mut self, x: u8, y: u8) {
        fn step(current: u8, target: u8) -> i8 {
            -(current.wrapping_sub(target) as i8).signum()
        }

        let dx = step(self.x_velocity(), x);
        if dx != 0 {
            self.add_x_velocity(dx as u8);
        }
        let dy = step(self.y_velocity(), y);
        if dy != 0 {
            self.add_y_velocity(dy as u8);
        }
    }

    pub(crate) fn move_xy(&mut self) {
        self.move_x();
        self.move_y();
    }

    pub(crate) fn move_xyz(&mut self) {
        self.move_z();
        self.move_xy();
    }

    pub(crate) fn move_x(&mut self) {
        if self.byte(SPRITE_X_VELOCITY) == 0 {
            return;
        }
        self.move_axis24(
            SPRITE_X_SUBPIXEL,
            SPRITE_X_LO,
            SPRITE_X_HI,
            SPRITE_X_VELOCITY,
        );
    }

    pub(crate) fn move_y(&mut self) {
        if self.byte(SPRITE_Y_VELOCITY) == 0 {
            return;
        }
        self.move_axis24(
            SPRITE_Y_SUBPIXEL,
            SPRITE_Y_LO,
            SPRITE_Y_HI,
            SPRITE_Y_VELOCITY,
        );
    }

    pub(crate) fn move_z(&mut self) {
        self.move_axis16(SPRITE_Z_SUBPIXEL, SPRITE_Z, SPRITE_Z_VELOCITY);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) struct BossHomePosition {
    pub(super) x_low: u8,
    pub(super) x_high: u8,
    pub(super) y_low: u8,
    pub(super) y_high: u8,
}

impl BossHomePosition {
    pub(super) fn x(&self) -> u16 {
        u16::from(self.x_low) | (u16::from(self.x_high) << 8)
    }

    pub(super) fn y(&self) -> u16 {
        u16::from(self.y_low) | (u16::from(self.y_high) << 8)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct BossHomePositionRead {
    pub(super) position: BossHomePosition,
}

impl BossHomePositionRead {
    /// Build a home from four raw bytes (x_low, x_high, y_low, y_high). Used to read the
    /// armos-knight home out of the overlord slot array, where the armos coordinator
    /// stores it by SNES byte reuse (C reads `dung_overlord_x_hi[k] | dung_overlord_y_hi[k]<<8`
    /// for x, `gen2[k] | floor[k]<<8` for y).
    pub(crate) fn from_xy_bytes(x_low: u8, x_high: u8, y_low: u8, y_high: u8) -> Self {
        Self {
            position: BossHomePosition {
                x_low,
                x_high,
                y_low,
                y_high,
            },
        }
    }

    pub(crate) fn x(&self) -> u16 {
        self.position.x()
    }

    pub(crate) fn y(&self) -> u16 {
        self.position.y()
    }

    pub(crate) fn x_low(&self) -> u8 {
        self.position.x_low
    }

    pub(crate) fn x_high(&self) -> u8 {
        self.position.x_high
    }

    pub(crate) fn y_low(&self) -> u8 {
        self.position.y_low
    }

    pub(crate) fn y_high(&self) -> u8 {
        self.position.y_high
    }
}

/// A write-through view of the Armos formation coordinates in the shared
/// overlord work bank. These bytes also hold Arrghus puff homes.
pub(crate) struct ArmosKnightHomePositionMut<'a> {
    pub(super) ram: &'a mut [u8],
    pub(super) slot: usize,
}

impl<'a> ArmosKnightHomePositionMut<'a> {
    pub(crate) fn new(ram: &'a mut [u8], slot: usize) -> Self {
        Self { ram, slot }
    }

    pub(crate) fn set_position(&mut self, x: u16, y: u16) {
        if self.slot >= BOSS_HOME_POSITION_COUNT {
            return;
        }
        self.ram[OVERLORD_X_HI + self.slot] = x as u8;
        self.ram[OVERLORD_Y_HI + self.slot] = (x >> 8) as u8;
        self.ram[OVERLORD_GEN2 + self.slot] = y as u8;
        self.ram[OVERLORD_FLOOR + self.slot] = (y >> 8) as u8;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) struct CachedSpriteSlotState {
    pub(super) state: u8,
    pub(super) type_byte: u8,
    pub(super) x_low: u8,
    pub(super) x_high: u8,
    pub(super) y_low: u8,
    pub(super) y_high: u8,
    pub(super) graphics: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct CachedSpritesState {
    pub(super) slots: [CachedSpriteSlotState; CACHED_SPRITE_SLOT_COUNT],
}

impl CachedSpritesState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        let mut state = Self::default();
        for slot in 0..CACHED_SPRITE_SLOT_COUNT {
            state.slots[slot] = CachedSpriteSlotState {
                state: ram.get(ALT_SPRITE_STATE + slot).copied().unwrap_or(0),
                type_byte: ram.get(ALT_SPRITE_TYPE + slot).copied().unwrap_or(0),
                x_low: ram.get(ALT_SPRITE_X_LO + slot).copied().unwrap_or(0),
                x_high: ram.get(ALT_SPRITE_X_HI + slot).copied().unwrap_or(0),
                y_low: ram.get(ALT_SPRITE_Y_LO + slot).copied().unwrap_or(0),
                y_high: ram.get(ALT_SPRITE_Y_HI + slot).copied().unwrap_or(0),
                graphics: ram.get(ALT_SPRITE_GRAPHICS + slot).copied().unwrap_or(0),
            };
        }
        state
    }

    pub(crate) fn slot(&self, slot: usize) -> CachedSpriteRead {
        CachedSpriteRead {
            slot: self.slots.get(slot).copied().unwrap_or_default(),
        }
    }

    pub(super) fn slot_mut(&mut self, slot: usize) -> Option<&mut CachedSpriteSlotState> {
        self.slots.get_mut(slot)
    }

    pub(super) fn clear_state(&mut self, slot: usize) {
        if let Some(cached) = self.slot_mut(slot) {
            cached.state = 0;
        }
    }

    pub(super) fn initialize_trinexx_component(&mut self, slot: usize) {
        if let Some(cached) = self.slot_mut(slot) {
            cached.type_byte = 0x40;
            cached.x_high = 0;
            cached.y_high = 0;
        }
    }

    pub(super) fn set_type_byte(&mut self, slot: usize, value: u8) {
        if let Some(cached) = self.slot_mut(slot) {
            cached.type_byte = value;
        }
    }

    pub(super) fn set_y_high(&mut self, slot: usize, value: u8) {
        if let Some(cached) = self.slot_mut(slot) {
            cached.y_high = value;
        }
    }

    pub(super) fn sync_slot_from_ram(&mut self, ram: &[u8], slot: usize) {
        if let Some(cached) = self.slot_mut(slot) {
            *cached = CachedSpriteSlotState {
                state: ram.get(ALT_SPRITE_STATE + slot).copied().unwrap_or(0),
                type_byte: ram.get(ALT_SPRITE_TYPE + slot).copied().unwrap_or(0),
                x_low: ram.get(ALT_SPRITE_X_LO + slot).copied().unwrap_or(0),
                x_high: ram.get(ALT_SPRITE_X_HI + slot).copied().unwrap_or(0),
                y_low: ram.get(ALT_SPRITE_Y_LO + slot).copied().unwrap_or(0),
                y_high: ram.get(ALT_SPRITE_Y_HI + slot).copied().unwrap_or(0),
                graphics: ram.get(ALT_SPRITE_GRAPHICS + slot).copied().unwrap_or(0),
            };
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct CachedSpriteRead {
    pub(super) slot: CachedSpriteSlotState,
}

impl CachedSpriteRead {
    pub(crate) fn state(&self) -> u8 {
        self.slot.state
    }

    pub(crate) fn is_active(&self) -> bool {
        self.state() != 0
    }

    pub(crate) fn type_byte(&self) -> u8 {
        self.slot.type_byte
    }

    pub(crate) fn y_high(&self) -> u8 {
        self.slot.y_high
    }
}

pub(crate) struct NativeCachedSpriteBridgeMut<'a> {
    pub(super) state: &'a mut CachedSpritesState,
    pub(super) sprite_slots: &'a mut SpriteSlotsState,
    pub(super) system: &'a mut SpriteSystemState,
    pub(super) ram: &'a mut [u8],
    pub(super) slot: usize,
}

impl<'a> NativeCachedSpriteBridgeMut<'a> {
    pub(crate) fn new(
        state: &'a mut CachedSpritesState,
        sprite_slots: &'a mut SpriteSlotsState,
        system: &'a mut SpriteSystemState,
        ram: &'a mut [u8],
        slot: usize,
    ) -> Self {
        Self {
            state,
            sprite_slots,
            system,
            ram,
            slot,
        }
    }

    /// The cache copy/restore routines write the live sprite arrays directly in
    /// RAM (ALT_SPRITE_* <-> SPRITE_*), matching C's raw walks. Adopt the
    /// just-written bytes into the live-slot native model so a later slot sync
    /// cannot re-stamp the stale pre-copy values and native reads see the
    /// uncached sprite.
    pub(super) fn adopt_live_slots_from_ram(&mut self) {
        *self.sprite_slots = SpriteSlotsState::load_from_ram(self.ram);
    }

    pub(super) fn sync_slot_from_ram(&mut self) {
        self.state.sync_slot_from_ram(self.ram, self.slot);
        self.debug_assert_slot_matches_ram();
    }

    pub(super) fn debug_assert_slot_matches_ram(&self) {
        debug_assert_eq!(
            self.state.slot(self.slot),
            CachedSpritesState::load_from_ram(self.ram).slot(self.slot),
        );
    }

    pub(crate) fn clear_state(&mut self) {
        self.state.clear_state(self.slot);
        self.ram[ALT_SPRITE_STATE + self.slot] = 0;
    }

    pub(crate) fn initialize_trinexx_component(&mut self) {
        self.state.initialize_trinexx_component(self.slot);
        self.ram[ALT_SPRITE_TYPE + self.slot] = 0x40;
        self.ram[ALT_SPRITE_X_HI + self.slot] = 0;
        self.ram[ALT_SPRITE_Y_HI + self.slot] = 0;
    }

    pub(crate) fn set_type_byte(&mut self, value: u8) {
        self.state.set_type_byte(self.slot, value);
        self.ram[ALT_SPRITE_TYPE + self.slot] = value;
    }

    pub(crate) fn set_y_high(&mut self, value: u8) {
        self.state.set_y_high(self.slot, value);
        self.ram[ALT_SPRITE_Y_HI + self.slot] = value;
    }

    pub(crate) fn cache_field_from_live(&mut self, field: CachedSpriteCacheField) {
        let value = field
            .live_address()
            .map(|address| self.ram[address + self.slot])
            .unwrap_or(0);
        self.write_cache_field(field, value);
    }

    pub(super) fn write_cache_field(&mut self, field: CachedSpriteCacheField, value: u8) {
        self.ram[field.alt_address() + self.slot] = value;
        self.sync_slot_from_ram();
        if field == CachedSpriteCacheField::SpawnedFlag {
            // Slot 0's ai-state cache byte IS alt_sprite_spawned_flag[0]
            // (0x1de0), the byte SpriteSystemState models for the damage
            // tracker (sprite_main.c:25815).
            self.system.adopt_alt_sprite_spawned_flag_from_ram(self.ram);
        }
    }

    pub(crate) fn load_cached_into_live(&mut self, backup: &mut [u8; 24]) {
        for i in 0..CACHED_SPRITE_LIVE_FIELDS.len() {
            backup[i] = self.ram[CACHED_SPRITE_LIVE_FIELDS[i] + self.slot];
            self.ram[CACHED_SPRITE_LIVE_FIELDS[i] + self.slot] =
                self.ram[CACHED_SPRITE_ALT_FIELDS[i] + self.slot];
        }
        self.sync_slot_from_ram();
        self.adopt_live_slots_from_ram();
    }

    pub(crate) fn restore_live_suffix_from_backup_before_nmi(
        &mut self,
        backup: &[u8; 24],
        live_fields: usize,
    ) {
        debug_assert!(live_fields <= CACHED_SPRITE_LIVE_FIELDS.len());
        for i in (live_fields..CACHED_SPRITE_LIVE_FIELDS.len()).rev() {
            self.ram[CACHED_SPRITE_LIVE_FIELDS[i] + self.slot] = backup[i];
        }
        self.adopt_live_slots_from_ram();
    }

    pub(crate) fn restore_live_prefix_from_backup_after_nmi(
        &mut self,
        backup: &[u8; 24],
        live_fields: usize,
    ) {
        debug_assert!(live_fields <= CACHED_SPRITE_LIVE_FIELDS.len());
        for i in (0..live_fields).rev() {
            self.ram[CACHED_SPRITE_LIVE_FIELDS[i] + self.slot] = backup[i];
        }
        self.adopt_live_slots_from_ram();
    }

    pub(crate) fn restore_live_from_backup(&mut self, backup: &[u8; 24]) {
        for i in (0..CACHED_SPRITE_LIVE_FIELDS.len()).rev() {
            self.ram[CACHED_SPRITE_LIVE_FIELDS[i] + self.slot] = backup[i];
        }
        self.adopt_live_slots_from_ram();
    }
}

