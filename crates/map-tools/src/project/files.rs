//! Split the named world at ownership boundaries. A resource used in exactly
//! one room lives there. All other resources have one authoritative shared file.
use super::*;
use vocabulary::Mode;
const VERSION: &str = "zelda3_room_project_v2";
const RESOURCES: [(&str, &str); 5] = [
    ("header", "headers"),
    ("program", "programs"),
    ("actors", "actors"),
    ("door_reference", "door_references"),
    ("secrets", "secrets"),
];

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Index {
    format: String,
    rooms: Vec<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum Resource {
    Shared { shared: String },
    Local { key: String, content: Value },
}

fn read(root: &Path, path: &str) -> Result<Value> {
    read_json(&root.join(path)).map_err(|e| format!("{path}: {e}").into())
}
fn write(root: &Path, path: &str, v: &Value) -> Result<()> {
    write_new(&root.join(path), &json_bytes(v)?)
}
fn resources<'a>(
    world: &'a mut Value,
    category: &str,
) -> Result<&'a mut serde_json::Map<String, Value>> {
    world
        .get_mut(category)
        .and_then(Value::as_object_mut)
        .ok_or_else(|| format!("missing resource map {category}").into())
}

// A separate pointer frequently addresses the doors at the end of a program.
// Only fold aliases when placement proves these really are the same bytes.
fn alias(room: &Value, layout: &Compatibility) -> bool {
    let placement = |category: &str, field: &str| {
        let key = room[field]["key"].as_str()?;
        layout.placements.get(&format!("{category}/{key}"))
    };
    let Some(program) = placement("programs", "program") else {
        return false;
    };
    let Some(doors) = placement("doors", "door_reference") else {
        return false;
    };
    program.asset == doors.asset
        && doors.offset >= program.offset
        && program.offset + program.length == doors.offset + doors.length
        && room.pointer("/program/content/passes/2/doors")
            == room.pointer("/door_reference/content")
}

pub(super) fn save(root: &Path, project: &Project) -> Result<()> {
    let world = &project.world;
    let paths = &project.paths;
    let pairs = locations::paired_doors(world, paths);
    locations::validate(paths)?;
    let mut doc = serde_json::to_value(world)?;
    Mode::Export.translate(&mut doc, paths)?;
    let mut rooms = doc.as_object_mut().unwrap().remove("rooms").unwrap();
    let rooms = rooms.as_array_mut().unwrap();
    for (field, category) in RESOURCES {
        let mut uses = BTreeMap::new();
        for room in rooms.iter() {
            *uses
                .entry(room[field].as_str().ok_or("missing binding")?.to_owned())
                .or_insert(0) += 1;
        }
        let pool = resources(&mut doc, category)?;
        for room in rooms.iter_mut() {
            let key = room[field].as_str().ok_or("missing binding")?.to_owned();
            let binding = if uses[&key] == 1 {
                let content = pool.remove(&key).ok_or("missing local content")?;
                Resource::Local { key, content }
            } else {
                Resource::Shared { shared: key }
            };
            room[field] = serde_json::to_value(binding)?;
        }
    }
    for room in rooms {
        let id = room["id"].as_u64().unwrap() as usize;
        let path = &paths[id];
        room["paired_doors"] = json!(pairs[id]);
        if alias(room, &project.compatibility) {
            room["door_reference"]["content"] = json!("last_pass");
        }
        write(root, &format!("rooms/{path}.json"), room)?;
    }
    for (key, value) in doc.as_object().unwrap() {
        if key != "format" {
            write(root, &format!("shared/{key}.json"), value)?;
        }
    }
    write(
        root,
        "world.json",
        &serde_json::to_value(Index {
            format: VERSION.into(),
            rooms: paths.to_vec(),
        })?,
    )
}

pub(super) fn load(root: &Path) -> Result<(DungeonWorld, Option<Vec<String>>)> {
    let source = read(root, "world.json")?;
    if source["format"] == FORMAT {
        return Ok((serde_json::from_value(source)?, None));
    }
    let index: Index = serde_json::from_value(source)?;
    ensure(index.format == VERSION, "unsupported project format")?;
    locations::validate(&index.rooms)?;
    let mut world = serde_json::to_value(DungeonWorld::default())?;
    for (key, value) in world.as_object_mut().unwrap() {
        match key.as_str() {
            "format" => *value = json!(FORMAT),
            "rooms" => {}
            _ => *value = read(root, &format!("shared/{key}.json"))?,
        }
    }
    let mut rooms = Vec::new();
    let mut locals = std::collections::BTreeSet::new();
    let mut declared = Vec::new();
    for (id, path) in index.rooms.iter().enumerate() {
        let mut room = read(root, &format!("rooms/{path}.json"))?;
        ensure(room["id"] == id, format!("{path}: expected room ID {id}"))?;
        declared.push(
            room.as_object_mut()
                .and_then(|m| m.remove("paired_doors"))
                .ok_or_else(|| format!("{path}: missing paired_doors"))?,
        );
        if room["door_reference"]["content"] == "last_pass" {
            room["door_reference"]["content"] = room
                .pointer("/program/content/passes/2/doors")
                .filter(|d| d.is_array())
                .ok_or_else(|| format!("{path}: missing last pass doors"))?
                .clone();
        }
        for (field, category) in RESOURCES {
            let binding: Resource = serde_json::from_value(room[field].take())
                .map_err(|e| format!("{path}/{field}: {e}"))?;
            let pool = resources(&mut world, category)?;
            let key = match binding {
                Resource::Shared { shared: key } => {
                    ensure(
                        pool.contains_key(&key) && !locals.contains(&(category, key.clone())),
                        format!("{path}: missing shared {category}/{key}"),
                    )?;
                    key
                }
                Resource::Local { key, content } => {
                    ensure(
                        pool.insert(key.clone(), content).is_none(),
                        format!("{path}: duplicate {category}/{key}"),
                    )?;
                    locals.insert((category, key.clone()));
                    key
                }
            };
            room[field] = json!(key);
        }
        rooms.push(room);
    }
    world["rooms"] = Value::Array(rooms);
    Mode::Import.translate(&mut world, &index.rooms)?;
    let world: DungeonWorld = serde_json::from_value(world)?;
    world.validate()?;
    for ((path, given), actual) in index
        .rooms
        .iter()
        .zip(declared)
        .zip(locations::paired_doors(&world, &index.rooms))
    {
        ensure(
            given == json!(actual),
            format!("{path}: paired_doors must match {}", json!(actual)),
        )?;
    }
    Ok((world, Some(index.rooms)))
}
