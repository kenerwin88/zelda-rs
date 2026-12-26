//! Palette buffer, provenance mirror, palette filters, and backup state.

use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct PaletteFilterState {
    pub(super) countdown: u8,
    pub(super) countdown_high: u8,
    pub(super) darkening_or_lightening_screen: u8,
    pub(super) darkening_or_lightening_screen_high: u8,
    pub(super) color_window_selection: u8,
    pub(super) color_math_control: u8,
    pub(super) fixed_color_red: u8,
    pub(super) fixed_color_green: u8,
    pub(super) fixed_color_blue: u8,
}

impl PaletteFilterState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            countdown: ram_byte(ram, PALETTE_FILTER_COUNTDOWN),
            countdown_high: ram_byte(ram, PALETTE_FILTER_COUNTDOWN + 1),
            darkening_or_lightening_screen: ram_byte(ram, DARKENING_OR_LIGHTENING_SCREEN),
            darkening_or_lightening_screen_high: ram_byte(ram, DARKENING_OR_LIGHTENING_SCREEN + 1),
            color_window_selection: ram_byte(ram, CGWSEL_COPY),
            color_math_control: ram_byte(ram, CGADSUB_COPY),
            fixed_color_red: ram_byte(ram, COLDATA_COPY0),
            fixed_color_green: ram_byte(ram, COLDATA_COPY1),
            fixed_color_blue: ram_byte(ram, COLDATA_COPY2),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_byte(PALETTE_FILTER_COUNTDOWN, self.countdown);
        ram.write_byte(PALETTE_FILTER_COUNTDOWN + 1, self.countdown_high);
        ram.write_byte(
            DARKENING_OR_LIGHTENING_SCREEN,
            self.darkening_or_lightening_screen,
        );
        ram.write_byte(
            DARKENING_OR_LIGHTENING_SCREEN + 1,
            self.darkening_or_lightening_screen_high,
        );
        ram.write_byte(CGWSEL_COPY, self.color_window_selection);
        ram.write_byte(CGADSUB_COPY, self.color_math_control);
        ram.write_byte(COLDATA_COPY0, self.fixed_color_red);
        ram.write_byte(COLDATA_COPY1, self.fixed_color_green);
        ram.write_byte(COLDATA_COPY2, self.fixed_color_blue);
    }

    pub(crate) fn countdown(&self) -> u8 {
        self.countdown
    }

    pub(crate) fn countdown_word(&self) -> u16 {
        u16::from(self.countdown) | (u16::from(self.countdown_high) << 8)
    }

    pub(crate) fn darkening_or_lightening_screen(&self) -> u8 {
        self.darkening_or_lightening_screen
    }

    pub(crate) fn darkening_or_lightening_screen_word(&self) -> u16 {
        u16::from(self.darkening_or_lightening_screen)
            | (u16::from(self.darkening_or_lightening_screen_high) << 8)
    }

    pub(crate) fn is_darkening(&self) -> bool {
        self.darkening_or_lightening_screen_word() != 0
    }

    pub(crate) fn color_window_selection(&self) -> u8 {
        self.color_window_selection
    }

    pub(crate) fn color_window_and_math_word(&self) -> u16 {
        u16::from(self.color_window_selection) | (u16::from(self.color_math_control) << 8)
    }

    pub(crate) fn color_math_control(&self) -> u8 {
        self.color_math_control
    }

    pub(crate) fn fixed_color_red(&self) -> u8 {
        self.fixed_color_red
    }

    pub(crate) fn fixed_color_green(&self) -> u8 {
        self.fixed_color_green
    }

    pub(crate) fn fixed_color_blue(&self) -> u8 {
        self.fixed_color_blue
    }

    #[cfg(test)]
    pub(crate) fn fixed_color_component(&self, index: usize) -> u8 {
        match index {
            0 => self.fixed_color_red,
            1 => self.fixed_color_green,
            2 => self.fixed_color_blue,
            _ => 0,
        }
    }

    pub(crate) fn set_countdown(&mut self, value: u8) {
        self.countdown = value;
    }

    pub(crate) fn increment_countdown(&mut self) {
        self.countdown = self.countdown.wrapping_add(1);
    }

    pub(crate) fn decrement_countdown(&mut self) {
        self.countdown = self.countdown.wrapping_sub(1);
    }

    pub(crate) fn set_countdown_word(&mut self, value: u16) {
        self.countdown = value as u8;
        self.countdown_high = (value >> 8) as u8;
    }

    pub(crate) fn set_darkening_or_lightening_screen(&mut self, value: u8) {
        self.darkening_or_lightening_screen = value;
    }

    pub(crate) fn xor_darkening_or_lightening_screen(&mut self, value: u8) {
        self.darkening_or_lightening_screen ^= value;
    }

    pub(crate) fn set_darkening_or_lightening_screen_word(&mut self, value: u16) {
        self.darkening_or_lightening_screen = value as u8;
        self.darkening_or_lightening_screen_high = (value >> 8) as u8;
    }

    pub(crate) fn set_color_window_selection(&mut self, value: u8) {
        self.color_window_selection = value;
    }

    pub(crate) fn set_color_window_and_math_word(&mut self, value: u16) {
        self.color_window_selection = value as u8;
        self.color_math_control = (value >> 8) as u8;
    }

    pub(crate) fn set_color_math_control(&mut self, value: u8) {
        self.color_math_control = value;
    }

    pub(crate) fn set_fixed_color_red(&mut self, value: u8) {
        self.fixed_color_red = value;
    }

    pub(crate) fn or_fixed_color_red(&mut self, value: u8) {
        self.fixed_color_red |= value;
    }

    pub(crate) fn subtract_fixed_color_red(&mut self, value: u8) {
        self.fixed_color_red = self.fixed_color_red.wrapping_sub(value);
    }

    pub(crate) fn set_fixed_color_green(&mut self, value: u8) {
        self.fixed_color_green = value;
    }

    pub(crate) fn or_fixed_color_green(&mut self, value: u8) {
        self.fixed_color_green |= value;
    }

    pub(crate) fn subtract_fixed_color_green(&mut self, value: u8) {
        self.fixed_color_green = self.fixed_color_green.wrapping_sub(value);
    }

    pub(crate) fn set_fixed_color_blue(&mut self, value: u8) {
        self.fixed_color_blue = value;
    }

    pub(crate) fn or_fixed_color_blue(&mut self, value: u8) {
        self.fixed_color_blue |= value;
    }

    pub(crate) fn subtract_fixed_color_blue(&mut self, value: u8) {
        self.fixed_color_blue = self.fixed_color_blue.wrapping_sub(value);
    }

    pub(crate) fn set_fixed_color_component(&mut self, index: usize, value: u8) -> bool {
        match index {
            0 => self.fixed_color_red = value,
            1 => self.fixed_color_green = value,
            2 => self.fixed_color_blue = value,
            _ => return false,
        }
        true
    }

    pub(crate) fn or_fixed_color_component(&mut self, index: usize, value: u8) -> bool {
        match index {
            0 => self.fixed_color_red |= value,
            1 => self.fixed_color_green |= value,
            2 => self.fixed_color_blue |= value,
            _ => return false,
        }
        true
    }
}


