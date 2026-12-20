//! Small pixel-art icons for the category tabs. They are drawn here, one per *kind* of system (a
//! disc console, a cartridge console, a handheld ...), in the colour of the tab: generic shapes of this
//! app's own, not the look of any particular machine and without any logo. A picture of your own can
//! be used instead (see `Pixmap`-based icons in the interface).

use crate::fx::{Pixmap, Rgb};
use crate::thumbs::{cache_name, decode_image_max, shrink_to};

/// A picture of the user's for a tab is read up to this size and kept at most `FILE_ICON_SIDE` pixels.
pub const MAX_ICON_SOURCE_BYTES: usize = 2 * 1024 * 1024;
pub const FILE_ICON_SIDE: usize = 64;

/// The file of the picture chosen for a category, inside the `icons` folder.
pub fn icon_file_name(category: &str) -> String {
    cache_name(&format!("icon:{}", category.to_lowercase())).replace(".kzt", ".png")
}

/// A picture the user chose, made ready to keep: read, shrunk to `FILE_ICON_SIDE` (transparency kept)
/// and written as a PNG.
pub fn prepare_icon(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let src = decode_image_max(bytes, MAX_ICON_SOURCE_BYTES)?;
    let small = shrink_to(&src, FILE_ICON_SIDE);
    let mut rgba = Vec::with_capacity(small.w * small.h * 4);
    for v in &small.px {
        let (a, r, g, b) = ((v >> 24) & 0xFF, (v >> 16) & 0xFF, (v >> 8) & 0xFF, v & 0xFF);
        let un = |c: u32| if a == 0 { 0 } else { ((c * 255 + a / 2) / a).min(255) as u8 };
        rgba.extend_from_slice(&[un(r), un(g), un(b), a as u8]);
    }
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, small.w as u32, small.h as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut w = enc.write_header().map_err(|e| e.to_string())?;
        w.write_image_data(&rgba).map_err(|e| e.to_string())?;
    }
    Ok(out)
}

/// `#` = the main colour, `o` = a softer tone of it, `.` = nothing.
const SIDE: usize = 14;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconKind {
    Pad,
    Disc,
    Cartridge,
    Handheld,
    Arcade,
    Computer,
    Phone,
    Star,
    Bin,
}

pub const ALL_ICONS: [IconKind; 9] = [
    IconKind::Pad,
    IconKind::Disc,
    IconKind::Cartridge,
    IconKind::Handheld,
    IconKind::Arcade,
    IconKind::Computer,
    IconKind::Phone,
    IconKind::Star,
    IconKind::Bin,
];

