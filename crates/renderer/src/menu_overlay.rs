//! Software-rasterized host pause/developer menu overlay pixels.

use super::*;

pub(crate) const MENU_COLOR_BACKDROP: u32 = 0xff050713;
pub(crate) const MENU_COLOR_PANEL: u32 = 0xff101629;
pub(crate) const MENU_COLOR_PANEL_DARK: u32 = 0xff080b18;
pub(crate) const MENU_COLOR_BORDER: u32 = 0xffd6b45a;
pub(crate) const MENU_COLOR_BORDER_SHADOW: u32 = 0xff5a3d1a;
pub(crate) const MENU_COLOR_TEXT: u32 = 0xfffff0b8;
pub(crate) const MENU_COLOR_TEXT_DIM: u32 = 0xffb9a56c;
pub(crate) const MENU_COLOR_THUMB_STONE: u32 = 0xff81746a;
pub(crate) const MENU_COLOR_THUMB_LIGHT: u32 = 0xffffd66d;
pub(crate) const MENU_COLOR_THUMB_GRASS: u32 = 0xff2f7d3b;
pub(crate) const MENU_COLOR_THUMB_LOCKED: u32 = 0xff383f4f;

pub(crate) fn build_menu_overlay_pixels(menu: &MenuOverlayModel, width: u32, height: u32) -> Vec<u32> {
    let mut pixels = vec![MENU_COLOR_BACKDROP; width.saturating_mul(height) as usize];
    if width == 0 || height == 0 {
        return pixels;
    }

    draw_rect(
        &mut pixels,
        width,
        height,
        18,
        22,
        220,
        178,
        MENU_COLOR_PANEL,
    );
    draw_rect(
        &mut pixels,
        width,
        height,
        22,
        26,
        212,
        170,
        MENU_COLOR_PANEL_DARK,
    );
    draw_border(&mut pixels, width, height, 18, 22, 220, 178);
    draw_border(&mut pixels, width, height, 22, 26, 212, 170);
    draw_rect(&mut pixels, width, height, 30, 38, 196, 18, 0xff1b2338);

    let lines = menu_overlay_lines(menu);
    if let Some(header) = lines.first() {
        draw_text(
            &mut pixels,
            width,
            height,
            38,
            44,
            header,
            1,
            MENU_COLOR_TEXT_DIM,
        );
    }
    for (line_index, line) in lines.iter().skip(1).enumerate() {
        let y = 74 + line_index as i32 * 22;
        let color = if line.starts_with('>') {
            let highlight_width = if menu.thumbnail.is_some() || !menu.detail_lines.is_empty() {
                90
            } else {
                188
            };
            draw_rect(
                &mut pixels,
                width,
                height,
                34,
                y - 4,
                highlight_width,
                17,
                0xff202a43,
            );
            MENU_COLOR_TEXT
        } else {
            MENU_COLOR_TEXT_DIM
        };
        draw_text(&mut pixels, width, height, 42, y, line, 1, color);
    }

    if menu.thumbnail.is_some() || !menu.detail_lines.is_empty() {
        draw_developer_detail_panel(&mut pixels, width, height, menu);
    }

    pixels
}

pub(crate) fn draw_developer_detail_panel(
    pixels: &mut [u32],
    width: u32,
    height: u32,
    menu: &MenuOverlayModel,
) {
    draw_rect(pixels, width, height, 136, 68, 86, 106, 0xff141c31);
    draw_border(pixels, width, height, 136, 68, 86, 106);
    if let Some(thumbnail) = menu.thumbnail {
        draw_thumbnail(pixels, width, height, 144, 78, thumbnail);
    }
    for (index, line) in menu.detail_lines.iter().take(5).enumerate() {
        let y = 120 + index as i32 * 10;
        let color = if index == 0 {
            MENU_COLOR_TEXT
        } else {
            MENU_COLOR_TEXT_DIM
        };
        draw_text(pixels, width, height, 144, y, line, 1, color);
    }
}