#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct TrinexxPaletteState {
    pub(crate) red_shell_delay: u8,
    pub(crate) blue_shell_delay: u8,
    pub(crate) red_shell_step: u8,
    pub(crate) blue_shell_step: u8,
}

impl TrinexxPaletteState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            red_shell_delay: ram_byte(ram, TRINEXX_RED_SHELL_PALETTE_DELAY),
            blue_shell_delay: ram_byte(ram, TRINEXX_BLUE_SHELL_PALETTE_DELAY),
            red_shell_step: ram_byte(ram, TRINEXX_RED_SHELL_PALETTE_STEP),
            blue_shell_step: ram_byte(ram, TRINEXX_BLUE_SHELL_PALETTE_STEP),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_byte(TRINEXX_RED_SHELL_PALETTE_DELAY, self.red_shell_delay);
        ram.write_byte(TRINEXX_BLUE_SHELL_PALETTE_DELAY, self.blue_shell_delay);
        ram.write_byte(TRINEXX_RED_SHELL_PALETTE_STEP, self.red_shell_step);
        ram.write_byte(TRINEXX_BLUE_SHELL_PALETTE_STEP, self.blue_shell_step);
    }

    pub(crate) fn set_red_shell_delay(&mut self, value: u8) {
        self.red_shell_delay = value;
    }

    pub(crate) fn set_blue_shell_delay(&mut self, value: u8) {
        self.blue_shell_delay = value;
    }

    pub(crate) fn set_red_shell_step(&mut self, value: u8) {
        self.red_shell_step = value;
    }

    pub(crate) fn set_blue_shell_step(&mut self, value: u8) {
        self.blue_shell_step = value;
    }

    pub(crate) fn decrement_red_shell_delay(&mut self) {
        self.red_shell_delay = self.red_shell_delay.wrapping_sub(1);
    }

    pub(crate) fn decrement_blue_shell_delay(&mut self) {
        self.blue_shell_delay = self.blue_shell_delay.wrapping_sub(1);
    }

    pub(crate) fn increment_red_shell_step(&mut self) -> u8 {
        self.red_shell_step = self.red_shell_step.wrapping_add(1);
        self.red_shell_step
    }

    pub(crate) fn increment_blue_shell_step(&mut self) -> u8 {
        self.blue_shell_step = self.blue_shell_step.wrapping_add(1);
        self.blue_shell_step
    }
}


#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct OverworldPaletteBackupState {
    pub(super) main_indoors: u8,
    pub(super) aux3_bg_palette_7: u8,
    pub(super) main_indoors_copy: u8,
}

impl OverworldPaletteBackupState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            main_indoors: ram_byte(ram, OVERWORLD_PAL_MAIN_INDOORS_BACKUP),
            aux3_bg_palette_7: ram_byte(ram, OVERWORLD_PAL_AUX3_BP7_BACKUP),
            main_indoors_copy: ram_byte(ram, OVERWORLD_PAL_MAIN_INDOORS_COPY_BACKUP),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        ram.write_byte(OVERWORLD_PAL_MAIN_INDOORS_BACKUP, self.main_indoors);
        ram.write_byte(OVERWORLD_PAL_AUX3_BP7_BACKUP, self.aux3_bg_palette_7);
        ram.write_byte(
            OVERWORLD_PAL_MAIN_INDOORS_COPY_BACKUP,
            self.main_indoors_copy,
        );
    }

    pub(crate) fn main_indoors(&self) -> u8 {
        self.main_indoors
    }

    pub(crate) fn aux3_bg_palette_7(&self) -> u8 {
        self.aux3_bg_palette_7
    }

    pub(crate) fn main_indoors_copy(&self) -> u8 {
        self.main_indoors_copy
    }

    pub(crate) fn set_main_indoors(&mut self, value: u8) {
        self.main_indoors = value;
    }

    pub(crate) fn set_aux3_bg_palette_7(&mut self, value: u8) {
        self.aux3_bg_palette_7 = value;
    }

    pub(crate) fn set_main_indoors_copy(&mut self, value: u8) {
        self.main_indoors_copy = value;
    }
}

/// Provenance-clean mirror of the palette shadow banks (see `zelda3-palette`).
/// Derived metadata, not game state: it never projects to RAM, compares equal
/// to everything (so native<->RAM coherence checks ignore it), and is skipped
/// in snapshots (a restored state starts all-Unknown).
#[derive(Clone, Debug, Default)]
pub(crate) struct PaletteProvenance(pub(crate) zelda3_palette::PaletteMirror);

