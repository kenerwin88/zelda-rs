//! ZeldaState runtime tests — audio.
//! Split mechanically from the hub file; bodies unchanged.

use super::*;

#[test]
fn asset_pack_resolves_spc_driver_timing_program_by_name() {
    let pack = AssetPack::parse(&test_asset_pack_bytes(&[
        ("kUnused", vec![0]),
        ("kSpcDriverTimingProgram", vec![0x20, 0xcd, 0xcf, 0xbd]),
    ]))
    .unwrap();

    assert_eq!(
        pack.asset_by_name("kSpcDriverTimingProgram"),
        Some(&[0x20, 0xcd, 0xcf, 0xbd][..])
    );
    assert_eq!(pack.asset_by_name("missing"), None);
}




