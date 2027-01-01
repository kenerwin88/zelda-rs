//! Reversible translation between the project vocabulary and the typed v1 model.
//! Unknown bytes stay numeric. Never guess how an unrecognized size is encoded.
use super::{names::*, *};
use crate::{integer, keys};

type Table = &'static [(u8, &'static str)];
#[derive(Clone, Copy)]
enum Size {
    None,
    Bits,
    Run,
    Full(u8),
}

struct Object {
    family: &'static str,
    id: u8,
    size: Size,
}

fn objects() -> BTreeMap<String, Object> {
    let mut out = BTreeMap::new();
    for (family, groups, limit) in [
        ("type1", SIZED, 248),
        ("type2", FIXED, 64),
        ("type3", EXTENDED, 128),
    ] {
        for id in 0..limit {
            let group = groups.iter().find(|(_, ids)| ids.contains(&id));
            let (name, kind) = match group {
                Some((name, ids)) => {
                    let key = if ids.len() == 1 {
                        name.to_string()
                    } else {
                        format!("{name}_{id:02x}")
                    };
                    (key, *name)
                }
                None => (format!("unknown_{family}_{id:02x}"), "unknown"),
            };
            let size = match kind {
                _ if family != "type1" => Size::None,
                "full_row2x2" | "full_column2x2" => Size::Full(32),
                "full_row2x4" | "full_column4x2" => Size::Full(26),
                "row2x4_both" | "spaced_row2x4" | "row2x2" | "row4x4" | "spaced_row4x4"
                | "statue_row" | "wide_row4x3" | "distant_row2x2" | "spaced_row2x2"
                | "column4x2_both" | "spaced_column4x2" | "column2x2" => Size::Run,
                _ => Size::Bits,
            };
            assert!(
                out.insert(name, Object { family, id, size }).is_none(),
                "ambiguous object name"
            );
        }
    }
    out
}