impl PartialEq for PaletteProvenance {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for PaletteProvenance {}

/// Pure palette transforms the game applies to the main shadow bank; the
/// bridge applies the same math to the shadow words and the provenance
/// mirror so mid-filter colors stay provenance-clean.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PaletteTransform {
    FilterRangeStep {
        countdown: u16,
        darkening: bool,
    },
    RestoreAdditiveStep,
    RestoreSubtractiveStep,
    WhitenStep {
        amount: u16,
    },
    /// One `PaletteFilter_Whirlpool*` conditional whole-word channel step.
    WhirlpoolChannelStep {
        channel_mask: u16,
        step: u16,
        up: bool,
        reference: zelda3_palette::ChannelReference,
    },
    /// One `Trinexx_*ShellPalette_*` masked channel flash/unflash step.
    TrinexxChannelStep {
        channel_mask: u16,
        step: u16,
        up: bool,
        reference: zelda3_palette::ChannelReference,
    },
}

impl PaletteTransform {
    pub(super) fn apply(self, main: u16, aux: u16) -> u16 {
        match self {
            PaletteTransform::FilterRangeStep {
                countdown,
                darkening,
            } => zelda3_palette::filter_range_step_word(main, aux, countdown, darkening),
            PaletteTransform::RestoreAdditiveStep => {
                zelda3_palette::restore_additive_step_word(main, aux)
            }
            PaletteTransform::RestoreSubtractiveStep => {
                zelda3_palette::restore_subtractive_step_word(main, aux)
            }
            PaletteTransform::WhitenStep { amount } => zelda3_palette::whiten_word(aux, amount),
            PaletteTransform::WhirlpoolChannelStep {
                channel_mask,
                step,
                up,
                reference,
            } => zelda3_palette::whirlpool_channel_step_word(
                main,
                aux,
                channel_mask,
                step,
                up,
                reference,
            ),
            PaletteTransform::TrinexxChannelStep {
                channel_mask,
                step,
                up,
                reference,
            } => zelda3_palette::trinexx_channel_step_word(
                main,
                aux,
                channel_mask,
                step,
                up,
                reference,
            ),
        }
    }
}

pub(super) fn provenance_trace_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| crate::debug_env::var_os!("ZELDA3_PALETTE_PROVENANCE_TRACE").is_some())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ProvenanceCheckMode {
    Log,
    Panic,
}

/// `ZELDA3_PALETTE_PROVENANCE_CHECK=1|panic` — audit the provenance mirror
/// against the WRAM shadow at every CGRAM commit.
pub(crate) fn palette_provenance_check_mode() -> Option<ProvenanceCheckMode> {
    static MODE: std::sync::OnceLock<Option<ProvenanceCheckMode>> = std::sync::OnceLock::new();
    *MODE.get_or_init(
        || match crate::debug_env::var!("ZELDA3_PALETTE_PROVENANCE_CHECK") {
            Ok(value) if value == "panic" => Some(ProvenanceCheckMode::Panic),
            Ok(value) if !value.is_empty() && value != "0" => Some(ProvenanceCheckMode::Log),
            _ => None,
        },
    )
}

