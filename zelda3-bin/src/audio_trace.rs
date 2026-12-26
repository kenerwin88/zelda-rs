use zelda3::game_output::checksum_samples;

pub(crate) fn replay_checksum_samples(samples: &[i16]) -> u32 {
    checksum_samples(samples)
}
