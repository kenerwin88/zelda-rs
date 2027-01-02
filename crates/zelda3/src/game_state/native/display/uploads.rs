//! Each slot holds the last request made before the display update.
//! Save states and WRAM store one byte per slot. Preserve unrecognized bytes
//! from foreign snapshots until the request is replaced or executed.
macro_rules! upload_slot {
    ($name:ident { $($code:literal => $variant:ident),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
        #[serde(from = "u8", into = "u8")]
        pub(crate) enum $name {
            #[default]
            Idle,
            $($variant,)+
            Unknown(u8),
        }

        impl From<u8> for $name {
            fn from(byte: u8) -> Self {
                match byte {
                    0 => Self::Idle,
                    $($code => Self::$variant,)+
                    other => Self::Unknown(other),
                }
            }
        }

        impl From<$name> for u8 {
            fn from(request: $name) -> Self {
                match request {
                    $name::Idle => 0,
                    $($name::$variant => $code,)+
                    $name::Unknown(byte) => byte,
                }
            }
        }
    };
}

upload_slot! { GraphicsUpload {
    1 => Tilemap,
    2 => DialogueText,
    3 => OverworldScroll,
    4 => Overlay,
    5 => Wall,
    6 => Reserved,
    7 => LightWorldMap,
    8 => Bg2Left,
    9 => BackgroundSheets3And4,
    10 => BackgroundSheets5And6,
    11 => HalfSheet,
    12 => OverlaySecondHalf,
    13 => OverlayFirstHalf,
    14 => BackgroundPage0,
    15 => BackgroundPage1,
    16 => BackgroundPage2,
    17 => BackgroundPage3,
    18 => SpriteHalfPage,
    19 => SpritePage2,
    20 => SpritePage3,
    21 => DarkWorldMap,
    22 => GameOverText,
    23 => PegTiles,
    24 => StarTiles,
}}

upload_slot! { BackgroundStripes {
    1 => UploadBuffer,
    2 => TilemapBuffer,
    3 => Intro,
    4 => SecondaryBuffer,
    5 => NameEntry,
    6 => FileSelect,
    7 => CopyFile,
    8 => EraseFile,
    9 => DungeonMap,
}}

#[test]
fn upload_slots_preserve_every_save_byte() {
    for byte in 0..=u8::MAX {
        let graphics: GraphicsUpload = bincode::deserialize(&[byte]).unwrap();
        let stripes: BackgroundStripes = bincode::deserialize(&[byte]).unwrap();
        assert_eq!(bincode::serialize(&graphics).unwrap(), [byte]);
        assert_eq!(bincode::serialize(&stripes).unwrap(), [byte]);
    }
}