#[track_caller]
pub(super) fn provenance_trace_unannotated(what: &str, index: usize) {
    if provenance_trace_enabled() {
        eprintln!(
            "[PPROV] unannotated {what}[{index}] caller={}",
            std::panic::Location::caller()
        );
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct PaletteBufferState {
    pub(super) main: Vec<u8>,
    pub(super) aux: Vec<u8>,
    pub(super) overworld_backup: Vec<u8>,
    pub(super) overworld_aux_or_main_offset: u16,
    pub(super) sprite_palette_0_left: u8,
    pub(super) sprite_palette_5_left: u8,
    pub(super) sprite_palette_6_left: u8,
    pub(super) main_palette_indoors: u8,
    pub(super) hud_palette: u8,
    pub(super) sprite_palette_6_right_indoors: u8,
    pub(super) overworld_aux2_bg_palettes_5_to_7_high: u8,
    pub(super) overworld_aux3_bg_palette_7_low: u8,
    pub(super) overworld_palette_mode: u8,
}

impl Default for PaletteBufferState {
    fn default() -> Self {
        Self {
            main: vec![0; PALETTE_BANK_BYTES],
            aux: vec![0; PALETTE_BANK_BYTES],
            overworld_backup: vec![0; PALETTE_BANK_BYTES],
            overworld_aux_or_main_offset: 0,
            sprite_palette_0_left: 0,
            sprite_palette_5_left: 0,
            sprite_palette_6_left: 0,
            main_palette_indoors: 0,
            hud_palette: 0,
            sprite_palette_6_right_indoors: 0,
            overworld_aux2_bg_palettes_5_to_7_high: 0,
            overworld_aux3_bg_palette_7_low: 0,
            overworld_palette_mode: 0,
        }
    }
}

impl PaletteBufferState {
    pub(crate) fn load_from_ram(ram: &[u8]) -> Self {
        Self {
            main: read_palette_bank(ram, MAIN_PALETTE_BUFFER),
            aux: read_palette_bank(ram, AUX_PALETTE_BUFFER),
            overworld_backup: read_palette_bank(ram, MAPBAK_PALETTE),
            overworld_aux_or_main_offset: read_le_u16(ram, OVERWORLD_PALETTE_AUX_OR_MAIN),
            sprite_palette_0_left: ram_byte(ram, PALETTE_SP0L),
            sprite_palette_5_left: ram_byte(ram, PALETTE_SP5L),
            sprite_palette_6_left: ram_byte(ram, PALETTE_SP6L),
            main_palette_indoors: ram_byte(ram, PALETTE_MAIN_INDOORS),
            hud_palette: ram_byte(ram, HUD_PALETTE),
            sprite_palette_6_right_indoors: ram_byte(ram, PALETTE_SP6R_INDOORS),
            overworld_aux2_bg_palettes_5_to_7_high: ram_byte(ram, OVERWORLD_PALETTE_AUX2_BP5TO7_HI),
            overworld_aux3_bg_palette_7_low: ram_byte(ram, OVERWORLD_PALETTE_AUX3_BP7_LO),
            overworld_palette_mode: ram_byte(ram, OVERWORLD_PALETTE_MODE),
        }
    }

    pub(crate) fn write_to_ram<R: RamTarget + ?Sized>(&self, ram: &mut R) {
        write_palette_bank(ram, MAIN_PALETTE_BUFFER, &self.main);
        write_palette_bank(ram, AUX_PALETTE_BUFFER, &self.aux);
        write_palette_bank(ram, MAPBAK_PALETTE, &self.overworld_backup);
        ram.write_word(
            OVERWORLD_PALETTE_AUX_OR_MAIN,
            self.overworld_aux_or_main_offset,
        );
        ram.write_byte(PALETTE_SP0L, self.sprite_palette_0_left);
        ram.write_byte(PALETTE_SP5L, self.sprite_palette_5_left);
        ram.write_byte(PALETTE_SP6L, self.sprite_palette_6_left);
        ram.write_byte(PALETTE_MAIN_INDOORS, self.main_palette_indoors);
        ram.write_byte(HUD_PALETTE, self.hud_palette);
        ram.write_byte(PALETTE_SP6R_INDOORS, self.sprite_palette_6_right_indoors);
        ram.write_byte(
            OVERWORLD_PALETTE_AUX2_BP5TO7_HI,
            self.overworld_aux2_bg_palettes_5_to_7_high,
        );
        ram.write_byte(
            OVERWORLD_PALETTE_AUX3_BP7_LO,
            self.overworld_aux3_bg_palette_7_low,
        );
        ram.write_byte(OVERWORLD_PALETTE_MODE, self.overworld_palette_mode);
    }

    pub(crate) fn main_color(&self, index: usize) -> u16 {
        read_palette_word(&self.main, index)
    }

    pub(crate) fn aux_color(&self, index: usize) -> u16 {
        read_palette_word(&self.aux, index)
    }

    pub(crate) fn aux_visible_slice(&self) -> &[u8] {
        &self.aux[..PALETTE_VISIBLE_BYTES]
    }

    pub(crate) fn main_full_slice(&self) -> &[u8] {
        &self.main[..PALETTE_BANK_BYTES]
    }

    pub(crate) fn aux_full_slice(&self) -> &[u8] {
        &self.aux[..PALETTE_BANK_BYTES]
    }

    pub(crate) fn overworld_palette_backup(&self) -> &[u8] {
        &self.overworld_backup[..PALETTE_BANK_BYTES]
    }

    pub(crate) fn overworld_aux_or_main_offset(&self) -> u16 {
        self.overworld_aux_or_main_offset
    }

    pub(crate) fn sprite_palette_0_left(&self) -> u8 {
        self.sprite_palette_0_left
    }

    pub(crate) fn sprite_palette_5_left(&self) -> u8 {
        self.sprite_palette_5_left
    }

    pub(crate) fn sprite_palette_6_left(&self) -> u8 {
        self.sprite_palette_6_left
    }

    pub(crate) fn main_palette_indoors(&self) -> u8 {
        self.main_palette_indoors
    }

    pub(crate) fn hud_palette(&self) -> u8 {
        self.hud_palette
    }

    pub(crate) fn sprite_palette_6_right_indoors(&self) -> u8 {
        self.sprite_palette_6_right_indoors
    }

    pub(crate) fn overworld_palette_aux2_hi(&self) -> u8 {
        self.overworld_aux2_bg_palettes_5_to_7_high
    }

    pub(crate) fn overworld_palette_aux3_lo(&self) -> u8 {
        self.overworld_aux3_bg_palette_7_low
    }

    pub(crate) fn overworld_palette_mode(&self) -> u8 {
        self.overworld_palette_mode
    }

    pub(crate) fn clear_aux_visible_subpalettes(&mut self) {
        self.aux[VISIBLE_SUBPALETTE_CLEAR_START
            ..VISIBLE_SUBPALETTE_CLEAR_START + VISIBLE_SUBPALETTE_CLEAR_LEN]
            .fill(0);
    }

    pub(crate) fn clear_main_visible_subpalettes(&mut self) {
        self.main[VISIBLE_SUBPALETTE_CLEAR_START
            ..VISIBLE_SUBPALETTE_CLEAR_START + VISIBLE_SUBPALETTE_CLEAR_LEN]
            .fill(0);
    }

    pub(crate) fn clear_aux_sprite_subpalettes(&mut self) {
        self.aux[SPRITE_SUBPALETTE_CLEAR_START
            ..SPRITE_SUBPALETTE_CLEAR_START + SPRITE_SUBPALETTE_CLEAR_LEN]
            .fill(0);
    }

    pub(crate) fn set_main_color(&mut self, index: usize, value: u16) {
        write_palette_word(&mut self.main, index, value);
    }

    pub(crate) fn set_aux_color(&mut self, index: usize, value: u16) {
        write_palette_word(&mut self.aux, index, value);
    }

    pub(crate) fn set_overworld_aux_or_main_offset(&mut self, value: u16) {
        self.overworld_aux_or_main_offset = value;
    }

    pub(crate) fn clear_overworld_aux_or_main_offset(&mut self) {
        self.set_overworld_aux_or_main_offset(0);
    }

    pub(crate) fn select_overworld_aux_palette_offset(&mut self) {
        self.set_overworld_aux_or_main_offset(0x0200);
    }

    pub(crate) fn keep_overworld_aux_or_main_low_byte(&mut self) {
        self.overworld_aux_or_main_offset &= 0x00ff;
    }

    pub(crate) fn clear_main_full(&mut self) {
        self.main.fill(0);
    }

    pub(crate) fn copy_aux_range_from(&mut self, start: usize, len: usize, src: &[u8]) -> usize {
        let len = len.min(src.len()).min(PALETTE_BANK_BYTES - start);
        self.aux[start..start + len].copy_from_slice(&src[..len]);
        len
    }

    pub(crate) fn copy_aux_visible_from(&mut self, palette: &[u8]) -> usize {
        self.copy_aux_range_from(0, PALETTE_VISIBLE_BYTES, palette)
    }

    pub(crate) fn backup_overworld_palette_from(&mut self, palette: &[u8]) -> usize {
        let len = palette.len().min(PALETTE_BANK_BYTES);
        self.overworld_backup[..len].copy_from_slice(&palette[..len]);
        len
    }

    pub(crate) fn copy_main_range_from(&mut self, start: usize, len: usize, src: &[u8]) -> usize {
        let len = len.min(src.len()).min(PALETTE_BANK_BYTES - start);
        self.main[start..start + len].copy_from_slice(&src[..len]);
        len
    }

    pub(crate) fn copy_main_palette_bytes(&mut self, src: &[u8], len: usize) -> usize {
        self.copy_main_range_from(0, len.min(PALETTE_BANK_BYTES), src)
    }

    pub(crate) fn set_sprite_palette_0_left(&mut self, value: u8) {
        self.sprite_palette_0_left = value;
    }

    pub(crate) fn set_sprite_palette_5_left(&mut self, value: u8) {
        self.sprite_palette_5_left = value;
    }

    pub(crate) fn set_sprite_palette_6_left(&mut self, value: u8) {
        self.sprite_palette_6_left = value;
    }

    pub(crate) fn set_main_palette_indoors(&mut self, value: u8) {
        self.main_palette_indoors = value;
    }

    pub(crate) fn set_hud_palette(&mut self, value: u8) {
        self.hud_palette = value;
    }

    pub(crate) fn set_sprite_palette_6_right_indoors(&mut self, value: u8) {
        self.sprite_palette_6_right_indoors = value;
    }

    pub(crate) fn set_overworld_palette_aux2_hi(&mut self, value: u8) {
        self.overworld_aux2_bg_palettes_5_to_7_high = value;
    }

    pub(crate) fn set_overworld_palette_aux3_lo(&mut self, value: u8) {
        self.overworld_aux3_bg_palette_7_low = value;
    }

    pub(crate) fn set_overworld_palette_mode(&mut self, value: u8) {
        self.overworld_palette_mode = value;
    }
}

pub(super) fn read_palette_bank(ram: &[u8], base: usize) -> Vec<u8> {
    let mut bank = vec![0; PALETTE_BANK_BYTES];
    let available = ram.len().saturating_sub(base).min(PALETTE_BANK_BYTES);
    bank[..available].copy_from_slice(&ram[base..base + available]);
    bank
}

pub(super) fn write_palette_bank<R: RamTarget + ?Sized>(ram: &mut R, base: usize, bank: &[u8]) {
    let len = bank.len().min(PALETTE_BANK_BYTES);
    ram.write_range(base..base + len, &bank[..len]);
}

pub(super) fn read_palette_word(bank: &[u8], index: usize) -> u16 {
    let offset = index * 2;
    if offset + 1 >= bank.len() {
        return 0;
    }
    u16::from(bank[offset]) | (u16::from(bank[offset + 1]) << 8)
}

pub(super) fn write_palette_word(bank: &mut [u8], index: usize, value: u16) {
    let offset = index * 2;
    if offset + 1 < bank.len() {
        bank[offset] = value as u8;
        bank[offset + 1] = (value >> 8) as u8;
    }
}

/// Where the bytes of a bulk palette copy come from, for the provenance
/// mirror. `Unannotated` poisons the destination range (the checker surfaces
/// it); the other variants keep the mirror provenance-clean.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PaletteSliceSource {
    /// ROM/asset palette data: the copied words are baked constants.
    AssetBytes,
    /// The source slice is the current content of this mirror bank
    /// (e.g. restoring from the overworld backup bank).
    MirrorBank(zelda3_palette::Bank),
    /// Not yet annotated.
    Unannotated,
}

pub(crate) struct NativePaletteBufferBridgeMut<'a> {
    pub(super) display: &'a mut DisplayState,
    pub(super) ram: &'a mut [u8],
}

