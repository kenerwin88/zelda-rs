//! Room data keeps a byte per kind. Preserve unrecognized codes on writeback.
use super::*;

macro_rules! door_kinds {
    ($($name:ident = $code:tt),+ $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub(in crate::zelda_rtl::dungeon) enum DoorKind { $($name,)+ Unknown(u8) }
        impl DoorKind {
            pub(in crate::zelda_rtl::dungeon) fn decode(code: u8) -> Self {
                match code { $($code => Self::$name,)+ other => Self::Unknown(other) }
            }
            pub(super) fn code(self) -> u8 {
                match self { $(Self::$name => $code,)+ Self::Unknown(code)=>code }
            }
        }
    }
}
door_kinds! {
    Regular = DOOR_TYPE_REGULAR,
    PriorityPassage = DOOR_TYPE_REGULAR2,
    LayeredCave = DOOR_TYPE_4,
    Entrance = DOOR_TYPE_ENTRANCE_DOOR,
    Waterfall = DOOR_TYPE_WATERFALL_TUNNEL,
    LargeEntrance = DOOR_TYPE_ENTRANCE_LARGE,
    LayeredLargeEntrance = DOOR_TYPE_ENTRANCE_LARGE2,
    Cave = DOOR_TYPE_ENTRANCE_CAVE,
    PriorityCave = DOOR_TYPE_ENTRANCE_CAVE2,
    OverworldExit = DOOR_TYPE_EXIT_TO_OW,
    ThroneRoom = DOOR_TYPE_THRONE_ROOM,
    LayerSwitch = DOOR_TYPE_PLAYER_BG_CHANGE,
    TwoWayShutter = DOOR_TYPE_SHUTTERS_TWO_WAY,
    Invisible = DOOR_TYPE_INVISIBLE_DOOR,
    SmallKey = DOOR_TYPE_SMALL_KEY_DOOR,
    BigKey = DOOR_TYPE_1E,
    StairMask0 = DOOR_TYPE_STAIR_MASK_LOCKED0,
    StairMask1 = 0x22,
    StairMask2 = DOOR_TYPE_STAIR_MASK_LOCKED2,
    StairMask3 = DOOR_TYPE_STAIR_MASK_LOCKED3,
    BreakableWall = DOOR_TYPE_BREAKABLE_WALL,
    ExplodingWall = DOOR_TYPE_LG_EXPLOSION,
    Slashable = DOOR_TYPE_SLASHABLE,
    NorthWestShutter = DOOR_TYPE_36,
    SouthEastShutter = DOOR_TYPE_38,
    LowerPassage = DOOR_TYPE_REGULAR_DOOR33,
    LowerShutter = DOOR_TYPE_SHUTTER,
    Warp = DOOR_TYPE_WARP_ROOM_DOOR,
    SouthWestTrap = DOOR_TYPE_SHUTTER_TRAP_UR,
    NorthEastTrap = DOOR_TYPE_SHUTTER_TRAP_DL,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(in crate::zelda_rtl::dungeon) enum Direction {
    North,
    South,
    West,
    East,
}
use Direction::*;

impl Direction {
    pub(in crate::zelda_rtl::dungeon) fn decode(bits: u8) -> Self {
        [North, South, West, East][usize::from(bits & 3)]
    }

    pub(super) fn opposite(self) -> Self {
        match self {
            North => South,
            South => North,
            West => East,
            East => West,
        }
    }

    pub(super) fn destination(self, position: usize) -> u16 {
        let positions: &[u16] = match self {
            North => &DOOR_POSITION_UP,
            South => &DOOR_POSITION_DOWN,
            West => &DOOR_POSITION_LEFT,
            East => &DOOR_POSITION_RIGHT,
        };
        positions[position] / 2
    }

    pub(super) fn sources(self) -> &'static [u16] {
        match self {
            North => &DOOR_TYPE_SRC_UP,
            South => &DOOR_TYPE_SRC_DOWN,
            West => &DOOR_TYPE_SRC_LEFT,
            East => &DOOR_TYPE_SRC_RIGHT,
        }
    }

    pub(super) fn animation(self) -> &'static [u16] {
        match self {
            North => &DOOR_ANIMATION_UP_SOURCES,
            South => &DOOR_ANIMATION_DOWN_SOURCES,
            West => &DOOR_ANIMATION_LEFT_SOURCES,
            East => &DOOR_ANIMATION_RIGHT_SOURCES,
        }
    }
}

