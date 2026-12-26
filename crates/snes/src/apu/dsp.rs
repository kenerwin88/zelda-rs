//! SNES S-DSP voice, envelope, Gaussian interpolation, and echo engine.

const DSP_RATE_VALUES: [u16; 32] = [
    0, 2048, 1536, 1280, 1024, 768, 640, 512, 384, 320, 256, 192, 160, 128, 96, 80, 64, 48, 40, 32,
    24, 20, 16, 12, 10, 8, 6, 5, 4, 3, 2, 1,
];

const DSP_GAUSS_VALUES: [i32; 512] = [
    0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000,
    0x000, 0x000, 0x000, 0x001, 0x001, 0x001, 0x001, 0x001, 0x001, 0x001, 0x001, 0x001, 0x001,
    0x001, 0x002, 0x002, 0x002, 0x002, 0x002, 0x002, 0x002, 0x003, 0x003, 0x003, 0x003, 0x003,
    0x004, 0x004, 0x004, 0x004, 0x004, 0x005, 0x005, 0x005, 0x005, 0x006, 0x006, 0x006, 0x006,
    0x007, 0x007, 0x007, 0x008, 0x008, 0x008, 0x009, 0x009, 0x009, 0x00A, 0x00A, 0x00A, 0x00B,
    0x00B, 0x00B, 0x00C, 0x00C, 0x00D, 0x00D, 0x00E, 0x00E, 0x00F, 0x00F, 0x00F, 0x010, 0x010,
    0x011, 0x011, 0x012, 0x013, 0x013, 0x014, 0x014, 0x015, 0x015, 0x016, 0x017, 0x017, 0x018,
    0x018, 0x019, 0x01A, 0x01B, 0x01B, 0x01C, 0x01D, 0x01D, 0x01E, 0x01F, 0x020, 0x020, 0x021,
    0x022, 0x023, 0x024, 0x024, 0x025, 0x026, 0x027, 0x028, 0x029, 0x02A, 0x02B, 0x02C, 0x02D,
    0x02E, 0x02F, 0x030, 0x031, 0x032, 0x033, 0x034, 0x035, 0x036, 0x037, 0x038, 0x03A, 0x03B,
    0x03C, 0x03D, 0x03E, 0x040, 0x041, 0x042, 0x043, 0x045, 0x046, 0x047, 0x049, 0x04A, 0x04C,
    0x04D, 0x04E, 0x050, 0x051, 0x053, 0x054, 0x056, 0x057, 0x059, 0x05A, 0x05C, 0x05E, 0x05F,
    0x061, 0x063, 0x064, 0x066, 0x068, 0x06A, 0x06B, 0x06D, 0x06F, 0x071, 0x073, 0x075, 0x076,
    0x078, 0x07A, 0x07C, 0x07E, 0x080, 0x082, 0x084, 0x086, 0x089, 0x08B, 0x08D, 0x08F, 0x091,
    0x093, 0x096, 0x098, 0x09A, 0x09C, 0x09F, 0x0A1, 0x0A3, 0x0A6, 0x0A8, 0x0AB, 0x0AD, 0x0AF,
    0x0B2, 0x0B4, 0x0B7, 0x0BA, 0x0BC, 0x0BF, 0x0C1, 0x0C4, 0x0C7, 0x0C9, 0x0CC, 0x0CF, 0x0D2,
    0x0D4, 0x0D7, 0x0DA, 0x0DD, 0x0E0, 0x0E3, 0x0E6, 0x0E9, 0x0EC, 0x0EF, 0x0F2, 0x0F5, 0x0F8,
    0x0FB, 0x0FE, 0x101, 0x104, 0x107, 0x10B, 0x10E, 0x111, 0x114, 0x118, 0x11B, 0x11E, 0x122,
    0x125, 0x129, 0x12C, 0x130, 0x133, 0x137, 0x13A, 0x13E, 0x141, 0x145, 0x148, 0x14C, 0x150,
    0x153, 0x157, 0x15B, 0x15F, 0x162, 0x166, 0x16A, 0x16E, 0x172, 0x176, 0x17A, 0x17D, 0x181,
    0x185, 0x189, 0x18D, 0x191, 0x195, 0x19A, 0x19E, 0x1A2, 0x1A6, 0x1AA, 0x1AE, 0x1B2, 0x1B7,
    0x1BB, 0x1BF, 0x1C3, 0x1C8, 0x1CC, 0x1D0, 0x1D5, 0x1D9, 0x1DD, 0x1E2, 0x1E6, 0x1EB, 0x1EF,
    0x1F3, 0x1F8, 0x1FC, 0x201, 0x205, 0x20A, 0x20F, 0x213, 0x218, 0x21C, 0x221, 0x226, 0x22A,
    0x22F, 0x233, 0x238, 0x23D, 0x241, 0x246, 0x24B, 0x250, 0x254, 0x259, 0x25E, 0x263, 0x267,
    0x26C, 0x271, 0x276, 0x27B, 0x280, 0x284, 0x289, 0x28E, 0x293, 0x298, 0x29D, 0x2A2, 0x2A6,
    0x2AB, 0x2B0, 0x2B5, 0x2BA, 0x2BF, 0x2C4, 0x2C9, 0x2CE, 0x2D3, 0x2D8, 0x2DC, 0x2E1, 0x2E6,
    0x2EB, 0x2F0, 0x2F5, 0x2FA, 0x2FF, 0x304, 0x309, 0x30E, 0x313, 0x318, 0x31D, 0x322, 0x326,
    0x32B, 0x330, 0x335, 0x33A, 0x33F, 0x344, 0x349, 0x34E, 0x353, 0x357, 0x35C, 0x361, 0x366,
    0x36B, 0x370, 0x374, 0x379, 0x37E, 0x383, 0x388, 0x38C, 0x391, 0x396, 0x39B, 0x39F, 0x3A4,
    0x3A9, 0x3AD, 0x3B2, 0x3B7, 0x3BB, 0x3C0, 0x3C5, 0x3C9, 0x3CE, 0x3D2, 0x3D7, 0x3DC, 0x3E0,
    0x3E5, 0x3E9, 0x3ED, 0x3F2, 0x3F6, 0x3FB, 0x3FF, 0x403, 0x408, 0x40C, 0x410, 0x415, 0x419,
    0x41D, 0x421, 0x425, 0x42A, 0x42E, 0x432, 0x436, 0x43A, 0x43E, 0x442, 0x446, 0x44A, 0x44E,
    0x452, 0x455, 0x459, 0x45D, 0x461, 0x465, 0x468, 0x46C, 0x470, 0x473, 0x477, 0x47A, 0x47E,
    0x481, 0x485, 0x488, 0x48C, 0x48F, 0x492, 0x496, 0x499, 0x49C, 0x49F, 0x4A2, 0x4A6, 0x4A9,
    0x4AC, 0x4AF, 0x4B2, 0x4B5, 0x4B7, 0x4BA, 0x4BD, 0x4C0, 0x4C3, 0x4C5, 0x4C8, 0x4CB, 0x4CD,
    0x4D0, 0x4D2, 0x4D5, 0x4D7, 0x4D9, 0x4DC, 0x4DE, 0x4E0, 0x4E3, 0x4E5, 0x4E7, 0x4E9, 0x4EB,
    0x4ED, 0x4EF, 0x4F1, 0x4F3, 0x4F5, 0x4F6, 0x4F8, 0x4FA, 0x4FB, 0x4FD, 0x4FF, 0x500, 0x502,
    0x503, 0x504, 0x506, 0x507, 0x508, 0x50A, 0x50B, 0x50C, 0x50D, 0x50E, 0x50F, 0x510, 0x511,
    0x511, 0x512, 0x513, 0x514, 0x514, 0x515, 0x516, 0x516, 0x517, 0x517, 0x517, 0x518, 0x518,
    0x518, 0x518, 0x518, 0x519, 0x519,
];