pub(crate) fn draw_thumbnail(
    pixels: &mut [u32],
    width: u32,
    height: u32,
    x: i32,
    y: i32,
    thumbnail: MenuOverlayThumbnail,
) {
    draw_rect(pixels, width, height, x, y, 56, 34, 0xff03050b);
    draw_border(pixels, width, height, x, y, 56, 34);
    match thumbnail {
        MenuOverlayThumbnail::RouteStart => {
            draw_rect(pixels, width, height, x + 3, y + 3, 50, 28, 0xff191f3a);
            draw_rect(
                pixels,
                width,
                height,
                x + 10,
                y + 18,
                36,
                6,
                MENU_COLOR_THUMB_GRASS,
            );
            draw_rect(
                pixels,
                width,
                height,
                x + 24,
                y + 8,
                8,
                18,
                MENU_COLOR_THUMB_LIGHT,
            );
        }
        MenuOverlayThumbnail::FileSelect => {
            draw_rect(pixels, width, height, x + 3, y + 3, 50, 28, 0xff10172a);
            draw_rect(
                pixels,
                width,
                height,
                x + 12,
                y + 8,
                32,
                4,
                MENU_COLOR_THUMB_LIGHT,
            );
            draw_rect(
                pixels,
                width,
                height,
                x + 12,
                y + 16,
                32,
                4,
                MENU_COLOR_THUMB_STONE,
            );
            draw_rect(
                pixels,
                width,
                height,
                x + 12,
                y + 24,
                32,
                4,
                MENU_COLOR_THUMB_STONE,
            );
        }
        MenuOverlayThumbnail::Sanctuary => {
            draw_rect(pixels, width, height, x + 3, y + 3, 50, 28, 0xff202437);
            draw_rect(
                pixels,
                width,
                height,
                x + 8,
                y + 18,
                40,
                10,
                MENU_COLOR_THUMB_STONE,
            );
            draw_rect(pixels, width, height, x + 16, y + 10, 24, 10, 0xff6a5a4c);
            draw_rect(
                pixels,
                width,
                height,
                x + 25,
                y + 7,
                6,
                21,
                MENU_COLOR_THUMB_LIGHT,
            );
        }
        MenuOverlayThumbnail::LateDungeon => {
            draw_rect(pixels, width, height, x + 3, y + 3, 50, 28, 0xff16101f);
            draw_rect(
                pixels,
                width,
                height,
                x + 8,
                y + 9,
                40,
                18,
                MENU_COLOR_THUMB_STONE,
            );
            draw_rect(pixels, width, height, x + 12, y + 13, 12, 10, 0xff5b2231);
            draw_rect(
                pixels,
                width,
                height,
                x + 32,
                y + 13,
                12,
                10,
                MENU_COLOR_THUMB_LIGHT,
            );
        }
        MenuOverlayThumbnail::DevRoom => {
            draw_rect(pixels, width, height, x + 3, y + 3, 50, 28, 0xff17232f);
            draw_rect(pixels, width, height, x + 6, y + 6, 44, 22, 0xff243240);
            draw_rect(pixels, width, height, x + 10, y + 10, 12, 8, 0xff4b8f68);
            draw_rect(pixels, width, height, x + 28, y + 10, 12, 8, 0xff9b4d5b);
            draw_rect(
                pixels,
                width,
                height,
                x + 18,
                y + 21,
                16,
                5,
                MENU_COLOR_THUMB_LIGHT,
            );
            draw_rect(pixels, width, height, x + 25, y + 8, 4, 20, 0xffd6b45a);
        }
        MenuOverlayThumbnail::LockedOverworld => {
            draw_rect(
                pixels,
                width,
                height,
                x + 3,
                y + 3,
                50,
                28,
                MENU_COLOR_THUMB_LOCKED,
            );
            draw_rect(
                pixels,
                width,
                height,
                x + 8,
                y + 19,
                40,
                7,
                MENU_COLOR_THUMB_GRASS,
            );
            draw_rect(pixels, width, height, x + 18, y + 8, 20, 16, 0xff222831);
        }
        MenuOverlayThumbnail::LockedDungeon => {
            draw_rect(
                pixels,
                width,
                height,
                x + 3,
                y + 3,
                50,
                28,
                MENU_COLOR_THUMB_LOCKED,
            );
            draw_rect(pixels, width, height, x + 9, y + 9, 38, 18, 0xff202737);
            draw_rect(
                pixels,
                width,
                height,
                x + 22,
                y + 12,
                12,
                12,
                MENU_COLOR_THUMB_STONE,
            );
        }
    }
}