impl<'a> NativePaletteBufferBridgeMut<'a> {
    pub(crate) fn new(display: &'a mut DisplayState, ram: &'a mut [u8]) -> Self {
        Self { display, ram }
    }

    pub(super) fn mirror(&mut self) -> &mut zelda3_palette::PaletteMirror {
        &mut self.display.palette_provenance.0
    }

    /// AUX_PALETTE_BUFFER + 0x200 == MAIN_PALETTE_BUFFER: aux word writes at
    /// index >= 0x100 land in the main bank in WRAM (the game exploits this
    /// via `overworld_palette_aux_or_main = 0x200`). The mirror must track the
    /// bank the bytes actually land in.
    pub(super) fn aux_alias_target(index: usize) -> (zelda3_palette::Bank, usize) {
        if index >= 0x100 {
            (zelda3_palette::Bank::Main, index - 0x100)
        } else {
            (zelda3_palette::Bank::Aux, index)
        }
    }

    pub(crate) fn clear_aux_visible_subpalettes(&mut self) {
        self.display.palette_buffer.clear_aux_visible_subpalettes();
        self.ram[AUX_PALETTE_BUFFER + VISIBLE_SUBPALETTE_CLEAR_START
            ..AUX_PALETTE_BUFFER + VISIBLE_SUBPALETTE_CLEAR_START + VISIBLE_SUBPALETTE_CLEAR_LEN]
            .fill(0);
        self.mirror().fill_constant_range(
            zelda3_palette::Bank::Aux,
            VISIBLE_SUBPALETTE_CLEAR_START / 2,
            VISIBLE_SUBPALETTE_CLEAR_LEN / 2,
            0,
        );
    }