impl DoorKind {
    pub(in crate::zelda_rtl::dungeon) fn is_shutter(self) -> bool {
        matches!(self, Self::TwoWayShutter | Self::LowerShutter)
    }

    pub(in crate::zelda_rtl::dungeon) fn is_lower(self) -> bool {
        self.code() >= DOOR_TYPE_REGULAR_DOOR33
    }

    pub(in crate::zelda_rtl::dungeon) fn is_stair_mask(self) -> bool {
        (DOOR_TYPE_STAIR_MASK_LOCKED0..=DOOR_TYPE_STAIR_MASK_LOCKED3).contains(&self.code())
    }

    pub(super) fn opened(self) -> Self {
        DOOR_TYPE_REMAP
            .get(usize::from(self.code() / 2))
            .copied()
            .map(Self::decode)
            .unwrap_or(self)
    }

    pub(in crate::zelda_rtl::dungeon) fn closed_bit(self, slot: usize) -> Option<usize> {
        use DoorKind::*;
        match self {
            Regular | Entrance | OverworldExit | LargeEntrance | Cave | LayeredLargeEntrance
            | PriorityCave | LayeredCave | PriorityPassage | Waterfall | LowerPassage | Warp
            | ExplodingWall => None,
            _ if self.is_lower() || self.is_shutter() => Some(slot),
            _ => Some(slot & 7),
        }
    }

    pub(in crate::zelda_rtl::dungeon) fn extended_collision(self, opened: bool) -> bool {
        use DoorKind::*;
        matches!(
            self,
            LayeredLargeEntrance
                | PriorityCave
                | LayeredCave
                | PriorityPassage
                | Waterfall
                | LowerPassage
                | Warp
        ) || self.is_lower() && opened
    }

    // The side facing the player determines what gets stored in the door slot.
    pub(super) fn facing(self, side: Direction, lower: bool) -> Self {
        use DoorKind::*;
        match (lower, self, side) {
            (false, BigKey, South) => Regular,
            (false, NorthWestShutter, North | West) | (false, SouthEastShutter, South | East) => {
                TwoWayShutter
            }
            (false, NorthWestShutter | SouthEastShutter, _) => Regular,
            (true, SouthWestTrap, South | West) | (true, NorthEastTrap, North | East) => {
                LowerShutter
            }
            (true, SouthWestTrap | NorthEastTrap, _) => LowerPassage,
            _ => self,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use DoorKind::*;

    #[test]
    fn door_codes_round_trip_including_unknowns() {
        for code in 0..=255 {
            assert_eq!(DoorKind::decode(code).code(), code);
        }
    }

    #[test]
    fn door_faces_keep_asymmetric_shutters_and_big_key() {
        let faces = |kind: DoorKind| {
            [North, South, West, East].map(|side| kind.facing(side, kind.is_lower()))
        };
        assert_eq!(faces(BigKey), [BigKey, Regular, BigKey, BigKey]);
        assert_eq!(
            faces(NorthWestShutter),
            [TwoWayShutter, Regular, TwoWayShutter, Regular]
        );
        assert_eq!(
            faces(SouthEastShutter),
            [Regular, TwoWayShutter, Regular, TwoWayShutter]
        );
        assert_eq!(
            faces(SouthWestTrap),
            [LowerPassage, LowerShutter, LowerShutter, LowerPassage]
        );
        assert_eq!(
            faces(NorthEastTrap),
            [LowerShutter, LowerPassage, LowerPassage, LowerShutter]
        );
    }

    #[test]
    fn paired_door_collision_shares_keys_but_tracks_shutters_separately() {
        assert_eq!(SmallKey.closed_bit(9), Some(1));
        assert_eq!(TwoWayShutter.closed_bit(9), Some(9));
        assert_eq!(LowerShutter.closed_bit(9), Some(9));
        assert_eq!(Warp.closed_bit(9), None);
        assert!(!LowerShutter.extended_collision(false));
        assert!(LowerShutter.extended_collision(true));
    }
}