pub(crate) fn draw_border(pixels: &mut [u32], width: u32, height: u32, x: i32, y: i32, w: i32, h: i32) {
    draw_rect(pixels, width, height, x, y, w, 1, MENU_COLOR_BORDER);
    draw_rect(pixels, width, height, x, y, 1, h, MENU_COLOR_BORDER);
    draw_rect(
        pixels,
        width,
        height,
        x,
        y + h - 1,
        w,
        1,
        MENU_COLOR_BORDER_SHADOW,
    );
    draw_rect(
        pixels,
        width,
        height,
        x + w - 1,
        y,
        1,
        h,
        MENU_COLOR_BORDER_SHADOW,
    );
}

pub(crate) fn draw_rect(
    pixels: &mut [u32],
    width: u32,
    height: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    color: u32,
) {
    for py in y.max(0)..(y + h).min(height as i32) {
        for px in x.max(0)..(x + w).min(width as i32) {
            pixels[(py as u32 * width + px as u32) as usize] = color;
        }
    }
}

pub(crate) fn draw_text(
    pixels: &mut [u32],
    width: u32,
    height: u32,
    x: i32,
    y: i32,
    text: &str,
    scale: i32,
    color: u32,
) {
    let mut cursor_x = x;
    for ch in text.chars() {
        if ch == ' ' {
            cursor_x += 4 * scale;
            continue;
        }
        draw_glyph(pixels, width, height, cursor_x, y, ch, scale, color);
        cursor_x += 6 * scale;
    }
}

pub(crate) fn draw_glyph(
    pixels: &mut [u32],
    width: u32,
    height: u32,
    x: i32,
    y: i32,
    ch: char,
    scale: i32,
    color: u32,
) {
    let rows = glyph_rows(ch);
    for (row, bits) in rows.iter().enumerate() {
        for col in 0..5 {
            if bits & (1 << (4 - col)) == 0 {
                continue;
            }
            draw_rect(
                pixels,
                width,
                height,
                x + col * scale,
                y + row as i32 * scale,
                scale,
                scale,
                color,
            );
        }
    }
}

pub(crate) fn glyph_rows(ch: char) -> [i32; 7] {
    match ch {
        'A' => [
            0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'B' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110,
        ],
        'C' => [
            0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110,
        ],
        'D' => [
            0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110,
        ],
        'E' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111,
        ],
        'F' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'G' => [
            0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110,
        ],
        'H' => [
            0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'I' => [
            0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b11111,
        ],
        'J' => [
            0b00111, 0b00010, 0b00010, 0b00010, 0b10010, 0b10010, 0b01100,
        ],
        'K' => [
            0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001,
        ],
        'L' => [
            0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111,
        ],
        'M' => [
            0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001,
        ],
        'N' => [
            0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001,
        ],
        'O' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'P' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'Q' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101,
        ],
        'R' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001,
        ],
        'S' => [
            0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        'T' => [
            0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'U' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'V' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100,
        ],
        'W' => [
            0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b10101, 0b01010,
        ],
        'X' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001,
        ],
        'Y' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'Z' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111,
        ],
        '0' => [
            0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110,
        ],
        '1' => [
            0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        '2' => [
            0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111,
        ],
        '3' => [
            0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        '4' => [
            0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
        ],
        '5' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b00001, 0b00001, 0b11110,
        ],
        '6' => [
            0b01110, 0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110,
        ],
        '7' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
        ],
        '8' => [
            0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
        ],
        '9' => [
            0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110,
        ],
        '>' => [
            0b10000, 0b01000, 0b00100, 0b00010, 0b00100, 0b01000, 0b10000,
        ],
        '&' => [
            0b01100, 0b10010, 0b10100, 0b01000, 0b10101, 0b10010, 0b01101,
        ],
        '-' => [
            0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000,
        ],
        _ => [
            0b11111, 0b10001, 0b10101, 0b10101, 0b10101, 0b10001, 0b11111,
        ],
    }
}

