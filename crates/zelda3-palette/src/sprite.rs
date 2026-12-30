//! Sprite palette source rows. Names describe the unmodified asset colors.
//! A scene loads rows into slots. Sprite draw flags XOR the inherited slot
//! number, so the same flags can select different colors in different scenes.

/// Zero-based rows of 7 colors in palette_sprite_aux1.json.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum AreaPalette {
    VioletAndAmber = 0,
    RustAndSteel = 1,
    PeriwinkleAndOchre = 2,
    GreenAndGold = 3,
    LimeAndCrimson = 4,
    BerryAndOrange = 5,
    SandAndVermilion = 6,
    JadeAndAmber = 7,
    OliveAndGold = 8,
    IceBlueAndPink = 9,
    OchreAndPeach = 10,
    MintAndOrange = 11,
    LavenderAndTangerine = 12,
    SeafoamAndBrass = 13,
    MossAndRose = 14,
    LeafAndCoral = 15,
    ScarletAndLime = 16,
    LilacAndTan = 17,
    WhiteAndLilac = 18,
    BrickAndBrass = 19,
    ApricotAndCoral = 20,
    NavyAndCopper = 21,
    SageAndHoney = 22,
    Silver = 23,
}

/// Zero-based rows of 15 colors in palette_main_spr.json.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MainPalette {
    LightJadeAndRed = 0,
    LightBlueAndPeach = 1,
    LightRoseAndTan = 2,
    LightVioletAndLeaf = 3,
    DarkOliveAndRed = 4,
    DarkTealAndPeach = 5,
    DarkRoseAndGold = 6,
    DarkVioletAndLeaf = 7,
}

/// Zero-based rows of 7 colors in palette_sprite_aux3.json.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum AccentPalette {
    RoseAndSage = 0,
    SalmonAndMoss = 1,
    IndigoAndOlive = 2,
    EmeraldAndBark = 3,
    OrangeAndMint = 4,
    LeafAndLemon = 5,
    SlateAndMint = 6,
    LimeAndOrange = 7,
    DuskAndBronze = 8,
    SalmonAndPine = 9,
    IndigoAndAmber = 10,
    CrimsonAndSilver = 11,
}

/// Zero-based rows of 7 colors in palette_misc_sprite_indoors.json.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum EnvironmentPalette {
    VioletAndSilver = 0,
    BlueAndSilver = 1,
    FireAndSilver = 2,
    ElectricViolet = 3,
    MidnightBlue = 4,
    PeachAndLilac = 5,
    ForestAndSand = 6,
    OliveAndSeafoam = 7,
    LilacAndSage = 8,
    BrownAndMint = 9,
    AmberAndClay = 10,
}