fn byte(v: &Value) -> Result<u8> {
    Ok(integer(v, 0, 255, "byte")? as u8)
}
fn take(v: &mut Value, key: &str) -> Result<Value> {
    v.as_object_mut()
        .and_then(|m| m.remove(key))
        .ok_or_else(|| format!("missing {key}").into())
}
fn list(v: &mut Value) -> Result<&mut Vec<Value>> {
    v.as_array_mut().ok_or_else(|| "expected list".into())
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Mode {
    Export,
    Import,
}
use Mode::*;

impl Mode {
    fn label(self, v: &mut Value, table: Table) -> Result<()> {
        match self {
            Export => {
                let id = byte(v)?;
                if let Some((_, name)) = table.iter().find(|(k, _)| *k == id) {
                    *v = json!(name);
                }
            }
            Import => {
                if let Some(name) = v.as_str() {
                    let (id, _) = table
                        .iter()
                        .find(|(_, s)| *s == name)
                        .ok_or_else(|| format!("unknown name '{name}'"))?;
                    *v = json!(id);
                } else {
                    byte(v)?;
                }
            }
        }
        Ok(())
    }

    fn link(self, v: &mut Value, paths: &[String]) -> Result<()> {
        *v = match self {
            Export => json!(paths
                .get(integer(v, 0, 319, "room reference")? as usize)
                .ok_or("missing room")?),
            Import => json!(paths
                .iter()
                .position(|p| Some(p.as_str()) == v.as_str())
                .ok_or_else(|| format!("unknown room destination {v}"))?),
        };
        Ok(())
    }

    fn object(self, v: &mut Value, registry: &BTreeMap<String, Object>) -> Result<()> {
        match self {
            Export => {
                let family = take(v, "kind")?;
                let id = byte(&take(v, "id")?)?;
                let (name, obj) = registry
                    .iter()
                    .find(|(_, o)| o.family == family && o.id == id)
                    .ok_or("unknown object family or id")?;
                v["object"] = json!(name);
                if matches!(obj.size, Size::Full(_) | Size::Run) {
                    let bits = byte(&take(v, "width_bits")?)? * 4 + byte(&take(v, "height_bits")?)?;
                    v["repeat"] = json!(match obj.size {
                        Size::Full(n) if bits == 0 => n,
                        Size::Run => bits + 1,
                        _ => bits,
                    });
                }
            }
            Import => {
                let name = take(v, "object")?;
                let obj = registry
                    .get(name.as_str().ok_or("expected object name")?)
                    .ok_or_else(|| format!("unknown object {name}"))?;
                if matches!(obj.size, Size::Full(_) | Size::Run) {
                    keys(v, &["repeat", "x", "y"], "repeated object")?;
                    let count = byte(&take(v, "repeat")?)?;
                    let bits = match obj.size {
                        Size::Full(n) if count == n => 0,
                        Size::Full(_) if (1..=15).contains(&count) => count,
                        Size::Run if (1..=16).contains(&count) => count - 1,
                        _ => return Err(format!("invalid repeat {count} for {name}").into()),
                    };
                    v["width_bits"] = json!(bits >> 2);
                    v["height_bits"] = json!(bits & 3);
                } else if v.get("kind").is_some() || v.get("id").is_some() {
                    return Err("unexpected legacy object fields".into());
                }
                v["kind"] = json!(obj.family);
                v["id"] = json!(obj.id);
            }
        }
        Ok(())
    }

    fn doors(self, v: &mut Value) -> Result<()> {
        for d in list(v)? {
            self.label(d.get_mut("door_type").ok_or("missing door type")?, DOORS)?;
        }
        Ok(())
    }
    fn pass(self, p: &mut Value, registry: &BTreeMap<String, Object>) -> Result<()> {
        for o in list(p.get_mut("objects").ok_or("missing objects")?)? {
            self.object(o, registry)?;
        }
        if let Some(doors) = p.get_mut("doors").filter(|d| !d.is_null()) {
            self.doors(doors)?;
        }
        Ok(())
    }

    pub(super) fn translate(self, w: &mut Value, paths: &[String]) -> Result<()> {
        let registry = objects();
        let map = |key: &str| format!("expected a resource map for {key}");
        for category in [
            "programs",
            "object_lists",
            "door_references",
            "headers",
            "actors",
        ] {
            for (id, value) in w
                .get_mut(category)
                .and_then(Value::as_object_mut)
                .ok_or_else(|| map(category))?
            {
                let mut apply = || -> Result<()> {
                    match category {
                        "programs" => {
                            for p in list(value.get_mut("passes").ok_or("missing passes")?)? {
                                self.pass(p, &registry)?;
                            }
                        }
                        "object_lists" => self.pass(value, &registry)?,
                        "door_references" => self.doors(value)?,
                        "headers" => {
                            for tag in list(value.get_mut("tags").ok_or("missing tags")?)? {
                                self.label(tag, TRIGGERS)?;
                            }
                            for slot in list(
                                value
                                    .get_mut("travel_destinations")
                                    .ok_or("missing destinations")?,
                            )? {
                                self.link(slot, paths)?;
                            }
                        }
                        "actors" => {
                            for a in list(value.get_mut("records").ok_or("missing records")?)? {
                                if a["kind"] == "actor" {
                                    let table = if a["x_flags"] == 224 {
                                        CONTROLLERS
                                    } else {
                                        SPRITES
                                    };
                                    self.label(a.get_mut("id").ok_or("missing actor id")?, table)?;
                                }
                            }
                        }
                        _ => unreachable!(),
                    }
                    Ok(())
                };
                apply().map_err(|e| format!("{category}/{id}: {e}"))?;
            }
        }
        for key in [
            "entrances",
            "starting_points",
            "movable_blocks",
            "chests",
            "damaging_pit_rooms",
        ] {
            for row in list(w.get_mut(key).ok_or_else(|| format!("missing {key}"))?)? {
                let target = match key {
                    "starting_points" => row.pointer_mut("/spawn/room"),
                    "damaging_pit_rooms" => Some(row),
                    _ => row.get_mut("room"),
                };
                self.link(target.ok_or("missing room reference")?, paths)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_object_variants_and_sizes_are_reversible() {
        let registry = objects();
        assert_eq!(registry.len(), 248 + 64 + 128);
        for (name, obj) in &registry {
            let sizes = if obj.family == "type1" { 16 } else { 1 };
            for bits in 0..sizes {
                let mut original = json!({"kind":obj.family,"id":obj.id,"x":2,"y":3});
                if sizes > 1 {
                    original["width_bits"] = json!(bits >> 2);
                    original["height_bits"] = json!(bits & 3);
                }
                let mut v = original.clone();
                Export.object(&mut v, &registry).unwrap();
                assert_eq!(v["object"], name.as_str());
                Import.object(&mut v, &registry).unwrap();
                assert_eq!(v, original);
            }
        }
    }

    #[test]
    fn named_and_unknown_bytes_are_reversible() {
        for table in [SPRITES, CONTROLLERS, DOORS, TRIGGERS] {
            for byte in 0..=255 {
                let mut v = json!(byte);
                Export.label(&mut v, table).unwrap();
                Import.label(&mut v, table).unwrap();
                assert_eq!(v, byte);
            }
        }
    }
}