pub(super) const DSP_MVOLL: u8 = 0x0c;
pub(super) const DSP_EFB: u8 = 0x0d;
pub(super) const DSP_FIR0: u8 = 0x0f;
pub(super) const DSP_MVOLR: u8 = 0x1c;
pub(super) const DSP_EVOLL: u8 = 0x2c;
pub(super) const DSP_PMON: u8 = 0x2d;
pub(super) const DSP_EVOLR: u8 = 0x3c;
pub(super) const DSP_NON: u8 = 0x3d;
pub(super) const DSP_KON: u8 = 0x4c;
pub(super) const DSP_EON: u8 = 0x4d;
pub(super) const DSP_KOF: u8 = 0x5c;
pub(super) const DSP_DIR: u8 = 0x5d;
pub(super) const DSP_FLG: u8 = 0x6c;
pub(super) const DSP_ESA: u8 = 0x6d;
pub(super) const DSP_ENDX: u8 = 0x7c;
pub(super) const DSP_EDL: u8 = 0x7d;
pub(super) const DSP_SAMPLE_BUFFER_LEN: usize = 534 * 2;
// S-DSP power-on register image used by Snes9x 1.63's SPC_DSP core. The
// Zelda driver intentionally reads the previous EDL value during echo setup,
// so these externally visible reset bytes are part of program state rather
// than renderer-specific implementation detail.
pub(super) const DSP_POWER_ON_REGISTERS: [u8; 0x80] = [
    0x45, 0x8b, 0x5a, 0x9a, 0xe4, 0x82, 0x1b, 0x78, 0x00, 0x00, 0xaa, 0x96, 0x89, 0x0e, 0xe0, 0x80,
    0x2a, 0x49, 0x3d, 0xba, 0x14, 0xa0, 0xac, 0xc5, 0x00, 0x00, 0x51, 0xbb, 0x9c, 0x4e, 0x7b, 0xff,
    0xf4, 0xfd, 0x57, 0x32, 0x37, 0xd9, 0x42, 0x22, 0x00, 0x00, 0x5b, 0x3c, 0x9f, 0x1b, 0x87, 0x9a,
    0x6f, 0x27, 0xaf, 0x7b, 0xe5, 0x68, 0x0a, 0xd9, 0x00, 0x00, 0x9a, 0xc5, 0x9c, 0x4e, 0x7b, 0xff,
    0xea, 0x21, 0x78, 0x4f, 0xdd, 0xed, 0x24, 0x14, 0x00, 0x00, 0x77, 0xb1, 0xd1, 0x36, 0xc1, 0x67,
    0x52, 0x57, 0x46, 0x3d, 0x59, 0xf4, 0x87, 0xa4, 0x00, 0x00, 0x7e, 0x44, 0x00, 0x4e, 0x7b, 0xff,
    0x75, 0xf5, 0x06, 0x97, 0x10, 0xc3, 0x24, 0xbb, 0x00, 0x00, 0x7b, 0x7a, 0xe0, 0x60, 0x12, 0x0f,
    0xf7, 0x74, 0x1c, 0xe5, 0x39, 0x3d, 0x73, 0xc1, 0x00, 0x00, 0x7a, 0xb3, 0xff, 0x4e, 0x7b, 0xff,
];
pub const DSP_SAVELOAD_SIZE: usize = 3024;

fn clip_i16(value: i32) -> i32 {
    value.clamp(-0x8000, 0x7fff)
}

fn clip_i16_cast(value: i32) -> i32 {
    value as i16 as i32
}

fn clip_15(value: i32) -> i16 {
    ((value & 0x7fff) << 1) as i16 >> 1
}