    pub(crate) fn clear_main_visible_subpalettes(&mut self) {
        self.display.palette_buffer.clear_main_visible_subpalettes();
        self.ram[MAIN_PALETTE_BUFFER + VISIBLE_SUBPALETTE_CLEAR_START
            ..MAIN_PALETTE_BUFFER + VISIBLE_SUBPALETTE_CLEAR_START + VISIBLE_SUBPALETTE_CLEAR_LEN]
            .fill(0);
        self.mirror().fill_constant_range(
            zelda3_palette::Bank::Main,
            VISIBLE_SUBPALETTE_CLEAR_START / 2,
            VISIBLE_SUBPALETTE_CLEAR_LEN / 2,
            0,
        );
    }

    pub(crate) fn clear_aux_sprite_subpalettes(&mut self) {
        self.display.palette_buffer.clear_aux_sprite_subpalettes();
        self.ram[AUX_PALETTE_BUFFER + SPRITE_SUBPALETTE_CLEAR_START
            ..AUX_PALETTE_BUFFER + SPRITE_SUBPALETTE_CLEAR_START + SPRITE_SUBPALETTE_CLEAR_LEN]
            .fill(0);
        self.mirror().fill_constant_range(
            zelda3_palette::Bank::Aux,
            SPRITE_SUBPALETTE_CLEAR_START / 2,
            SPRITE_SUBPALETTE_CLEAR_LEN / 2,
            0,
        );
    }

    #[track_caller]
    pub(crate) fn set_main_color(&mut self, index: usize, value: u16) {
        self.display.palette_buffer.set_main_color(index, value);
        write_le_u16(self.ram, MAIN_PALETTE_BUFFER + index * 2, value);
        provenance_trace_unannotated("main", index);
        self.mirror()
            .set_unknown_word(zelda3_palette::Bank::Main, index);
    }

    #[track_caller]
    pub(crate) fn set_aux_color(&mut self, index: usize, value: u16) {
        self.display.palette_buffer.set_aux_color(index, value);
        write_le_u16(self.ram, AUX_PALETTE_BUFFER + index * 2, value);
        provenance_trace_unannotated("aux", index);
        let (bank, word) = Self::aux_alias_target(index);
        self.mirror().set_unknown_word(bank, word);
    }

    /// Word setter for values read from ROM/asset palette data.
    pub(crate) fn set_main_color_asset(&mut self, index: usize, value: u16) {
        self.display.palette_buffer.set_main_color(index, value);
        write_le_u16(self.ram, MAIN_PALETTE_BUFFER + index * 2, value);
        self.mirror()
            .set_asset_word(zelda3_palette::Bank::Main, index, value);
    }

    pub(crate) fn set_aux_color_asset(&mut self, index: usize, value: u16) {
        self.display.palette_buffer.set_aux_color(index, value);
        write_le_u16(self.ram, AUX_PALETTE_BUFFER + index * 2, value);
        let (bank, word) = Self::aux_alias_target(index);
        self.mirror().set_asset_word(bank, word, value);
    }

    /// Word setter for literal constants the game writes (0 clears, 0x7fff
    /// white fills, fixed flash colors, ...).
    pub(crate) fn set_main_color_constant(&mut self, index: usize, value: u16) {
        self.display.palette_buffer.set_main_color(index, value);
        write_le_u16(self.ram, MAIN_PALETTE_BUFFER + index * 2, value);
        self.mirror()
            .set_constant_word(zelda3_palette::Bank::Main, index, value);
    }

    pub(crate) fn set_aux_color_constant(&mut self, index: usize, value: u16) {
        self.display.palette_buffer.set_aux_color(index, value);
        write_le_u16(self.ram, AUX_PALETTE_BUFFER + index * 2, value);
        let (bank, word) = Self::aux_alias_target(index);
        self.mirror().set_constant_word(bank, word, value);
    }

    /// Copy one palette word between shadow banks, mirroring provenance.
    /// Replaces the `let c = ...color(i); set_..._color(j, c)` pattern.
    pub(crate) fn copy_color(
        &mut self,
        from: (zelda3_palette::Bank, usize),
        to: (zelda3_palette::Bank, usize),
    ) {
        let value = match from.0 {
            zelda3_palette::Bank::Main => self.display.palette_buffer.main_color(from.1),
            zelda3_palette::Bank::Aux => self.display.palette_buffer.aux_color(from.1),
            zelda3_palette::Bank::Backup => {
                let bytes = self.display.palette_buffer.overworld_palette_backup();
                let offset = from.1 * 2;
                u16::from(bytes[offset]) | (u16::from(bytes[offset + 1]) << 8)
            }
        };
        match to.0 {
            zelda3_palette::Bank::Main => {
                self.display.palette_buffer.set_main_color(to.1, value);
                write_le_u16(self.ram, MAIN_PALETTE_BUFFER + to.1 * 2, value);
            }
            zelda3_palette::Bank::Aux => {
                self.display.palette_buffer.set_aux_color(to.1, value);
                write_le_u16(self.ram, AUX_PALETTE_BUFFER + to.1 * 2, value);
            }
            zelda3_palette::Bank::Backup => {
                unreachable!("no single-word backup writes exist");
            }
        }
        self.mirror().copy_word(from, to);
    }

