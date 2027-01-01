use super::*;

fn description(subtype: u8, id: u8) -> Option<(String, usize)> {
    match subtype {
        1 => SizedObject::decode(id).map(|(kind, src)| (format!("{kind:?}"), src)),
        2 => FixedObject::decode(id).map(|(kind, src)| (format!("{kind:?}"), src)),
        3 => ExtendedObject::decode(id).map(|(kind, src)| (format!("{kind:?}"), src)),
        _ => None,
    }
}

#[test]
fn room_object_tables_cover_original_ids() {
    for (subtype, limit, expected) in [(1, 248, 225), (2, 64, 62), (3, 128, 121)] {
        let ids: Vec<_> = (0..=255u8)
            .filter(|&id| description(subtype, id).is_some())
            .collect();
        assert_eq!(ids.len(), expected);
        assert!(ids.iter().all(|&id| id < limit));
    }
    assert_eq!(
        FixedObject::decode(0x1f),
        Some((FixedObject::StarSwitch, 0x0e9a))
    );
    assert_eq!(
        FixedObject::decode(0x20),
        Some((FixedObject::LitTorch, 0x0eca))
    );
}

#[test]
#[ignore = "requires local asset pack, run scripts/room_object_review.py"]
fn export_room_object_previews() {
    use std::io::Write;
    let pack = std::fs::read(std::env::var_os("ROOM_OBJECT_PACK").unwrap()).unwrap();
    let assets = AssetPack::parse(&pack).unwrap();
    let path = std::path::PathBuf::from(std::env::var_os("ROOM_OBJECT_OUTPUT").unwrap());
    let mut out = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
    let mut labels = std::fs::File::create(path.with_extension("tsv")).unwrap();
    for subtype in 1..=3 {
        for id in 0..=255u8 {
            let Some((name, src)) = description(subtype, id) else {
                continue;
            };
            writeln!(labels, "{subtype}\t{id:02x}\t{name}\t{src:04x}").unwrap();
            let mut game = ZeldaState::new();
            game.assets = Some(assets.clone());
            game.dungeon_room_tilemaps_mut()
                .copy_bg2_draw_line_offsets();
            // This decoration is invisible until the room event has happened.
            if subtype == 3
                && matches!(
                    ExtendedObject::decode(id),
                    Some((ExtendedObject::ConditionalBlock8x8, _))
                )
            {
                game.set_saved_room_flags(101, 0x0100);
            }
            let dst = 16 * 64 + 16;
            game.game_state
                .dungeon
                .room_load
                .set_draw_dimensions_words(0, 1);
            match subtype {
                1 => game.draw_sized_object(id, 0, 1, dst),
                2 => game.draw_fixed_object(id, dst),
                _ => game.draw_extended_object(id, dst),
            }
            write_layers(&mut out, &game, subtype, id);
        }
    }

    use super::super::doors::{Direction, DoorKind};
    for id in (0..=0x4au8).step_by(2) {
        let kind = DoorKind::decode(id);
        for bits in 0..4u8 {
            let side = Direction::decode(bits);
            for (state, flags) in [("closed", 0), ("open", u16::MAX)] {
                let mut game = ZeldaState::new();
                game.assets = Some(assets.clone());
                game.dungeon_room_tilemaps_mut()
                    .copy_bg2_draw_line_offsets();
                game.game_state
                    .dungeon
                    .doors
                    .set_opened_doors_including_adjacent(flags);
                let raw = (u16::from(id) << 8) | 0x10 | u16::from(bits);
                // The loader explicitly rejects the legacy entrance helper.
                if kind != DoorKind::Entrance {
                    game.room_data_draw_object_door(raw);
                }
                writeln!(
                    labels,
                    "4\t{id:02x}\t{kind:?} · {side:?} · {state} flag\t{raw:04x}"
                )
                .unwrap();
                write_layers(&mut out, &game, 4, id);
            }
        }
    }
    out.flush().unwrap();
}

fn write_layers(out: &mut impl std::io::Write, game: &ZeldaState, subtype: u8, id: u8) {
    out.write_all(&[subtype, id]).unwrap();
    use crate::game_state::constants::{DUNG_BG1, DUNG_BG2};
    for base in [DUNG_BG2, DUNG_BG1] {
        out.write_all(&game.ram[base..base + 0x2000]).unwrap();
    }
}
