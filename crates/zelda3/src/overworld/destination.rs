use super::*;

pub(super) struct Destination {
    pub screen: u16,
    pub scroll: Point16U,
    pub player: Point16U,
    camera: Point16U,
    map16_src: u16,
    up: i8,
    left: i8,
}

pub(super) struct DungeonExit {
    pub destination: Destination,
    pub normal_door: u16,
    pub fancy_door: u16,
}

struct Row<'a> {
    state: &'a ZeldaState,
    index: usize,
}

impl Row<'_> {
    fn byte(&self, table: usize) -> u8 {
        self.state.destination_table(table)[self.index]
    }

    fn word(&self, table: usize) -> u16 {
        read_word_from_slice(self.state.destination_table(table), self.index * 2)
    }

    fn point(&self, x: usize, y: usize) -> Point16U {
        Point16U {
            x: self.word(x),
            y: self.word(y),
        }
    }
}

fn exit_index(rooms: &[u8], room: u16) -> usize {
    // Multiple exits can share a room. The last matching entry wins.
    (0..79)
        .rev()
        .find(|&i| read_word_from_slice(rooms, i * 2) == room)
        .unwrap_or_else(|| panic!("missing exit data for room {room:#06x}"))
}

impl ZeldaState {
    fn destination_table(&self, id: usize) -> &[u8] {
        self.asset_raw(id)
            .unwrap_or_else(|| panic!("missing overworld destination table {id}"))
    }

    pub(super) fn dungeon_exit(&self, room: u16) -> DungeonExit {
        let row = Row {
            state: self,
            index: exit_index(self.destination_table(131), room),
        };
        DungeonExit {
            destination: Destination {
                screen: u16::from(row.byte(130)),
                map16_src: row.word(132),
                scroll: row.point(133, 134),
                player: row.point(135, 136),
                camera: row.point(137, 138),
                up: row.byte(141) as i8,
                left: row.byte(142) as i8,
            },
            normal_door: row.word(139),
            fancy_door: row.word(140),
        }
    }

    pub(super) fn bird_destination(&self, index: usize) -> Destination {
        let row = Row { state: self, index };
        Destination {
            screen: row.word(113),
            map16_src: row.word(114),
            scroll: row.point(115, 116),
            player: row.point(117, 118),
            camera: row.point(119, 120),
            up: row.byte(121) as i8,
            left: row.byte(122) as i8,
        }
    }

    pub(super) fn apply_destination_map_and_camera(&mut self, dest: &Destination) {
        let src = dest.map16_src;
        self.set_overworld_map16_src_off(src);
        self.set_overworld_map16_y_unit((src.wrapping_sub(0x400) & 0x0f80) >> 7);
        self.set_overworld_map16_dst_off((src.wrapping_sub(0x10) & 0x003e) >> 1);
        self.camera_mut().set_camera_y_coord_scroll_low(dest.camera.y);
        self.camera_mut().set_camera_y_coord_scroll_hi(dest.camera.y.wrapping_sub(2));
        self.camera_mut().set_camera_x_coord_scroll_low(dest.camera.x);
        self.camera_mut().set_camera_x_coord_scroll_hi(dest.camera.x.wrapping_sub(2));
    }

    pub(super) fn apply_destination_counters(&mut self, dest: &Destination) {
        let up = dest.up as u16;
        let left = dest.left as u16;
        self.camera_mut().set_overworld_scroll_up_counter(up);
        self.camera_mut().set_overworld_scroll_left_counter(left);
        self.camera_mut().set_overworld_scroll_down_counter(up.wrapping_neg());
        self.camera_mut().set_overworld_scroll_right_counter(left.wrapping_neg());
    }
}

#[test]
fn duplicate_exits_prefer_last_little_endian_room() {
    let mut rooms = [0; 158];
    rooms[2..4].copy_from_slice(&[0x34, 0x12]);
    rooms[156..].copy_from_slice(&[0x34, 0x12]);
    assert_eq!(exit_index(&rooms, 0x1234), 78);
}