    /// Swap two palette words within one shadow bank, updating shadow, RAM, and
    /// the provenance mirror (each swapped word keeps its own value + source
    /// tag). Backdrop of the translucency A<->B band swap.
    pub(crate) fn swap_colors(
        &mut self,
        a: (zelda3_palette::Bank, usize),
        b: (zelda3_palette::Bank, usize),
    ) {
        debug_assert_eq!(a.0, b.0, "swap_colors operates within a single bank");
        let read =
            |buffer: &PaletteBufferState, bank: zelda3_palette::Bank, index: usize| match bank {
                zelda3_palette::Bank::Main => buffer.main_color(index),
                zelda3_palette::Bank::Aux => buffer.aux_color(index),
                zelda3_palette::Bank::Backup => {
                    let bytes = buffer.overworld_palette_backup();
                    let offset = index * 2;
                    u16::from(bytes[offset]) | (u16::from(bytes[offset + 1]) << 8)
                }
            };
        let va = read(&self.display.palette_buffer, a.0, a.1);
        let vb = read(&self.display.palette_buffer, b.0, b.1);
        let mut write = |bank: zelda3_palette::Bank, index: usize, value: u16| match bank {
            zelda3_palette::Bank::Main => {
                self.display.palette_buffer.set_main_color(index, value);
                write_le_u16(self.ram, MAIN_PALETTE_BUFFER + index * 2, value);
            }
            zelda3_palette::Bank::Aux => {
                self.display.palette_buffer.set_aux_color(index, value);
                write_le_u16(self.ram, AUX_PALETTE_BUFFER + index * 2, value);
            }
            zelda3_palette::Bank::Backup => unreachable!("no single-word backup swaps exist"),
        };
        write(a.0, a.1, vb);
        write(b.0, b.1, va);
        self.mirror().swap_words(a, b);
    }

    /// Apply one of the game's pure palette transforms to a main-bank word
    /// range (word indices), updating shadow, RAM, and mirror with the same
    /// math. Replaces the filter/restore/whiten loops.
    pub(crate) fn transform_main_range(
        &mut self,
        from_word: usize,
        to_word: usize,
        transform: PaletteTransform,
    ) {
        for index in from_word..to_word {
            let main = self.display.palette_buffer.main_color(index);
            let aux = self.display.palette_buffer.aux_color(index);
            let next = transform.apply(main, aux);
            self.display.palette_buffer.set_main_color(index, next);
            write_le_u16(self.ram, MAIN_PALETTE_BUFFER + index * 2, next);
        }
        self.mirror()
            .transform_main_range(from_word, to_word, |main, aux| transform.apply(main, aux));
    }

    pub(crate) fn clear_overworld_aux_or_main_offset(&mut self) {
        self.display
            .palette_buffer
            .clear_overworld_aux_or_main_offset();
        write_le_u16(self.ram, OVERWORLD_PALETTE_AUX_OR_MAIN, 0);
    }

    pub(crate) fn select_overworld_aux_palette_offset(&mut self) {
        self.display
            .palette_buffer
            .select_overworld_aux_palette_offset();
        write_le_u16(self.ram, OVERWORLD_PALETTE_AUX_OR_MAIN, 0x0200);
    }

    pub(crate) fn keep_overworld_aux_or_main_low_byte(&mut self) {
        self.display
            .palette_buffer
            .keep_overworld_aux_or_main_low_byte();
        write_le_u16(
            self.ram,
            OVERWORLD_PALETTE_AUX_OR_MAIN,
            self.display.palette_buffer.overworld_aux_or_main_offset(),
        );
    }

    pub(crate) fn clear_main_full(&mut self) {
        self.display.palette_buffer.clear_main_full();
        self.ram[MAIN_PALETTE_BUFFER..MAIN_PALETTE_BUFFER + PALETTE_BANK_BYTES].fill(0);
        self.mirror().fill_constant_range(
            zelda3_palette::Bank::Main,
            0,
            zelda3_palette::PALETTE_WORDS,
            0,
        );
    }

    /// Import the reset/initializer-owned palette values without writing RAM.
    /// Only main color zero was cleared by Startup_InitializeMemory; untouched
    /// words may still contain the machine's power-on WRAM value.
    pub(crate) fn initialize_mirror_from_buffers(&mut self) {
        for (bank, base) in [
            (zelda3_palette::Bank::Main, MAIN_PALETTE_BUFFER),
            (zelda3_palette::Bank::Aux, AUX_PALETTE_BUFFER),
            (zelda3_palette::Bank::Backup, MAPBAK_PALETTE),
        ] {
            for word in 0..zelda3_palette::PALETTE_WORDS {
                let value = read_le_u16(self.ram, base + word * 2);
                self.mirror().set_constant_word(bank, word, value);
            }
        }
    }

    #[track_caller]
    pub(crate) fn copy_aux_visible_from(&mut self, palette: &[u8]) {
        self.copy_aux_range_from_tagged(
            0,
            PALETTE_VISIBLE_BYTES,
            palette,
            PaletteSliceSource::Unannotated,
        );
    }

    #[track_caller]
    pub(crate) fn copy_aux_visible_from_tagged(
        &mut self,
        palette: &[u8],
        source: PaletteSliceSource,
    ) {
        self.copy_aux_range_from_tagged(0, PALETTE_VISIBLE_BYTES, palette, source);
    }

    #[track_caller]
    pub(crate) fn copy_aux_full_from_tagged(&mut self, palette: &[u8], source: PaletteSliceSource) {
        self.copy_aux_range_from_tagged(0, PALETTE_BANK_BYTES, palette, source);
    }

    #[track_caller]
    pub(crate) fn backup_overworld_palette_from(&mut self, palette: &[u8]) {
        self.backup_overworld_palette_from_tagged(palette, PaletteSliceSource::Unannotated);
    }

    #[track_caller]
    pub(crate) fn backup_overworld_palette_from_tagged(
        &mut self,
        palette: &[u8],
        source: PaletteSliceSource,
    ) {
        let len = self
            .display
            .palette_buffer
            .backup_overworld_palette_from(palette);
        self.ram[MAPBAK_PALETTE..MAPBAK_PALETTE + len].copy_from_slice(&palette[..len]);
        self.mirror_slice_write(zelda3_palette::Bank::Backup, 0, len, palette, source);
    }