/// Apply the SNES DSP's four-tap Gaussian interpolation to four consecutive
/// decoded BRR samples. `offset` is the eight-bit fractional sample position.
pub fn dsp_gaussian_interpolate(oldest: i16, older: i16, old: i16, new: i16, offset: u8) -> i16 {
    let offset = usize::from(offset);
    let mut out = (DSP_GAUSS_VALUES[0xff - offset] * i32::from(oldest)) >> 11;
    out += (DSP_GAUSS_VALUES[0x1ff - offset] * i32::from(older)) >> 11;
    out += (DSP_GAUSS_VALUES[0x100 + offset] * i32::from(old)) >> 11;
    out = clip_i16_cast(out);
    out += (DSP_GAUSS_VALUES[offset] * i32::from(new)) >> 11;
    (clip_i16(out) & !1) as i16
}

fn dsp_exp_decrease_gain(gain: u16) -> u16 {
    let step = ((gain as i32 - 1) >> 8) + 1;
    (gain as i32 - step) as u16
}

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize, Default)]
pub struct DspChannel {
    pub pitch: u16,
    pub pitch_counter: u16,
    pub pitch_modulation: bool,
    pub decode_buffer: [i16; 19],
    pub srcn: u8,
    pub decode_offset: u16,
    pub previous_flags: u8,
    pub old: i16,
    pub older: i16,
    pub use_noise: bool,
    pub adsr_rates: [u16; 4],
    pub rate_counter: u16,
    pub adsr_state: u8,
    pub sustain_level: u16,
    pub use_gain: bool,
    pub gain_mode: u8,
    pub direct_gain: bool,
    pub gain_value: u16,
    pub gain: u16,
    pub key_on: bool,
    pub key_off: bool,
    pub sample_out: i16,
    pub volume_l: i8,
    pub volume_r: i8,
    pub echo_enable: bool,
}

impl DspChannel {
    fn save_c_saveload(&self, out: &mut [u8]) {
        debug_assert_eq!(out.len(), 86);
        put_u16(out, 0, self.pitch);
        put_u16(out, 2, self.pitch_counter);
        out[4] = self.pitch_modulation as u8;
        for (i, &value) in self.decode_buffer.iter().enumerate() {
            put_i16(out, 6 + i * 2, value);
        }
        out[44] = self.srcn;
        put_u16(out, 46, self.decode_offset);
        out[48] = self.previous_flags;
        put_i16(out, 50, self.old);
        put_i16(out, 52, self.older);
        out[54] = self.use_noise as u8;
        for (i, &value) in self.adsr_rates.iter().enumerate() {
            put_u16(out, 56 + i * 2, value);
        }
        put_u16(out, 64, self.rate_counter);
        out[66] = self.adsr_state;
        put_u16(out, 68, self.sustain_level);
        out[70] = self.use_gain as u8;
        out[71] = self.gain_mode;
        out[72] = self.direct_gain as u8;
        put_u16(out, 74, self.gain_value);
        put_u16(out, 76, self.gain);
        out[78] = self.key_on as u8;
        out[79] = self.key_off as u8;
        put_i16(out, 80, self.sample_out);
        out[82] = self.volume_l as u8;
        out[83] = self.volume_r as u8;
        out[84] = self.echo_enable as u8;
    }

    fn load_c_saveload(&mut self, data: &[u8]) {
        debug_assert_eq!(data.len(), 86);
        self.pitch = get_u16(data, 0);
        self.pitch_counter = get_u16(data, 2);
        self.pitch_modulation = data[4] != 0;
        for (i, value) in self.decode_buffer.iter_mut().enumerate() {
            *value = get_i16(data, 6 + i * 2);
        }
        self.srcn = data[44];
        self.decode_offset = get_u16(data, 46);
        self.previous_flags = data[48];
        self.old = get_i16(data, 50);
        self.older = get_i16(data, 52);
        self.use_noise = data[54] != 0;
        for (i, value) in self.adsr_rates.iter_mut().enumerate() {
            *value = get_u16(data, 56 + i * 2);
        }
        self.rate_counter = get_u16(data, 64);
        self.adsr_state = data[66];
        self.sustain_level = get_u16(data, 68);
        self.use_gain = data[70] != 0;
        self.gain_mode = data[71];
        self.direct_gain = data[72] != 0;
        self.gain_value = get_u16(data, 74);
        self.gain = get_u16(data, 76);
        self.key_on = data[78] != 0;
        self.key_off = data[79] != 0;
        self.sample_out = get_i16(data, 80);
        self.volume_l = data[82] as i8;
        self.volume_r = data[83] as i8;
        self.echo_enable = data[84] != 0;
    }
}