impl IconKind {
    /// The name stored in projects.json.
    pub fn key(self) -> &'static str {
        match self {
            IconKind::Pad => "pad",
            IconKind::Disc => "disc",
            IconKind::Cartridge => "cartridge",
            IconKind::Handheld => "handheld",
            IconKind::Arcade => "arcade",
            IconKind::Computer => "computer",
            IconKind::Phone => "phone",
            IconKind::Star => "star",
            IconKind::Bin => "bin",
        }
    }

    pub fn from_key(k: &str) -> Option<IconKind> {
        ALL_ICONS.iter().copied().find(|i| i.key() == k)
    }

    fn rows(self) -> [&'static str; SIDE] {
        match self {
            IconKind::Pad => [
                "..............",
                "..............",
                "..############",
                ".#############",
                "##o###oo#####.",
                "#ooo##oo##o##.",
                "##o##########.",
                "#############.",
                "#####..######.",
                "####....####..",
                "###......###..",
                "..............",
                "..............",
                "..............",
            ],
            IconKind::Disc => [
                "..............",
                "....######....",
                "...#oooooo#...",
                "..#oo####oo#..",
                "..#o#....#o#..",
                "..#o#....#o#..",
                "..#oo####oo#..",
                "...#oooooo#...",
                "....######....",
                "..############",
                ".#oooooooooo#.",
                ".############.",
                "..............",
                "..............",
            ],
            IconKind::Cartridge => [
                "..............",
                "...########...",
                "...#oooooo#...",
                "...#o####o#...",
                "...#oooooo#...",
                "...########...",
                "..############",
                ".#oooooooooo#.",
                ".#o########o#.",
                ".#oooooooooo#.",
                ".############.",
                "..............",
                "..............",
                "..............",
            ],
            IconKind::Handheld => [
                "..............",
                "....######....",
                "...########...",
                "...#oooooo#...",
                "...#o####o#...",
                "...#o####o#...",
                "...#oooooo#...",
                "...########...",
                "...##o###o#...",
                "...#ooo#.##...",
                "...##o###o#...",
                "....######....",
                "..............",
                "..............",
            ],
            IconKind::Arcade => [
                "..............",
                "....######....",
                "...########...",
                "...#oooooo#...",
                "...#o####o#...",
                "...#o####o#...",
                "...#oooooo#...",
                "..############",
                "..#o##o#o#o###",
                "..############",
                "...#......#...",
                "...#......#...",
                "..############",
                "..............",
            ],
            IconKind::Computer => [
                "..............",
                "..############",
                "..#oooooooooo#",
                "..#o########o#",
                "..#o########o#",
                "..#o########o#",
                "..#oooooooooo#",
                "..############",
                ".....####.....",
                "....######....",
                "...########...",
                "..............",
                "..............",
                "..............",
            ],
            IconKind::Phone => [
                "..............",
                "....######....",
                "...########...",
                "...#oooooo#...",
                "...#o####o#...",
                "...#o####o#...",
                "...#o####o#...",
                "...#o####o#...",
                "...#o####o#...",
                "...#oooooo#...",
                "...####o###...",
                "....######....",
                "..............",
                "..............",
            ],
            IconKind::Star => [
                "..............",
                ".......##.....",
                ".......##.....",
                "......####....",
                "..##########..",
                "...########...",
                "....######....",
                "....######....",
                "...###..###...",
                "...##....##...",
                "..............",
                "..............",
                "..............",
                "..............",
            ],
            IconKind::Bin => [
                "..............",
                ".....####.....",
                "..############",
                "..############",
                "...##########.",
                "...#o#o#o#o##.",
                "...#o#o#o#o##.",
                "...#o#o#o#o##.",
                "...#o#o#o#o##.",
                "...#o#o#o#o##.",
                "...##########.",
                "....########..",
                "..............",
                "..............",
            ],
        }
    }
}

/// The icon a category named after a system gets unless the user chose another one: a generic shape
/// for the kind of machine. `None` for any other name.
pub fn auto_icon(name: &str) -> Option<IconKind> {
    let n: String = name.chars().filter(|c| !c.is_whitespace() && *c != '-').collect::<String>().to_uppercase();
    let numbered = |prefix: &str| n.strip_prefix(prefix).is_some_and(|r| !r.is_empty() && r.chars().all(|c| c.is_ascii_digit()));
    let one_of = |list: &[&str]| list.contains(&n.as_str());
    let kind = if one_of(&["PSP", "VITA", "PSVITA", "DS", "NDS", "3DS", "GB", "GBC", "GBA", "GG", "GAMEGEAR"]) {
        IconKind::Handheld
    } else if numbered("PS")
        || n.starts_with("PLAYSTATION")
        || one_of(&["PSX", "X360", "XB360", "XONE", "XSX", "SATURN", "DREAMCAST", "DC", "GC", "GCN", "GAMECUBE", "WII", "WIIU", "SEGACD"])
        || n.starts_with("XBOX")
    {
        IconKind::Disc
    } else if numbered("NS")
        || n == "NS"
        || n.starts_with("SWITCH")
        || one_of(&["N64", "SNES", "NES", "GENESIS", "MEGADRIVE", "MD", "MASTERSYSTEM", "SMS", "SEGA"])
    {
        IconKind::Cartridge
    } else if numbered("MODEL") || one_of(&["ARCADE", "MAME", "NEOGEO", "CPS1", "CPS2", "CPS3", "ATOMISWAVE", "NAOMI"]) {
        IconKind::Arcade
    } else if one_of(&["IOS", "IPADOS", "TVOS", "ANDROID"]) {
        IconKind::Phone
    } else if one_of(&["DOS", "MSDOS", "WINDOWS", "WIN", "WIN32", "PC", "STEAM", "LINUX", "MACOS", "MAC", "APPLE"]) {
        IconKind::Computer
    } else {
        return None;
    };
    Some(kind)
}

