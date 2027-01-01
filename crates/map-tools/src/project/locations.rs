//! Paths are authoring identities. Generate them once from the pack, then keep
//! the project's chosen spellings even after editing actors or entrances.
use super::*;
use std::collections::BTreeSet;

// In kDungMap_FloorLayout order, paired with the compass boss markers.
const DUNGEONS: [(&str, Option<u8>); 14] = [
    ("sewers", None),
    ("hyrule_castle", None),
    ("eastern_palace", Some(0xc8)),
    ("desert_palace", Some(0x33)),
    ("agahnims_tower", Some(0x20)),
    ("swamp_palace", Some(0x06)),
    ("palace_of_darkness", Some(0x5a)),
    ("misery_mire", Some(0x90)),
    ("skull_woods", Some(0x29)),
    ("ice_palace", Some(0xde)),
    ("tower_of_hera", Some(0x07)),
    ("thieves_town", Some(0xac)),
    ("turtle_rock", Some(0xa4)),
    ("ganons_tower", Some(0x0d)),
];

fn floor_membership(pack: &Pack) -> Result<BTreeMap<u16, usize>> {
    let mut groups = BTreeMap::new();
    if pack
        .names()
        .get(97)
        .is_none_or(|name| name != "kDungMap_FloorLayout")
    {
        return Ok(groups);
    }
    let bytes = pack.asset(97)?;
    // Indexed asset: thirteen relative ends, fourteen lists of 5x5 floors.
    let mut start = 26;
    ensure(
        bytes.len() >= 28 && bytes.ends_with(&[13, 0]),
        "invalid dungeon map index",
    )?;
    for index in 0..14 {
        let end = if index == 13 {
            bytes.len() - 2
        } else {
            26 + usize::from(room::word(bytes, index * 2)?)
        };
        ensure(
            start <= end && end <= bytes.len() - 2 && (end - start) % 25 == 0,
            "invalid dungeon map floor span",
        )?;
        for &id in &bytes[start..end] {
            if id != 0x0f {
                groups.entry(u16::from(id)).or_insert(index);
            }
        }
        start = end;
    }
    // The map display substitutes a neighboring marker for these rooms.
    for (room, marker) in [(0x89, 0xa9), (0xa7, 0x77), (0x4f, 0xbe)] {
        if let Some(&group) = groups.get(&marker) {
            groups.entry(room).or_insert(group);
        }
    }
    Ok(groups)
}

pub(super) fn paths(pack: &Pack, world: &DungeonWorld) -> Result<Vec<String>> {
    let groups = floor_membership(pack)?;
    let mut paths = vec![String::new(); ROOM_COUNT];
    for r in &world.rooms {
        let id = r.id;
        let entrance = world.entrances.iter().any(|e| e.room == id);
        let cave = world.door_references[&r.door_reference]
            .iter()
            .any(|d| matches!(d.door_type, 14 | 16));
        let group = groups.get(&id).map(|&i| DUNGEONS[i]);
        let folder = match group {
            Some((name, _)) => format!("dungeons/{name}"),
            None if cave => "caves".into(),
            None if entrance || id >= 0x100 => "interiors".into(),
            None => "unclassified".into(),
        };
        let role = if group.is_some_and(|(_, boss)| boss.map(u16::from) == Some(id)) {
            "boss"
        } else if entrance {
            "entrance"
        } else if world.chests.iter().any(|c| c.room == id && c.big) {
            "big_chest"
        } else if world.chests.iter().any(|c| c.room == id) {
            "chest"
        } else {
            "room"
        };
        paths[usize::from(id)] = match id {
            0x104 if entrance => "interiors/links_house".into(),
            0x12 if entrance => "interiors/sanctuary".into(),
            _ => format!("{folder}/{role}_{id:03x}"),
        };
    }
    Ok(paths)
}

pub(super) fn validate(paths: &[String]) -> Result<()> {
    ensure(paths.len() == ROOM_COUNT, "expected 320 room paths")?;
    let mut seen = BTreeSet::new();
    for path in paths {
        ensure(
            path.split('/').all(|part| {
                !part.is_empty()
                    && part.bytes().all(|b| {
                        b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-'
                    })
            }) && seen.insert(path),
            format!("invalid or duplicate room path: {path}"),
        )?;
    }
    Ok(())
}

// Same six opposite slot pairs as dungeon_check_adjacent_rooms_for_open_doors.
// These are structural matches, not a promise that a door opens in gameplay.
fn opposite(id: u16, door: &Door) -> Option<(u16, Direction, u8)> {
    use Direction::*;
    if door.reserved_bits != 0 {
        return None;
    }
    let s = door.slot;
    match door.direction {
        North if s < 6 && id >= 16 => Some((id - 16, South, s + 6)),
        South if (6..12).contains(&s) && id + 16 < ROOM_COUNT as u16 => {
            Some((id + 16, North, s - 6))
        }
        West if s < 6 && !id.is_multiple_of(16) => Some((id - 1, East, s + 6)),
        East if (6..12).contains(&s) && id % 16 != 15 => Some((id + 1, West, s - 6)),
        _ => None,
    }
}

pub(super) fn paired_doors(
    world: &DungeonWorld,
    paths: &[String],
) -> Vec<BTreeMap<String, String>> {
    let mut pairs = vec![BTreeMap::new(); ROOM_COUNT];
    let rooms: BTreeMap<_, _> = world.rooms.iter().map(|r| (r.id, r)).collect();
    for r in &world.rooms {
        for d in world.door_references[&r.door_reference].iter().take(8) {
            let Some((other, dir, slot)) = opposite(r.id, d) else {
                continue;
            };
            let back = &world.door_references[&rooms[&other].door_reference];
            if back
                .iter()
                .take(8)
                .any(|b| b.direction == dir && b.slot == slot && b.reserved_bits == 0)
            {
                let key = format!("{:?}_{}", d.direction, d.slot).to_ascii_lowercase();
                pairs[usize::from(r.id)].insert(key, paths[usize::from(other)].clone());
            }
        }
    }
    pairs
}

pub(super) fn connections(world: &DungeonWorld, paths: &[String]) -> String {
    use std::fmt::Write;
    let mut out = String::from("source\tkind\tslot\ttarget\n");
    let pairs = paired_doors(world, paths);
    for r in &world.rooms {
        let name = &paths[usize::from(r.id)];
        for (slot, target) in &pairs[usize::from(r.id)] {
            writeln!(out, "{name}\tpaired_door\t{slot}\t{target}").unwrap();
        }
        for (slot, &target) in world.headers[&r.header]
            .travel_destinations
            .iter()
            .enumerate()
        {
            writeln!(
                out,
                "{name}\theader_slot\t{slot}\t{}",
                paths[usize::from(target)]
            )
            .unwrap();
        }
    }
    for (i, e) in world.entrances.iter().enumerate() {
        writeln!(
            out,
            "outside\tentrance\t{i}\t{}",
            paths[usize::from(e.room)]
        )
        .unwrap();
    }
    out
}