    #[track_caller]
    pub(crate) fn copy_main_full_from_tagged(
        &mut self,
        palette: &[u8],
        source: PaletteSliceSource,
    ) {
        self.copy_main_range_from_tagged(0, PALETTE_BANK_BYTES, palette, source);
    }

    #[track_caller]
    pub(crate) fn copy_main_palette_bytes(&mut self, src: &[u8], len: usize) {
        self.copy_main_range_from_tagged(
            0,
            len.min(PALETTE_BANK_BYTES),
            src,
            PaletteSliceSource::Unannotated,
        );
    }

    #[track_caller]
    pub(crate) fn copy_main_palette_bytes_tagged(
        &mut self,
        src: &[u8],
        len: usize,
        source: PaletteSliceSource,
    ) {
        self.copy_main_range_from_tagged(0, len.min(PALETTE_BANK_BYTES), src, source);
    }

    pub(crate) fn set_sp0l(&mut self, value: u8) {
        self.display.palette_buffer.set_sprite_palette_0_left(value);
        self.ram[PALETTE_SP0L] = value;
    }

    pub(crate) fn set_sp5l(&mut self, value: u8) {
        self.display.palette_buffer.set_sprite_palette_5_left(value);
        self.ram[PALETTE_SP5L] = value;
    }

    pub(crate) fn set_sp6l(&mut self, value: u8) {
        self.display.palette_buffer.set_sprite_palette_6_left(value);
        self.ram[PALETTE_SP6L] = value;
    }

    pub(crate) fn set_palette_main_indoors(&mut self, value: u8) {
        self.display.palette_buffer.set_main_palette_indoors(value);
        self.ram[PALETTE_MAIN_INDOORS] = value;
    }

    pub(crate) fn set_hud_palette(&mut self, value: u8) {
        self.display.palette_buffer.set_hud_palette(value);
        self.ram[HUD_PALETTE] = value;
    }

    pub(crate) fn set_sp6r_indoors(&mut self, value: u8) {
        self.display
            .palette_buffer
            .set_sprite_palette_6_right_indoors(value);
        self.ram[PALETTE_SP6R_INDOORS] = value;
    }

    pub(crate) fn set_overworld_palette_aux2_hi(&mut self, value: u8) {
        self.display
            .palette_buffer
            .set_overworld_palette_aux2_hi(value);
        self.ram[OVERWORLD_PALETTE_AUX2_BP5TO7_HI] = value;
    }

    pub(crate) fn set_overworld_palette_aux3_lo(&mut self, value: u8) {
        self.display
            .palette_buffer
            .set_overworld_palette_aux3_lo(value);
        self.ram[OVERWORLD_PALETTE_AUX3_BP7_LO] = value;
    }

    pub(crate) fn set_bg_tile_animation_countdown(&mut self, value: u16) {
        self.display.reset_bg_tile_animation_countdown(value);
        write_le_u16(self.ram, BG_TILE_ANIMATION_COUNTDOWN, value);
    }

    pub(crate) fn set_overworld_palette_mode(&mut self, value: u8) {
        self.display
            .palette_buffer
            .set_overworld_palette_mode(value);
        self.ram[OVERWORLD_PALETTE_MODE] = value;
    }

    #[track_caller]
    pub(crate) fn copy_aux_range_from_tagged(
        &mut self,
        start: usize,
        len: usize,
        src: &[u8],
        source: PaletteSliceSource,
    ) {
        let len = self
            .display
            .palette_buffer
            .copy_aux_range_from(start, len, src);
        self.ram[AUX_PALETTE_BUFFER + start..AUX_PALETTE_BUFFER + start + len]
            .copy_from_slice(&src[..len]);
        self.mirror_slice_write(zelda3_palette::Bank::Aux, start, len, src, source);
    }

    #[track_caller]
    pub(crate) fn copy_main_range_from_tagged(
        &mut self,
        start: usize,
        len: usize,
        src: &[u8],
        source: PaletteSliceSource,
    ) {
        let len = self
            .display
            .palette_buffer
            .copy_main_range_from(start, len, src);
        self.ram[MAIN_PALETTE_BUFFER + start..MAIN_PALETTE_BUFFER + start + len]
            .copy_from_slice(&src[..len]);
        self.mirror_slice_write(zelda3_palette::Bank::Main, start, len, src, source);
    }

    /// Mirror a bulk byte-slice write into a shadow bank. `start`/`len` are
    /// byte offsets/lengths within the bank (as the shadow copies use).
    #[track_caller]
    pub(super) fn mirror_slice_write(
        &mut self,
        bank: zelda3_palette::Bank,
        start: usize,
        len: usize,
        src: &[u8],
        source: PaletteSliceSource,
    ) {
        let start_word = start / 2;
        let words = len / 2;
        match source {
            PaletteSliceSource::AssetBytes => {
                for word in 0..words {
                    let offset = word * 2;
                    if offset + 1 >= src.len() {
                        break;
                    }
                    let value = u16::from(src[offset]) | (u16::from(src[offset + 1]) << 8);
                    self.mirror().set_asset_word(bank, start_word + word, value);
                }
            }
            PaletteSliceSource::MirrorBank(from_bank) => {
                // The source slice starts at the source bank's word 0; the
                // destination starts at `start_word`.
                for word in 0..words {
                    self.mirror()
                        .copy_word((from_bank, word), (bank, start_word + word));
                }
            }
            PaletteSliceSource::Unannotated => {
                provenance_trace_unannotated(
                    match bank {
                        zelda3_palette::Bank::Main => "main-range",
                        zelda3_palette::Bank::Aux => "aux-range",
                        zelda3_palette::Bank::Backup => "backup-range",
                    },
                    start_word,
                );
                self.mirror().set_unknown_range(bank, start_word, words);
            }
        }
    }
}