fn put_u16(out: &mut [u8], offset: usize, value: u16) {
    out[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

pub(super) fn put_u32(out: &mut [u8], offset: usize, value: u32) {
    out[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

fn put_i16(out: &mut [u8], offset: usize, value: i16) {
    out[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

fn get_u16(data: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([data[offset], data[offset + 1]])
}

pub(super) fn get_u32(data: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        data[offset],
        data[offset + 1],
        data[offset + 2],
        data[offset + 3],
    ])
}

fn get_i16(data: &[u8], offset: usize) -> i16 {
    i16::from_le_bytes([data[offset], data[offset + 1]])
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DspState {
    pub ram: Vec<u8>,
    pub channel: [DspChannel; 8],
    pub dir_page: u16,
    pub even_cycle: bool,
    pub mute: bool,
    pub reset_flag: bool,
    pub master_volume_l: i8,
    pub master_volume_r: i8,
    pub noise_sample: i16,
    pub noise_rate: u16,
    pub noise_counter: u16,
    pub echo_writes: bool,
    pub echo_volume_l: i8,
    pub echo_volume_r: i8,
    pub feedback_volume: i8,
    pub echo_buffer_adr: u16,
    pub echo_delay: u16,
    pub echo_remain: u16,
    pub echo_buffer_index: u16,
    pub fir_buffer_index: u8,
    pub fir_values: [i8; 8],
    pub fir_buffer_l: [i16; 8],
    pub fir_buffer_r: [i16; 8],
    pub sample_buffer: Vec<i16>,
    pub sample_offset: u16,
    #[serde(skip, default)]
    key_on_pipeline: [u8; 8],
    #[serde(skip, default)]
    pub debug_voice_samples: [Vec<i16>; 8],
}

impl Default for DspState {
    fn default() -> Self {
        let mut dsp = Self {
            ram: vec![0; 0x80],
            channel: [DspChannel::default(); 8],
            dir_page: 0,
            even_cycle: false,
            mute: true,
            reset_flag: true,
            master_volume_l: 0,
            master_volume_r: 0,
            noise_sample: -0x4000,
            noise_rate: 0,
            noise_counter: 0,
            echo_writes: false,
            echo_volume_l: 0,
            echo_volume_r: 0,
            feedback_volume: 0,
            echo_buffer_adr: 0,
            echo_delay: 1,
            echo_remain: 1,
            echo_buffer_index: 0,
            fir_buffer_index: 0,
            fir_values: [0; 8],
            fir_buffer_l: [0; 8],
            fir_buffer_r: [0; 8],
            sample_buffer: vec![0; DSP_SAMPLE_BUFFER_LEN],
            sample_offset: 0,
            key_on_pipeline: [0; 8],
            debug_voice_samples: std::array::from_fn(|_| Vec::new()),
        };
        dsp.reset();
        dsp
    }
}

impl DspState {
    pub fn reset(&mut self) {
        self.ram.copy_from_slice(&DSP_POWER_ON_REGISTERS);
        self.channel = [DspChannel::default(); 8];
        self.dir_page = 0;
        self.even_cycle = false;
        self.mute = true;
        self.reset_flag = true;
        self.master_volume_l = 0;
        self.master_volume_r = 0;
        self.noise_sample = -0x4000;
        self.noise_rate = 0;
        self.noise_counter = 0;
        self.echo_writes = false;
        self.echo_volume_l = 0;
        self.echo_volume_r = 0;
        self.feedback_volume = 0;
        self.echo_buffer_adr = 0;
        self.echo_delay = 1;
        self.echo_remain = 1;
        self.echo_buffer_index = 0;
        self.fir_buffer_index = 0;
        self.fir_values = [0; 8];
        self.fir_buffer_l = [0; 8];
        self.fir_buffer_r = [0; 8];
        self.sample_buffer.fill(0);
        self.sample_offset = 0;
        self.key_on_pipeline = [0; 8];
    }

    pub fn save_c_saveload(&self) -> Vec<u8> {
        let mut out = vec![0; DSP_SAVELOAD_SIZE];
        out[0..0x80].copy_from_slice(&self.ram[..0x80]);
        for (i, channel) in self.channel.iter().enumerate() {
            channel.save_c_saveload(&mut out[128 + i * 86..128 + (i + 1) * 86]);
        }
        put_u16(&mut out, 816, self.dir_page);
        out[818] = self.even_cycle as u8;
        out[819] = self.mute as u8;
        out[820] = self.reset_flag as u8;
        out[821] = self.master_volume_l as u8;
        out[822] = self.master_volume_r as u8;
        put_i16(&mut out, 824, self.noise_sample);
        put_u16(&mut out, 826, self.noise_rate);
        put_u16(&mut out, 828, self.noise_counter);
        out[830] = self.echo_writes as u8;
        out[831] = self.echo_volume_l as u8;
        out[832] = self.echo_volume_r as u8;
        out[833] = self.feedback_volume as u8;
        put_u16(&mut out, 834, self.echo_buffer_adr);
        put_u16(&mut out, 836, self.echo_delay);
        put_u16(&mut out, 838, self.echo_remain);
        put_u16(&mut out, 840, self.echo_buffer_index);
        out[842] = self.fir_buffer_index;
        for (i, &value) in self.fir_values.iter().enumerate() {
            out[843 + i] = value as u8;
        }
        for (i, &value) in self.fir_buffer_l.iter().enumerate() {
            put_i16(&mut out, 852 + i * 2, value);
        }
        for (i, &value) in self.fir_buffer_r.iter().enumerate() {
            put_i16(&mut out, 868 + i * 2, value);
        }
        for (i, &value) in self
            .sample_buffer
            .iter()
            .take(DSP_SAMPLE_BUFFER_LEN)
            .enumerate()
        {
            put_i16(&mut out, 884 + i * 2, value);
        }
        put_u16(&mut out, 3020, self.sample_offset);
        out
    }

    pub fn load_c_saveload(&mut self, data: &[u8]) -> Result<(), String> {
        if data.len() != DSP_SAVELOAD_SIZE {
            return Err(format!(
                "invalid DSP saveload block: expected {DSP_SAVELOAD_SIZE}, got {}",
                data.len()
            ));
        }
        self.ram[..0x80].copy_from_slice(&data[0..0x80]);
        for i in 0..8 {
            self.channel[i].load_c_saveload(&data[128 + i * 86..128 + (i + 1) * 86]);
        }
        self.dir_page = get_u16(data, 816);
        self.even_cycle = data[818] != 0;
        self.mute = data[819] != 0;
        self.reset_flag = data[820] != 0;
        self.master_volume_l = data[821] as i8;
        self.master_volume_r = data[822] as i8;
        self.noise_sample = get_i16(data, 824);
        self.noise_rate = get_u16(data, 826);
        self.noise_counter = get_u16(data, 828);
        self.echo_writes = data[830] != 0;
        self.echo_volume_l = data[831] as i8;
        self.echo_volume_r = data[832] as i8;
        self.feedback_volume = data[833] as i8;
        self.echo_buffer_adr = get_u16(data, 834);
        self.echo_delay = get_u16(data, 836);
        self.echo_remain = get_u16(data, 838);
        self.echo_buffer_index = get_u16(data, 840);
        self.fir_buffer_index = data[842];
        for (i, value) in self.fir_values.iter_mut().enumerate() {
            *value = data[843 + i] as i8;
        }
        for (i, value) in self.fir_buffer_l.iter_mut().enumerate() {
            *value = get_i16(data, 852 + i * 2);
        }
        for (i, value) in self.fir_buffer_r.iter_mut().enumerate() {
            *value = get_i16(data, 868 + i * 2);
        }
        if self.sample_buffer.len() != DSP_SAMPLE_BUFFER_LEN {
            self.sample_buffer.resize(DSP_SAMPLE_BUFFER_LEN, 0);
        }
        for (i, value) in self
            .sample_buffer
            .iter_mut()
            .enumerate()
            .take(DSP_SAMPLE_BUFFER_LEN)
        {
            *value = get_i16(data, 884 + i * 2);
        }
        self.sample_offset = get_u16(data, 3020);
        Ok(())
    }

    pub fn read(&self, adr: u8) -> u8 {
        self.ram[adr as usize]
    }

    pub fn write(&mut self, adr: u8, val: u8, _apu_ram: &[u8]) {
        let ch = (adr >> 4) as usize;
        match adr {
            0x00 | 0x10 | 0x20 | 0x30 | 0x40 | 0x50 | 0x60 | 0x70 => {
                self.channel[ch].volume_l = val as i8;
            }
            0x01 | 0x11 | 0x21 | 0x31 | 0x41 | 0x51 | 0x61 | 0x71 => {
                self.channel[ch].volume_r = val as i8;
            }
            0x02 | 0x12 | 0x22 | 0x32 | 0x42 | 0x52 | 0x62 | 0x72 => {
                self.channel[ch].pitch = (self.channel[ch].pitch & 0x3f00) | val as u16;
            }
            0x03 | 0x13 | 0x23 | 0x33 | 0x43 | 0x53 | 0x63 | 0x73 => {
                self.channel[ch].pitch =
                    ((self.channel[ch].pitch & 0x00ff) | ((val as u16) << 8)) & 0x3fff;
            }
            0x04 | 0x14 | 0x24 | 0x34 | 0x44 | 0x54 | 0x64 | 0x74 => {
                self.channel[ch].srcn = val;
            }
            0x05 | 0x15 | 0x25 | 0x35 | 0x45 | 0x55 | 0x65 | 0x75 => {
                self.channel[ch].adsr_rates[0] = DSP_RATE_VALUES[((val & 0x0f) * 2 + 1) as usize];
                self.channel[ch].adsr_rates[1] =
                    DSP_RATE_VALUES[(((val & 0x70) >> 4) * 2 + 16) as usize];
                self.channel[ch].use_gain = val & 0x80 == 0;
            }
            0x06 | 0x16 | 0x26 | 0x36 | 0x46 | 0x56 | 0x66 | 0x76 => {
                self.channel[ch].adsr_rates[2] = DSP_RATE_VALUES[(val & 0x1f) as usize];
                self.channel[ch].sustain_level = ((((val & 0xe0) >> 5) as u16) + 1) * 0x100;
            }
            0x07 | 0x17 | 0x27 | 0x37 | 0x47 | 0x57 | 0x67 | 0x77 => {
                self.channel[ch].direct_gain = val & 0x80 == 0;
                if val & 0x80 != 0 {
                    self.channel[ch].gain_mode = (val & 0x60) >> 5;
                    self.channel[ch].adsr_rates[3] = DSP_RATE_VALUES[(val & 0x1f) as usize];
                } else {
                    self.channel[ch].gain_value = ((val & 0x7f) as u16) * 16;
                }
            }
            DSP_MVOLL => self.master_volume_l = val as i8,
            DSP_MVOLR => self.master_volume_r = val as i8,
            DSP_EVOLL => self.echo_volume_l = val as i8,
            DSP_EVOLR => self.echo_volume_r = val as i8,
            DSP_KON => {
                for i in 0..8 {
                    self.channel[i].key_on = val & (1 << i) != 0;
                    if self.channel[i].key_on {
                        // The S-DSP polls KON every other sample. The poll below
                        // starts the internal five-sample voice-start pipeline.
                    }
                }
            }
            DSP_KOF => {
                for i in 0..8 {
                    self.channel[i].key_off = val & (1 << i) != 0;
                    if self.channel[i].key_off {
                        self.channel[i].adsr_state = 4;
                    }
                }
            }
            DSP_FLG => {
                self.reset_flag = val & 0x80 != 0;
                self.mute = val & 0x40 != 0;
                self.echo_writes = val & 0x20 == 0;
                self.noise_rate = DSP_RATE_VALUES[(val & 0x1f) as usize];
            }
            DSP_ENDX => {
                self.ram[DSP_ENDX as usize] = 0;
                return;
            }
            DSP_EFB => self.feedback_volume = val as i8,
            DSP_PMON => {
                for i in 0..8 {
                    self.channel[i].pitch_modulation = val & (1 << i) != 0;
                }
            }
            DSP_NON => {
                for i in 0..8 {
                    self.channel[i].use_noise = val & (1 << i) != 0;
                }
            }
            DSP_EON => {
                for i in 0..8 {
                    self.channel[i].echo_enable = val & (1 << i) != 0;
                }
            }
            DSP_DIR => self.dir_page = (val as u16) << 8,
            DSP_ESA => self.echo_buffer_adr = (val as u16) << 8,
            DSP_EDL => {
                self.echo_delay = ((val & 0x0f) as u16) * 512;
                if self.echo_delay == 0 {
                    self.echo_delay = 1;
                }
            }
            DSP_FIR0 | 0x1f | 0x2f | 0x3f | 0x4f | 0x5f | 0x6f | 0x7f => {
                self.fir_values[ch] = val as i8;
            }
            _ => {}
        }
        self.ram[adr as usize] = val;
    }

    pub fn cycle(&mut self, apu_ram: &mut [u8]) {
        if self.sample_offset == 0 {
            for samples in &mut self.debug_voice_samples {
                samples.clear();
            }
        }
        let mut total_l = 0;
        let mut total_r = 0;
        for i in 0..8 {
            self.advance_key_on_pipeline(apu_ram, i);
            self.cycle_channel(apu_ram, i);
            self.debug_voice_samples[i].push(self.channel[i].sample_out);
            total_l += (self.channel[i].sample_out as i32 * self.channel[i].volume_l as i32) >> 6;
            total_r += (self.channel[i].sample_out as i32 * self.channel[i].volume_r as i32) >> 6;
            total_l = clip_i16(total_l);
            total_r = clip_i16(total_r);
        }
        total_l = (total_l * self.master_volume_l as i32) >> 7;
        total_r = (total_r * self.master_volume_r as i32) >> 7;
        total_l = clip_i16(total_l);
        total_r = clip_i16(total_r);
        self.handle_echo(apu_ram, &mut total_l, &mut total_r);
        if self.mute {
            total_l = 0;
            total_r = 0;
        }
        self.handle_noise();
        if (self.sample_offset as usize) < 534 {
            let offset = self.sample_offset as usize * 2;
            self.sample_buffer[offset] = total_l as i16;
            self.sample_buffer[offset + 1] = total_r as i16;
            self.sample_offset += 1;
        }
        if self.even_cycle {
            for ch in 0..8 {
                if self.channel[ch].key_on {
                    self.channel[ch].key_on = false;
                    self.key_on_pipeline[ch] = 5;
                }
            }
        }
        self.even_cycle = !self.even_cycle;
    }

    fn advance_key_on_pipeline(&mut self, apu_ram: &[u8], ch: usize) {
        let delay = &mut self.key_on_pipeline[ch];
        if *delay == 0 {
            return;
        }
        *delay -= 1;
        if *delay != 0 {
            return;
        }

        self.channel[ch].previous_flags = 0;
        let sample_pointer = self.dir_page.wrapping_add(4 * self.channel[ch].srcn as u16);
        self.channel[ch].decode_offset = apu_ram[sample_pointer as usize] as u16
            | ((apu_ram[sample_pointer.wrapping_add(1) as usize] as u16) << 8);
        self.channel[ch].decode_buffer = [0; 19];
        self.channel[ch].gain = 0;
        self.channel[ch].adsr_state = if self.channel[ch].use_gain { 3 } else { 0 };
    }

    fn handle_echo(&mut self, apu_ram: &mut [u8], output_l: &mut i32, output_r: &mut i32) {
        let adr = self
            .echo_buffer_adr
            .wrapping_add(self.echo_buffer_index.wrapping_mul(4));
        let adr_usize = adr as usize;
        let fir_index = self.fir_buffer_index as usize;
        self.fir_buffer_l[fir_index] = ((apu_ram[adr_usize] as u16
            | ((apu_ram[(adr.wrapping_add(1)) as usize] as u16) << 8))
            as i16)
            >> 1;
        self.fir_buffer_r[fir_index] = ((apu_ram[(adr.wrapping_add(2)) as usize] as u16
            | ((apu_ram[(adr.wrapping_add(3)) as usize] as u16) << 8))
            as i16)
            >> 1;

        let mut sum_l = 0;
        let mut sum_r = 0;
        for i in 0..8 {
            let idx = (fir_index + i + 1) & 7;
            sum_l += (self.fir_buffer_l[idx] as i32 * self.fir_values[i] as i32) >> 6;
            sum_r += (self.fir_buffer_r[idx] as i32 * self.fir_values[i] as i32) >> 6;
            if i == 6 {
                sum_l = clip_i16_cast(sum_l);
                sum_r = clip_i16_cast(sum_r);
            }
        }
        sum_l = clip_i16(sum_l);
        sum_r = clip_i16(sum_r);

        *output_l = clip_i16(*output_l + ((sum_l * self.echo_volume_l as i32) >> 7));
        *output_r = clip_i16(*output_r + ((sum_r * self.echo_volume_r as i32) >> 7));

        let mut in_l = 0;
        let mut in_r = 0;
        for i in 0..8 {
            if self.channel[i].echo_enable {
                in_l += (self.channel[i].sample_out as i32 * self.channel[i].volume_l as i32) >> 6;
                in_r += (self.channel[i].sample_out as i32 * self.channel[i].volume_r as i32) >> 6;
                in_l = clip_i16(in_l);
                in_r = clip_i16(in_r);
            }
        }
        in_l = clip_i16(in_l + ((sum_l * self.feedback_volume as i32) >> 7)) & 0xfffe;
        in_r = clip_i16(in_r + ((sum_r * self.feedback_volume as i32) >> 7)) & 0xfffe;
        if self.echo_writes {
            apu_ram[adr_usize] = in_l as u8;
            apu_ram[(adr.wrapping_add(1)) as usize] = (in_l >> 8) as u8;
            apu_ram[(adr.wrapping_add(2)) as usize] = in_r as u8;
            apu_ram[(adr.wrapping_add(3)) as usize] = (in_r >> 8) as u8;
        }

        self.fir_buffer_index = (self.fir_buffer_index + 1) & 7;
        self.echo_buffer_index = self.echo_buffer_index.wrapping_add(1);
        self.echo_remain = self.echo_remain.wrapping_sub(1);
        if self.echo_remain == 0 {
            self.echo_remain = self.echo_delay;
            self.echo_buffer_index = 0;
        }
    }

    pub(super) fn cycle_channel(&mut self, apu_ram: &mut [u8], ch: usize) {
        let mut pitch = self.channel[ch].pitch;
        if ch > 0 && self.channel[ch].pitch_modulation {
            let factor = (self.channel[ch - 1].sample_out as i32 >> 4) + 0x400;
            let modulated = ((pitch as i32 * factor) >> 10) as u16;
            pitch = if modulated > 0x3fff {
                0x3fff
            } else {
                modulated
            };
        }
        let new_counter = self.channel[ch].pitch_counter as u32 + pitch as u32;
        if new_counter > 0xffff {
            self.decode_brr(apu_ram, ch);
        }
        self.channel[ch].pitch_counter = new_counter as u16;

        let mut sample = if self.channel[ch].use_noise {
            self.noise_sample
        } else {
            self.get_sample(
                ch,
                (self.channel[ch].pitch_counter >> 12) as usize,
                ((self.channel[ch].pitch_counter >> 4) & 0xff) as usize,
            )
        };

        if self.reset_flag {
            self.channel[ch].adsr_state = 4;
            self.channel[ch].gain = 0;
        }

        let doing_direct_gain = self.channel[ch].adsr_state != 4
            && self.channel[ch].use_gain
            && self.channel[ch].direct_gain;
        let rate = if self.channel[ch].adsr_state == 4 {
            0
        } else {
            self.channel[ch].adsr_rates[self.channel[ch].adsr_state as usize]
        };
        if self.channel[ch].adsr_state != 4 && !doing_direct_gain && rate != 0 {
            self.channel[ch].rate_counter = self.channel[ch].rate_counter.wrapping_add(1);
        }
        if self.channel[ch].adsr_state == 4
            || (!doing_direct_gain && self.channel[ch].rate_counter >= rate && rate != 0)
        {
            if self.channel[ch].adsr_state != 4 {
                self.channel[ch].rate_counter = 0;
            }
            self.handle_gain(ch);
        }
        if doing_direct_gain {
            self.channel[ch].gain = self.channel[ch].gain_value;
        }
        self.ram[(ch << 4) | 8] = (self.channel[ch].gain >> 4) as u8;
        sample = ((sample as i32 * self.channel[ch].gain as i32) >> 11) as i16;
        self.ram[(ch << 4) | 9] = (sample >> 7) as u8;
        self.channel[ch].sample_out = sample;
    }

    fn handle_gain(&mut self, ch: usize) {
        match self.channel[ch].adsr_state {
            0 => {
                let rate = self.channel[ch].adsr_rates[0];
                self.channel[ch].gain =
                    self.channel[ch]
                        .gain
                        .wrapping_add(if rate == 1 { 1024 } else { 32 });
                if self.channel[ch].gain >= 0x7e0 {
                    self.channel[ch].adsr_state = 1;
                }
                if self.channel[ch].gain > 0x7ff {
                    self.channel[ch].gain = 0x7ff;
                }
            }
            1 => {
                self.channel[ch].gain = dsp_exp_decrease_gain(self.channel[ch].gain);
                if self.channel[ch].gain < self.channel[ch].sustain_level {
                    self.channel[ch].adsr_state = 2;
                }
            }
            2 => {
                self.channel[ch].gain = dsp_exp_decrease_gain(self.channel[ch].gain);
            }
            3 => match self.channel[ch].gain_mode {
                0 => {
                    self.channel[ch].gain = self.channel[ch].gain.wrapping_sub(32);
                    if self.channel[ch].gain > 0x7ff {
                        self.channel[ch].gain = 0;
                    }
                }
                1 => {
                    self.channel[ch].gain = dsp_exp_decrease_gain(self.channel[ch].gain);
                }
                2 => {
                    self.channel[ch].gain = self.channel[ch].gain.wrapping_add(32);
                    if self.channel[ch].gain > 0x7ff {
                        self.channel[ch].gain = 0;
                    }
                }
                3 => {
                    self.channel[ch].gain = self.channel[ch]
                        .gain
                        .wrapping_add(if self.channel[ch].gain < 0x600 { 32 } else { 8 });
                    if self.channel[ch].gain > 0x7ff {
                        self.channel[ch].gain = 0;
                    }
                }
                _ => {}
            },
            4 => {
                self.channel[ch].gain = self.channel[ch].gain.wrapping_sub(8);
                if self.channel[ch].gain > 0x7ff {
                    self.channel[ch].gain = 0;
                }
            }
            _ => {}
        }
    }

    fn get_sample(&self, ch: usize, sample_num: usize, offset: usize) -> i16 {
        let news = self.channel[ch].decode_buffer[sample_num + 3] as i32;
        let olds = self.channel[ch].decode_buffer[sample_num + 2] as i32;
        let olders = self.channel[ch].decode_buffer[sample_num + 1] as i32;
        let oldests = self.channel[ch].decode_buffer[sample_num] as i32;
        dsp_gaussian_interpolate(
            oldests as i16,
            olders as i16,
            olds as i16,
            news as i16,
            offset as u8,
        )
    }

    fn decode_brr(&mut self, apu_ram: &[u8], ch: usize) {
        self.channel[ch].decode_buffer[0] = self.channel[ch].decode_buffer[16];
        self.channel[ch].decode_buffer[1] = self.channel[ch].decode_buffer[17];
        self.channel[ch].decode_buffer[2] = self.channel[ch].decode_buffer[18];
        if self.channel[ch].previous_flags == 1 || self.channel[ch].previous_flags == 3 {
            let sample_pointer = self.dir_page.wrapping_add(4 * self.channel[ch].srcn as u16);
            self.channel[ch].decode_offset = apu_ram[(sample_pointer.wrapping_add(2)) as usize]
                as u16
                | ((apu_ram[(sample_pointer.wrapping_add(3)) as usize] as u16) << 8);
            if self.channel[ch].previous_flags == 1 {
                self.channel[ch].adsr_state = 4;
                self.channel[ch].gain = 0;
            }
            self.ram[DSP_ENDX as usize] |= 1 << ch;
        }
        let header = apu_ram[self.channel[ch].decode_offset as usize];
        self.channel[ch].decode_offset = self.channel[ch].decode_offset.wrapping_add(1);
        let shift = header >> 4;
        let filter = (header & 0x0c) >> 2;
        self.channel[ch].previous_flags = header & 3;
        let mut cur_byte = 0;
        let mut old = self.channel[ch].old as i32;
        let mut older = self.channel[ch].older as i32;
        for i in 0..16 {
            let mut s;
            if i & 1 != 0 {
                s = (cur_byte & 0x0f) as i32;
            } else {
                cur_byte = apu_ram[self.channel[ch].decode_offset as usize];
                self.channel[ch].decode_offset = self.channel[ch].decode_offset.wrapping_add(1);
                s = (cur_byte >> 4) as i32;
            }
            if s > 7 {
                s -= 16;
            }
            if shift <= 0x0c {
                s = (s << shift) >> 1;
            } else {
                s = (s >> 3) << 12;
            }
            match filter {
                1 => s += old + (-old >> 4),
                2 => s += 2 * old + ((3 * -old) >> 5) - older + (older >> 4),
                3 => s += 2 * old + ((13 * -old) >> 6) - older + ((3 * older) >> 4),
                _ => {}
            }
            s = clip_i16(s);
            let clipped = clip_15(s);
            older = old;
            old = clipped as i32;
            self.channel[ch].decode_buffer[i + 3] = clipped;
        }
        self.channel[ch].older = older as i16;
        self.channel[ch].old = old as i16;
    }

    fn handle_noise(&mut self) {
        if self.noise_rate != 0 {
            self.noise_counter = self.noise_counter.wrapping_add(1);
        }
        if self.noise_counter >= self.noise_rate && self.noise_rate != 0 {
            let sample = self.noise_sample as i32;
            let bit = (sample & 1) ^ ((sample >> 1) & 1);
            self.noise_sample = clip_15(((sample >> 1) & 0x3fff) | (bit << 14));
            self.noise_counter = 0;
        }
    }

    pub fn get_samples(
        &mut self,
        sample_data: &mut [i16],
        samples_per_frame: usize,
        num_channels: usize,
    ) {
        if samples_per_frame == 0 {
            self.sample_offset = 0;
            return;
        }

        if samples_per_frame == 534 {
            if num_channels == 1 {
                for (sample, src) in sample_data
                    .iter_mut()
                    .take(samples_per_frame)
                    .zip(self.sample_buffer.chunks_exact(2))
                {
                    *sample = ((src[0] as i32 + src[1] as i32) >> 1) as i16;
                }
            } else {
                let count = samples_per_frame.saturating_mul(2).min(sample_data.len());
                sample_data[..count].copy_from_slice(&self.sample_buffer[..count]);
            }
            self.sample_offset = 0;
            return;
        }

        let adder = 534.0f32 / samples_per_frame as f32;
        let mut location = 0.0f32;
        if num_channels == 1 {
            for sample in sample_data.iter_mut().take(samples_per_frame) {
                let src = ((location as usize).min(533)) * 2;
                let left = self.sample_buffer[src];
                let right = self.sample_buffer[src + 1];
                *sample = ((left as i32 + right as i32) >> 1) as i16;
                location += adder;
            }
        } else {
            for i in 0..samples_per_frame {
                let dst = i * 2;
                if dst + 1 < sample_data.len() {
                    let src = ((location as usize).min(533)) * 2;
                    sample_data[dst] = self.sample_buffer[src];
                    sample_data[dst + 1] = self.sample_buffer[src + 1];
                }
                location += adder;
            }
        }
        self.sample_offset = 0;
    }

    /// Drain already-generated 32 kHz DSP samples without resampling them.
    ///
    /// Libretro frame callbacks alternate between 533 and 534 samples.  The
    /// older `get_samples` API always treats the internal buffer as a complete
    /// 534-sample block, so asking it for 533 samples drops one sample and
    /// breaks continuous waveform alignment.  This path preserves the DSP
    /// stream across arbitrary callback boundaries.
    pub fn drain_samples_exact(
        &mut self,
        sample_data: &mut [i16],
        samples: usize,
        num_channels: usize,
    ) -> Result<(), String> {
        let available = self.sample_offset as usize;
        if samples > available {
            return Err(format!(
                "requested {samples} exact DSP samples with only {available} available"
            ));
        }
        if num_channels != 1 && num_channels != 2 {
            return Err(format!(
                "exact DSP drain supports mono or stereo, got {num_channels} channels"
            ));
        }
        let required = samples.saturating_mul(num_channels);
        if sample_data.len() < required {
            return Err(format!(
                "exact DSP drain needs {required} output values, got {}",
                sample_data.len()
            ));
        }

        if num_channels == 1 {
            for (sample, src) in sample_data
                .iter_mut()
                .take(samples)
                .zip(self.sample_buffer.chunks_exact(2))
            {
                *sample = ((i32::from(src[0]) + i32::from(src[1])) >> 1) as i16;
            }
        } else {
            sample_data[..samples * 2].copy_from_slice(&self.sample_buffer[..samples * 2]);
        }

        let remaining = available - samples;
        self.sample_buffer
            .copy_within(samples * 2..available * 2, 0);
        self.sample_buffer[remaining * 2..available * 2].fill(0);
        self.sample_offset = remaining as u16;
        Ok(())
    }
}