/// The icon as pixels (premultiplied, top-down), each art pixel `px` x `px` device pixels, in `color`.
pub fn icon_pixmap(kind: IconKind, color: Rgb, px: usize) -> Pixmap {
    let px = px.max(1);
    let side = SIDE * px;
    let mut out = Pixmap { w: side, h: side, px: vec![0; side * side] };
    let soft = |c: u8| ((c as u32 * 60 + 255 * 0) / 100) as u8; // the soft tone: a dimmer shade of the colour
    let main = (0xFFu32 << 24) | ((color.0 as u32) << 16) | ((color.1 as u32) << 8) | color.2 as u32;
    let dim = (0xFFu32 << 24) | ((soft(color.0) as u32) << 16) | ((soft(color.1) as u32) << 8) | soft(color.2) as u32;
    for (y, row) in kind.rows().iter().enumerate() {
        for (x, ch) in row.bytes().enumerate() {
            let v = match ch {
                b'#' => main,
                b'o' => dim,
                _ => continue,
            };
            for dy in 0..px {
                for dx in 0..px {
                    out.px[(y * px + dy) * side + x * px + dx] = v;
                }
            }
        }
    }
    out
}

pub fn icon_side(px: usize) -> usize {
    SIDE * px.max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_is_a_clean_square_with_something_drawn() {
        for k in ALL_ICONS {
            let rows = k.rows();
            assert_eq!(rows.len(), SIDE, "{:?}", k);
            for r in rows {
                assert_eq!(r.len(), SIDE, "{:?}: {}", k, r);
                assert!(r.bytes().all(|c| matches!(c, b'#' | b'o' | b'.')), "{:?}", k);
            }
            assert!(rows.iter().any(|r| r.contains('#')), "{:?}", k);
            let pm = icon_pixmap(k, Rgb(10, 200, 100), 2);
            assert_eq!((pm.w, pm.h), (28, 28));
            assert!(pm.px.iter().any(|&v| v >> 24 == 0xFF));
            assert_eq!(IconKind::from_key(k.key()), Some(k));
        }
    }

    #[test]
    fn a_picture_is_kept_small_with_its_transparency() {
        // a 2x2 PNG: one opaque red pixel, the others clear
        let mut raw = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut raw, 2, 2);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            let mut w = enc.write_header().unwrap();
            w.write_image_data(&[255, 0, 0, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).unwrap();
        }
        let kept = prepare_icon(&raw).unwrap();
        let back = decode_image_max(&kept, 1 << 20).unwrap();
        assert_eq!((back.w, back.h), (2, 2));
        assert_eq!(back.px[0] >> 24, 255);
        assert_eq!(back.px[1] >> 24, 0);
        assert!(prepare_icon(b"not a picture").is_err());
        assert!(icon_file_name("PS1").ends_with(".png") && icon_file_name("PS1") == icon_file_name("ps1"));
    }

    #[test]
    fn systems_get_a_generic_kind() {
        assert_eq!(auto_icon("PS2"), Some(IconKind::Disc));
        assert_eq!(auto_icon("Xbox"), Some(IconKind::Disc));
        assert_eq!(auto_icon("N64"), Some(IconKind::Cartridge));
        assert_eq!(auto_icon("NS2"), Some(IconKind::Cartridge));
        assert_eq!(auto_icon("3DS"), Some(IconKind::Handheld));
        assert_eq!(auto_icon("PSP"), Some(IconKind::Handheld));
        assert_eq!(auto_icon("MODEL3"), Some(IconKind::Arcade));
        assert_eq!(auto_icon("iOS"), Some(IconKind::Phone));
        assert_eq!(auto_icon("DOS"), Some(IconKind::Computer));
        assert_eq!(auto_icon("Tools"), None);
    }
}
