//! Categories: a project can be filed under one named category, and the window shows one tab per
//! category. Pure logic, no Windows code, so it is unit-tested like the rest of the library.

use super::*;

pub const MAX_CATEGORY_LEN: usize = 40;
pub const MAX_CATEGORIES: usize = 50;

/// One line, single spaces, at most MAX_CATEGORY_LEN characters. Empty = no category.
pub fn clean_category(s: &str) -> String {
    let s: String = s.chars().filter(|c| !c.is_control()).collect(); // control characters are reserved for the special tabs
    let joined = s.split_whitespace().collect::<Vec<_>>().join(" ");
    joined.chars().take(MAX_CATEGORY_LEN).collect::<String>().trim().to_string()
}

/// Category names are compared without regard to case ("games" and "Games" are the same tab).
pub fn same_category(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// The categories to offer: the saved list first (in the order the user created them), then any that
/// projects use but the list lacks (for example after an import), A-Z. No duplicates, at most
/// MAX_CATEGORIES.
pub fn all_categories(saved: &[String], projects: &[Project]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for c in saved {
        let c = clean_category(c);
        if !c.is_empty() && !out.iter().any(|o| same_category(o, &c)) {
            out.push(c);
        }
    }
    let mut extra: Vec<String> = Vec::new();
    for p in projects {
        if let Some(c) = p.category.as_deref().filter(|c| !c.is_empty()) {
            if !out.iter().chain(extra.iter()).any(|o| same_category(o, c)) {
                extra.push(c.to_string());
            }
        }
    }
    extra.sort_by_key(|c| c.to_lowercase());
    out.extend(extra);
    out.truncate(MAX_CATEGORIES);
    out
}

/// The maker or platform behind a category named after a system; its colour tints the tab.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Brand {
    PlayStation,
    Xbox,
    Nintendo,
    Sega,
    Arcade,
    Apple,
    Android,
    Pc,
}

impl Brand {
    /// Tab colour: close to the brand's own, lightened where needed to read on a dark background.
    pub fn rgb(self) -> Rgb {
        match self {
            Brand::PlayStation => Rgb(0x5A, 0x78, 0xFF), // indigo-blue
            Brand::Sega => Rgb(0x1F, 0xAE, 0xFF),        // azure
            Brand::Xbox => Rgb(0x3D, 0xDC, 0x4A),
            Brand::Nintendo => Rgb(0xFF, 0x3B, 0x4E),
            Brand::Arcade => Rgb(0xFF, 0x9F, 0x1C),
            Brand::Apple => Rgb(0xC5, 0xCA, 0xD6),
            Brand::Android => Rgb(0xA4, 0xD6, 0x5E),
            Brand::Pc => Rgb(0xFF, 0xD2, 0x3F),
        }
    }
}

/// The brand of a category named after a system ("PS4", "X360", "NS2", "MODEL3", "iOS", "DOS" ...);
/// `None` for any other name.
pub fn system_brand(name: &str) -> Option<Brand> {
    let n: String = name.chars().filter(|c| !c.is_whitespace() && *c != '-').collect::<String>().to_uppercase();
    let numbered = |prefix: &str| n.strip_prefix(prefix).is_some_and(|r| !r.is_empty() && r.chars().all(|c| c.is_ascii_digit()));
    let one_of = |list: &[&str]| list.contains(&n.as_str());
    if numbered("PS") || one_of(&["PSP", "PSX", "VITA", "PSVITA", "PLAYSTATION"]) || n.starts_with("PLAYSTATION") {
        Some(Brand::PlayStation)
    } else if n.starts_with("XBOX") || one_of(&["X360", "XB360", "XONE", "XSX"]) {
        Some(Brand::Xbox)
    } else if numbered("NS") || n == "NS" || n.starts_with("SWITCH") || one_of(&["WII", "WIIU", "3DS", "DS", "NDS", "N64", "GC", "GCN", "GAMECUBE", "SNES", "NES", "GBA", "GBC", "GB"]) {
        Some(Brand::Nintendo)
    } else if numbered("MODEL") || one_of(&["SEGA", "NAOMI", "DREAMCAST", "DC", "SATURN", "GENESIS", "MEGADRIVE", "MD", "MASTERSYSTEM", "SMS", "GAMEGEAR", "GG", "SEGACD"]) {
        Some(Brand::Sega)
    } else if one_of(&["ARCADE", "MAME", "NEOGEO", "CPS1", "CPS2", "CPS3", "ATOMISWAVE"]) {
        Some(Brand::Arcade)
    } else if one_of(&["IOS", "IPADOS", "TVOS", "MACOS", "MAC", "APPLE"]) {
        Some(Brand::Apple)
    } else if n == "ANDROID" {
        Some(Brand::Android)
    } else if one_of(&["DOS", "MSDOS", "WINDOWS", "WIN", "WIN32", "PC", "STEAM", "LINUX"]) {
        Some(Brand::Pc)
    } else {
        None
    }
}

/// The special tabs, which are not categories: the starred projects and the Trash. Their names start
/// with a control character, which `clean_category` removes from anything a user types.
pub const FAV_FILTER: &str = "\u{1}favorites";
pub const TRASH_FILTER: &str = "\u{1}trash";

pub fn is_special_filter(f: &str) -> bool {
    f == FAV_FILTER || f == TRASH_FILTER
}

/// Projects in a tab (`None` = all): the number shown in the small square on the tab.
pub fn project_count(projects: &[Project], filter: Option<&str>) -> usize {
    projects.iter().filter(|p| in_category(p, filter)).count()
}

/// Whether a project belongs to a tab. `None` is the "All" tab.
pub fn in_category(p: &Project, filter: Option<&str>) -> bool {
    match filter {
        None => !p.trashed,
        Some(TRASH_FILTER) => p.trashed,
        Some(FAV_FILTER) => p.favorite && !p.trashed,
        Some(f) => !p.trashed && p.category.as_deref().is_some_and(|c| same_category(c, f)),
    }
}

/// Projects of a tab (`None` = all) with a release that has not been marked as seen: the number on
/// the tab's badge.
pub fn update_count(projects: &[Project], filter: Option<&str>) -> usize {
    if filter == Some(TRASH_FILTER) {
        return 0; // what is in the Trash is not checked: no news to announce
    }
    projects.iter().filter(|p| in_category(p, filter) && has_update(p)).count()
}

/// What the badge says: the number, or "99+" beyond that.
pub fn badge_text(n: usize) -> String {
    if n > 99 { "99+".to_string() } else { n.to_string() }
}

/// Keep only the rows (indexes into `projects`) shown in the tab, in the same order.
pub fn filter_order(projects: &[Project], order: Vec<usize>, filter: Option<&str>) -> Vec<usize> {
    order.into_iter().filter(|&i| in_category(&projects[i], filter)).collect()
}

/// Make sure a typed category exists in the saved list and return the spelling to store. The spelling
/// of an existing category wins over the typed one ("games" -> "Games"). `Ok(None)` for blank input
/// (no category); `Err` when the list is full.
pub fn register_category(data: &mut Data, typed: &str) -> Result<Option<String>, String> {
    let text = clean_category(typed);
    if text.is_empty() {
        return Ok(None);
    }
    let known = all_categories(&data.settings.categories, &data.projects);
    if let Some(k) = known.iter().find(|k| same_category(k, &text)) {
        if !data.settings.categories.iter().any(|c| same_category(c, k)) {
            data.settings.categories.push(k.clone()); // used by projects only so far: keep it from now on
        }
        return Ok(Some(k.clone()));
    }
    if known.len() >= MAX_CATEGORIES {
        return Err(tr!("There can be at most {} categories.", MAX_CATEGORIES));
    }
    data.settings.categories.push(text.clone());
    Ok(Some(text))
}

/// File the projects with these keys under `typed` (blank = remove their category). Returns the stored
/// category name, or an error message (nothing is changed then).
pub fn assign_category(data: &mut Data, keys: &[String], typed: &str) -> Result<Option<String>, String> {
    let cat = register_category(data, typed)?;
    for p in data.projects.iter_mut().filter(|p| keys.contains(&project_key(p))) {
        p.category = cat.clone();
    }
    Ok(cat)
}

/// Delete a category. Its projects stay in the list, without a category. Returns how many projects
/// that was.
pub fn remove_category(data: &mut Data, name: &str) -> usize {
    data.settings.categories.retain(|c| !same_category(c, name));
    data.settings.category_styles.retain(|c| !same_category(&c.name, name));
    let mut moved = 0;
    for p in data.projects.iter_mut() {
        if p.category.as_deref().is_some_and(|c| same_category(c, name)) {
            p.category = None;
            moved += 1;
        }
    }
    moved
}

/// Rename a category: its projects, its place in the list and what was chosen for it follow. Only the
/// capitals may change when the new name is the same as the old one. Returns the stored name.
pub fn rename_category(data: &mut Data, old: &str, typed: &str) -> Result<String, String> {
    let new = clean_category(typed);
    if new.is_empty() {
        return Err(t("A category needs a name.").to_string());
    }
    let known = all_categories(&data.settings.categories, &data.projects);
    let Some(current) = known.iter().find(|k| same_category(k, old)).cloned() else {
        return Err(t("That category does not exist any more.").to_string());
    };
    if known.iter().any(|k| same_category(k, &new) && !same_category(k, &current)) {
        return Err(t("A category with that name already exists.").to_string());
    }
    data.settings.categories = known.into_iter().map(|k| if same_category(&k, &current) { new.clone() } else { k }).collect();
    for p in data.projects.iter_mut() {
        if p.category.as_deref().is_some_and(|c| same_category(c, &current)) {
            p.category = Some(new.clone());
        }
    }
    for st in data.settings.category_styles.iter_mut() {
        if same_category(&st.name, &current) {
            st.name = new.clone();
        }
    }
    Ok(new)
}

/// Move a category `delta` places in the tab order (negative = to the left). `false` when it is
/// already at that end or unknown.
pub fn move_category(data: &mut Data, name: &str, delta: i32) -> bool {
    let list = all_categories(&data.settings.categories, &data.projects);
    let Some(at) = list.iter().position(|c| same_category(c, name)) else { return false };
    let to = at as i32 + delta;
    if to < 0 || to >= list.len() as i32 {
        return false;
    }
    move_category_to(data, name, to as usize)
}

/// Put a category at place `to` (0 = the first tab after the special ones). `false` when it is
/// unknown or already there.
pub fn move_category_to(data: &mut Data, name: &str, to: usize) -> bool {
    let mut list = all_categories(&data.settings.categories, &data.projects);
    let Some(at) = list.iter().position(|c| same_category(c, name)) else { return false };
    let to = to.min(list.len() - 1);
    if at == to {
        return false;
    }
    let item = list.remove(at);
    list.insert(to, item);
    data.settings.categories = list;
    true
}

/// Where a dragged tab lands: `over` is the category place under the mouse, `after` whether the mouse
/// is on its right half, `from` the place the tab comes from. `None` when it would stay where it is.
pub fn drop_place(from: usize, over: usize, after: bool, count: usize) -> Option<usize> {
    let gap = (over + after as usize).min(count); // the gap the tab is dropped in, 0..=count
    let to = if from < gap { gap - 1 } else { gap };
    (to != from).then_some(to)
}

/// Compare names the way a person does: case ignored, numbers by value ("PS2" before "PS10").
fn natural_cmp(a: &str, b: &str) -> Ordering {
    fn chunks(s: &str) -> Vec<(bool, String)> {
        let mut out: Vec<(bool, String)> = Vec::new();
        for ch in s.to_lowercase().chars() {
            let digit = ch.is_ascii_digit();
            match out.last_mut() {
                Some((d, run)) if *d == digit => run.push(ch),
                _ => out.push((digit, ch.to_string())),
            }
        }
        out
    }
    let (ca, cb) = (chunks(a), chunks(b));
    for (x, y) in ca.iter().zip(cb.iter()) {
        let o = if x.0 && y.0 {
            let (nx, ny) = (x.1.trim_start_matches('0'), y.1.trim_start_matches('0'));
            nx.len().cmp(&ny.len()).then_with(|| nx.cmp(ny))
        } else {
            x.1.cmp(&y.1)
        };
        if o != Ordering::Equal {
            return o;
        }
    }
    ca.len().cmp(&cb.len())
}

/// Put the categories (tabs) in A-Z order. `false` when they already were.
pub fn sort_categories(data: &mut Data) -> bool {
    let mut list = all_categories(&data.settings.categories, &data.projects);
    let before = list.clone();
    list.sort_by(|a, b| natural_cmp(a, b));
    let changed = list != before;
    data.settings.categories = list;
    changed
}

// ---------------------------------------------------------------------------
// Colour, icon and platform chosen for a category
// ---------------------------------------------------------------------------
pub fn style_of<'a>(s: &'a Settings, name: &str) -> Option<&'a CategoryStyle> {
    s.category_styles.iter().find(|c| same_category(&c.name, name))
}

fn change_style(data: &mut Data, name: &str, apply: impl FnOnce(&mut CategoryStyle)) {
    let known = all_categories(&data.settings.categories, &data.projects);
    let Some(stored) = known.iter().find(|k| same_category(k, name)).cloned() else { return };
    let styles = &mut data.settings.category_styles;
    let at = match styles.iter().position(|c| same_category(&c.name, &stored)) {
        Some(i) => i,
        None => {
            styles.push(CategoryStyle { name: stored, ..Default::default() });
            styles.len() - 1
        }
    };
    apply(&mut styles[at]);
    if styles[at] == (CategoryStyle { name: styles[at].name.clone(), ..Default::default() }) {
        styles.remove(at); // nothing chosen any more: nothing to keep
    }
}

pub fn set_category_color(data: &mut Data, name: &str, color: Option<u32>) {
    change_style(data, name, |s| s.color = color.map(|c| c & 0xFF_FFFF));
}

/// `None` = automatic; otherwise "none", "badge", "file" or the key of a drawn icon.
pub fn set_category_icon(data: &mut Data, name: &str, icon: Option<&str>) {
    change_style(data, name, |s| s.icon = icon.map(String::from));
}

/// The system covers are looked up for; blank = taken from the name as before.
pub fn set_category_system(data: &mut Data, name: &str, system: &str) {
    let sys = clean_category(system);
    change_style(data, name, |s| s.system = if sys.is_empty() { None } else { Some(sys) });
}

/// A rounded square with a short plain-text label: what a tab shows by default for a system.
#[derive(Clone, Debug, PartialEq)]
pub struct Badge {
    pub label: String,
    pub bg: Rgb,
    pub fg: Rgb,
}

fn rgb_hex(v: u32) -> Rgb {
    Rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

/// Black or white, whichever reads better on `bg`.
pub fn contrast_on(bg: Rgb) -> Rgb {
    let lum = 0.299 * bg.0 as f32 + 0.587 * bg.1 as f32 + 0.114 * bg.2 as f32;
    if lum > 150.0 { Rgb(0x14, 0x16, 0x1F) } else { Rgb(0xFF, 0xFF, 0xFF) }
}

/// The badge of a category named after a system: its short name on a colour that recalls the machine
/// (dark for the black ones, white for the white ones, purple for the purple ones ...). Plain text in
/// the app's own font, no logo or emblem. `None` for any other name.
pub fn system_badge(name: &str) -> Option<Badge> {
    let n: String = name.chars().filter(|c| !c.is_whitespace() && *c != '-').collect::<String>().to_uppercase();
    // (names, label, background, text)
    const TABLE: &[(&[&str], &str, u32, u32)] = &[
        (&["PS1", "PSX", "PLAYSTATION"], "PS1", 0xB8BBC4, 0x1B1D24),
        (&["PS2"], "PS2", 0x0B0B10, 0xFFFFFF),
        (&["PS3"], "PS3", 0x15151B, 0xFFFFFF),
        (&["PS4"], "PS4", 0x0E1018, 0xFFFFFF),
        (&["PS5"], "PS5", 0xF2F3F7, 0x14161F),
        (&["PSP"], "PSP", 0x101016, 0xFFFFFF),
        (&["VITA", "PSVITA"], "VITA", 0x101016, 0x7FB2FF),
        (&["XBOX"], "XBOX", 0x0B0B0B, 0x3DDC4A),
        (&["X360", "XB360", "XBOX360"], "X360", 0xE9EBEE, 0x2E9E36),
        (&["XONE", "XBOXONE"], "XONE", 0x0B0B0B, 0x3DDC4A),
        (&["XSX", "XBOXSERIESX"], "XSX", 0x0B0B0B, 0x3DDC4A),
        (&["NES"], "NES", 0xC9C4B8, 0xB3202E),
        (&["SNES"], "SNES", 0xB9BCC4, 0x4C3F8F),
        (&["N64"], "N64", 0x4A4D55, 0xFFFFFF),
        (&["GC", "GCN", "GAMECUBE"], "GC", 0x6A4FC2, 0xFFFFFF),
        (&["WII"], "WII", 0xF2F3F5, 0x1AA6D8),
        (&["WIIU"], "WIIU", 0x12A4E8, 0xFFFFFF),
        (&["NS", "SWITCH"], "NS", 0xE60012, 0xFFFFFF),
        (&["NS2", "SWITCH2"], "NS2", 0x1C1C22, 0xE60012),
        (&["DS", "NDS"], "DS", 0xC0C4CB, 0x22252C),
        (&["3DS"], "3DS", 0xD4202B, 0xFFFFFF),
        (&["GB"], "GB", 0xC5C7A9, 0x39492A),
        (&["GBC"], "GBC", 0x7B4FD0, 0xFFFFFF),
        (&["GBA"], "GBA", 0x5B3FA8, 0xFFFFFF),
        (&["SEGA"], "SEGA", 0x0B4EC2, 0xFFFFFF),
        (&["SATURN"], "SAT", 0x8A8D96, 0xFFFFFF),
        (&["DC", "DREAMCAST"], "DC", 0xF4F4F6, 0xF27A1A),
        (&["GENESIS", "MEGADRIVE", "MD"], "MD", 0x101010, 0xFFFFFF),
        (&["MASTERSYSTEM", "SMS"], "SMS", 0x1A1A1A, 0xE03030),
        (&["GAMEGEAR", "GG"], "GG", 0x1A1A1A, 0x6FD0FF),
        (&["SEGACD"], "SCD", 0x101010, 0xFFFFFF),
        (&["NAOMI"], "NAO", 0x1E1E26, 0x1FAEFF),
        (&["ARCADE", "MAME"], "ARC", 0x20123A, 0xFF9F1C),
        (&["NEOGEO"], "NEO", 0x101010, 0xE8C060),
        (&["CPS1", "CPS2", "CPS3"], "CPS", 0x20123A, 0xFF9F1C),
        (&["ATOMISWAVE"], "ATW", 0x20123A, 0xFF9F1C),
        (&["IOS", "IPADOS", "TVOS"], "iOS", 0xE9EAEE, 0x1A1A1F),
        (&["MACOS", "MAC", "APPLE"], "MAC", 0xCFD2DA, 0x1A1A1F),
        (&["ANDROID"], "AND", 0xA4D65E, 0x10210A),
        // no console of its own: colours invented for this app
        (&["DOS", "MSDOS"], "DOS", 0x050505, 0x4DFF4D),
        (&["WINDOWS", "WIN", "WIN32"], "WIN", 0x0F6CBD, 0xFFFFFF),
        (&["LINUX"], "LNX", 0xF2C811, 0x111111),
        (&["PC", "STEAM"], "PC", 0x1B2838, 0xFFFFFF),
        (&["AMIGA"], "AMI", 0x2B2D6B, 0xFF8A3D),
        (&["COMMODORE", "C64"], "C64", 0xD9C9A3, 0x3D2B1F),
        (&["ATARI"], "ATA", 0x2A2A2A, 0xE65A28),
        (&["ZXSPECTRUM", "SPECTRUM", "ZX"], "ZX", 0x101010, 0xFF5050),
        (&["MULTI", "MULTIPLATFORM", "CROSSPLATFORM", "MIXED"], "MULTI", 0x2A1445, 0x7CF5E0),
    ];
    if let Some(num) = n.strip_prefix("MODEL").filter(|r| !r.is_empty() && r.chars().all(|c| c.is_ascii_digit())) {
        return Some(Badge { label: format!("M{}", num), bg: rgb_hex(0x1E1E26), fg: rgb_hex(0x1FAEFF) });
    }
    let key = if n.starts_with("PLAYSTATION") && n.len() > "PLAYSTATION".len() { n.replace("PLAYSTATION", "PS") } else { n };
    TABLE.iter().find(|(names, ..)| names.contains(&key.as_str())).map(|&(_, label, bg, fg)| Badge { label: label.to_string(), bg: rgb_hex(bg), fg: rgb_hex(fg) })
}

/// The icon a tab shows: what the user chose, else the badge of a system's name.
pub fn tab_icon(settings: &Settings, name: &str) -> TabIcon {
    let style = style_of(settings, name);
    let custom = style.and_then(|s| s.color).map(rgb_hex);
    let badge = |b: Badge| {
        let bg = custom.unwrap_or(b.bg);
        TabIcon::Badge(Badge { fg: if custom.is_some() { contrast_on(bg) } else { b.fg }, bg, label: b.label })
    };
    match style.and_then(|s| s.icon.as_deref()) {
        Some("none") => TabIcon::None,
        Some("file") => TabIcon::File,
        Some("badge") => {
            let base = system_badge(name).map(|b| b.bg).unwrap_or(Rgb(0x2A, 0x2F, 0x45));
            let bg = custom.unwrap_or(base);
            TabIcon::Badge(Badge { label: badge_initials(name), bg, fg: contrast_on(bg) })
        }
        Some(k) => IconKind::from_key(k).map_or(TabIcon::None, TabIcon::Kind),
        None => system_badge(name).map_or(TabIcon::None, badge),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TabIcon {
    None,
    /// One of the drawn pixel-art shapes (in the tab's colour).
    Kind(IconKind),
    /// A rounded square with a short label.
    Badge(Badge),
    /// A picture of the user's, kept in the `icons` folder.
    File,
}

/// The first letters of a name for the badge: "PS2" -> "PS2", "Retro games" -> "RG", at most 3.
pub fn badge_initials(name: &str) -> String {
    let clean = clean_category(name);
    if clean.chars().count() <= 3 && !clean.contains(' ') {
        return clean.to_uppercase();
    }
    let words: Vec<&str> = clean.split(' ').filter(|w| !w.is_empty()).collect();
    let s: String = if words.len() > 1 {
        words.iter().filter_map(|w| w.chars().next()).take(3).collect()
    } else {
        clean.chars().take(3).collect()
    };
    s.to_uppercase()
}

// ---------------------------------------------------------------------------
// Favorites and Trash
// ---------------------------------------------------------------------------
/// Star the projects, or take the star away when all of them have it. Returns the new state.
pub fn toggle_favorite(data: &mut Data, keys: &[String]) -> bool {
    let chosen = |p: &&mut Project| keys.contains(&project_key(p));
    let all_on = data.projects.iter_mut().filter(chosen).all(|p| p.favorite);
    for p in data.projects.iter_mut().filter(|p| keys.contains(&project_key(p))) {
        p.favorite = !all_on;
    }
    !all_on
}

/// Put the projects in the Trash (kept, not checked) or bring them back. Returns how many changed.
pub fn set_trashed(data: &mut Data, keys: &[String], trashed: bool) -> usize {
    let mut n = 0;
    for p in data.projects.iter_mut().filter(|p| keys.contains(&project_key(p))) {
        if p.trashed != trashed {
            p.trashed = trashed;
            p.gone = 0;
            n += 1;
        }
    }
    n
}

/// Remove everything in the Trash for good. Returns how many projects that was.
pub fn empty_trash(data: &mut Data) -> usize {
    let before = data.projects.len();
    data.projects.retain(|p| !p.trashed);
    before - data.projects.len()
}

/// Checks in a row that must say "not found" before a project is offered for the Trash.
pub const GONE_AFTER: u8 = 2;

/// Keys of the projects whose repository looks gone: "not found" in the last checks, one after the other.
pub fn gone_keys(projects: &[Project]) -> Vec<String> {
    projects.iter().filter(|p| !p.trashed && p.gone >= GONE_AFTER).map(project_key).collect()
}

/// Which projects a check looks at and in which order (indexes): never those in the Trash; the
/// starred first; then the ones checked longest ago. `only_favorites` leaves the others out.
pub fn check_order(projects: &[Project], only_favorites: bool) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..projects.len()).filter(|&i| !projects[i].trashed && (!only_favorites || projects[i].favorite)).collect();
    idx.sort_by(|&a, &b| (!projects[a].favorite, &projects[a].last_checked).cmp(&(!projects[b].favorite, &projects[b].last_checked)));
    idx
}

/// The list with the starred projects first, the order inside each group unchanged.
pub fn favorites_first(projects: &[Project], order: Vec<usize>) -> Vec<usize> {
    let (fav, rest): (Vec<usize>, Vec<usize>) = order.into_iter().partition(|&i| projects[i].favorite);
    fav.into_iter().chain(rest).collect()
}

// ---------------------------------------------------------------------------
// Sort by system: "Gran Turismo 7 (PS4)" -> category "PS4"
// ---------------------------------------------------------------------------
/// Parenthesised words that are not a system.
const NOT_A_SYSTEM: [&str; 12] = ["ALT", "DLC", "HD", "VR", "NEW", "OLD", "BETA", "DEMO", "WIP", "TEST", "DEV", "MOD"];
/// Systems that are not written in capitals.
const MIXED_CASE_SYSTEMS: [&str; 17] = [
    "Wii", "WiiU", "iOS", "Android", "Mac", "macOS", "DOS", "Switch", "Linux", "Windows", "Dreamcast", "Saturn", "Genesis", "Amiga", "Vita", "Xbox", "Steam",
];

fn looks_like_system(t: &str) -> bool {
    let n = t.chars().count();
    if !(2..=12).contains(&n) || !t.chars().all(|c| c.is_ascii_alphanumeric() || c == ' ') || !t.chars().any(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    let up = t.to_uppercase();
    if NOT_A_SYSTEM.contains(&up.as_str()) {
        return false;
    }
    MIXED_CASE_SYSTEMS.iter().any(|s| s.eq_ignore_ascii_case(t)) || t == up
}

/// The system written in parentheses in a project's name: the first group that looks like one
/// ("PS4", "X360", "3DS", "XBOX SE X", "WiiU"), as typed. Groups like "(ALT)" or "(ReGPU)" are skipped.
pub fn system_tag(name: &str) -> Option<String> {
    let mut rest = name;
    while let Some(open) = rest.find('(') {
        let after = &rest[open + 1..];
        let close = after.find(')')?;
        let tok = after[..close].split_whitespace().collect::<Vec<_>>().join(" ");
        if looks_like_system(&tok) {
            return Some(tok);
        }
        rest = &after[close + 1..];
    }
    None
}

/// What "Sort by system" would do: the categories to use and the projects (by key) that go into
/// each, biggest group first. Only projects without a category are considered, so nothing the user
/// chose by hand is overwritten.
pub struct SystemPlan {
    pub groups: Vec<(String, Vec<String>)>,
    /// Projects without a category whose name shows no system.
    pub no_system: usize,
    /// Projects that already have a category (left alone).
    pub already_filed: usize,
}

pub fn plan_by_system(data: &Data) -> SystemPlan {
    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
    let (mut no_system, mut already_filed) = (0, 0);
    for p in &data.projects {
        if p.category.is_some() {
            already_filed += 1;
            continue;
        }
        match system_tag(&display_name(p)) {
            Some(tag) => match groups.iter_mut().find(|g| same_category(&g.0, &tag)) {
                Some(g) => g.1.push(project_key(p)),
                None => groups.push((clean_category(&tag), vec![project_key(p)])),
            },
            None => no_system += 1,
        }
    }
    groups.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then_with(|| a.0.to_lowercase().cmp(&b.0.to_lowercase())));
    SystemPlan { groups, no_system, already_filed }
}

/// Carry the plan out. Returns (projects filed, projects left out because the category limit was
/// reached).
pub fn apply_system_plan(data: &mut Data, plan: &SystemPlan) -> (usize, usize) {
    let (mut done, mut left_out) = (0, 0);
    for (cat, keys) in &plan.groups {
        match assign_category(data, keys, cat) {
            Ok(_) => done += keys.len(),
            Err(_) => left_out += keys.len(),
        }
    }
    (done, left_out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn p(owner: &str, repo: &str, cat: Option<&str>) -> Project {
        let mut p = normalize_project(&json!({"owner": owner, "repo": repo})).unwrap();
        p.category = cat.map(String::from);
        p
    }

    fn data(cats: &[&str], projects: Vec<Project>) -> Data {
        let mut d = Data::default();
        d.settings.categories = cats.iter().map(|c| c.to_string()).collect();
        d.projects = projects;
        d
    }

    #[test]
    fn cleaning_and_comparison() {
        assert_eq!(clean_category("  Retro   games \n"), "Retro games");
        assert_eq!(clean_category(""), "");
        assert_eq!(clean_category(&"x".repeat(100)).chars().count(), MAX_CATEGORY_LEN);
        assert!(same_category("Games", "gAMES"));
        assert!(!same_category("Games", "Game"));
    }

    #[test]
    fn category_list_merges_saved_and_used() {
        let projects = vec![p("a", "x", Some("Tools")), p("a", "y", Some("games")), p("a", "z", None)];
        // saved order first (user order, not A-Z), then categories only projects use, A-Z; no duplicates
        let list = all_categories(&["Zeta".to_string(), "Games".to_string(), "zeta".to_string(), "  ".to_string()], &projects);
        assert_eq!(list, ["Zeta", "Games", "Tools"]);
        assert!(all_categories(&[], &[]).is_empty());
    }

    #[test]
    fn filtering_keeps_the_sort_order() {
        let projects = vec![p("a", "one", Some("Games")), p("a", "two", None), p("a", "three", Some("games"))];
        let order = vec![2, 0, 1];
        assert_eq!(filter_order(&projects, order.clone(), None), [2, 0, 1]);
        assert_eq!(filter_order(&projects, order.clone(), Some("GAMES")), [2, 0]);
        assert_eq!(filter_order(&projects, order, Some("Nothing")), Vec::<usize>::new());
    }

    #[test]
    fn registering_reuses_the_existing_spelling() {
        let mut d = data(&["Games"], vec![p("a", "x", Some("Tools"))]);
        assert_eq!(register_category(&mut d, "  games "), Ok(Some("Games".into())));
        assert_eq!(d.settings.categories, ["Games"]);
        assert_eq!(register_category(&mut d, "Music"), Ok(Some("Music".into())));
        assert_eq!(d.settings.categories, ["Games", "Music"]);
        // a category only projects used becomes part of the saved list
        assert_eq!(register_category(&mut d, "tools"), Ok(Some("Tools".into())));
        assert_eq!(d.settings.categories, ["Games", "Music", "Tools"]);
        assert_eq!(register_category(&mut d, "   "), Ok(None));
    }

    #[test]
    fn category_limit() {
        let names: Vec<String> = (0..MAX_CATEGORIES).map(|i| format!("c{}", i)).collect();
        let mut d = Data::default();
        d.settings.categories = names;
        assert!(register_category(&mut d, "one too many").is_err());
        assert_eq!(d.settings.categories.len(), MAX_CATEGORIES);
        assert_eq!(register_category(&mut d, "C3"), Ok(Some("c3".into()))); // known: fine
    }

    #[test]
    fn assigning_and_removing() {
        let mut d = data(&[], vec![p("a", "x", None), p("a", "y", None), p("a", "z", None)]);
        let keys = vec![project_key(&d.projects[0]), project_key(&d.projects[1])];
        assert_eq!(assign_category(&mut d, &keys, "Games"), Ok(Some("Games".into())));
        assert_eq!(d.projects[0].category.as_deref(), Some("Games"));
        assert_eq!(d.projects[2].category, None);
        assert_eq!(d.settings.categories, ["Games"]);
        // blank typed text takes the category away again
        assert_eq!(assign_category(&mut d, &keys[..1], ""), Ok(None));
        assert_eq!(d.projects[0].category, None);
        // deleting the category keeps the projects
        assert_eq!(remove_category(&mut d, "GAMES"), 1);
        assert_eq!(d.projects.len(), 3);
        assert!(d.projects.iter().all(|p| p.category.is_none()));
        assert!(d.settings.categories.is_empty());
    }

    #[test]
    fn storage_roundtrip_and_old_files() {
        let mut d = data(&["Games", "Tools"], vec![p("a", "x", Some("Games")), p("a", "y", None)]);
        d.projects[0].custom_name = Some("Pretty".into());
        let text = data_to_json(&d);
        let back = parse_data(&text).unwrap();
        assert_eq!(back.settings.categories, ["Games", "Tools"]);
        assert_eq!(back.projects[0].category.as_deref(), Some("Games"));
        assert_eq!(back.projects[1].category, None);
        // files without categories are byte-for-byte what the old version wrote: no new keys
        let plain = data_to_json(&data(&[], vec![p("a", "x", None)]));
        assert!(!plain.contains("categor"));
        // junk in the file is cleaned
        let v = parse_data(r#"{"settings": {"categories": ["  A  b ", 5, "a B", ""]}, "projects": [{"owner":"o","repo":"r","category":"  Mixed   Case "}]}"#).unwrap();
        assert_eq!(v.settings.categories, ["A b"]);
        assert_eq!(v.projects[0].category.as_deref(), Some("Mixed Case"));
        // an export carries the category with each project
        let export = build_export(&d.projects, "now");
        assert_eq!(export["projects"][0]["category"], "Games");
    }

    #[test]
    fn system_in_the_name() {
        let t = |n: &str| system_tag(n);
        assert_eq!(t("Gran Turismo 7 (PS4)"), Some("PS4".into()));
        assert_eq!(t("Forza Motorsport 2 (X360) (ReGPU)"), Some("X360".into()));
        assert_eq!(t("Infamous Second Son (PS4) (ALT)"), Some("PS4".into()));
        assert_eq!(t("Mario Kart World (NS2)"), Some("NS2".into()));
        assert_eq!(t("Super Mario 3D Land (3DS)"), Some("3DS".into()));
        assert_eq!(t("GTA VI (XBOX SE X)"), Some("XBOX SE X".into()));
        assert_eq!(t("Wario Land Shake It! (WiiU)"), Some("WiiU".into()));
        assert_eq!(t("Castlevania Grimoire of Souls (iOS)"), Some("iOS".into()));
        assert_eq!(t("Sega Rally 2 (MODEL3)"), Some("MODEL3".into()));
        // a later group is used when the first one is no system
        assert_eq!(t("Foo (ALT) (PS2)"), Some("PS2".into()));
        assert_eq!(t("Gears of War 1,2,3,4 (  X360 ) (COGBox)"), Some("X360".into()));
        // no system
        assert_eq!(t("Forza Horizon 2 ExtraOptions"), None);
        assert_eq!(t("Foo (ReGPU)"), None);
        assert_eq!(t("Foo (2019)"), None);
        assert_eq!(t("Foo (ps4)"), None); // lower case words with a digit ("v2", "mk2") are not taken for systems
        assert_eq!(t("Foo (v2)"), None);
        assert_eq!(t("Foo (a very long note)"), None);
        assert_eq!(t("Foo (unclosed"), None);
        assert_eq!(t(""), None);
    }

    #[test]
    fn sort_by_system_plan_and_apply() {
        let mut d = Data::default();
        let names = ["A (PS4)", "B (X360)", "C (PS4)", "D (PS4) (ALT)", "E", "F (X360)", "G (NS2)", "H (PS2)"];
        for (i, n) in names.iter().enumerate() {
            let mut p = p("o", &format!("r{}", i), None);
            p.custom_name = Some(n.to_string());
            d.projects.push(p);
        }
        d.projects[7].category = Some("My own".into()); // chosen by hand: never touched
        let plan = plan_by_system(&d);
        let summary: Vec<(String, usize)> = plan.groups.iter().map(|g| (g.0.clone(), g.1.len())).collect();
        assert_eq!(summary, [("PS4".to_string(), 3), ("X360".to_string(), 2), ("NS2".to_string(), 1)]);
        assert_eq!((plan.no_system, plan.already_filed), (1, 1));
        assert_eq!(apply_system_plan(&mut d, &plan), (6, 0));
        assert_eq!(d.projects[0].category.as_deref(), Some("PS4"));
        assert_eq!(d.projects[2].category.as_deref(), Some("PS4"));
        assert_eq!(d.projects[4].category, None);
        assert_eq!(d.projects[7].category.as_deref(), Some("My own"));
        assert_eq!(d.settings.categories, ["PS4", "X360", "NS2"]);
        // a second run finds nothing left to do
        let again = plan_by_system(&d);
        assert!(again.groups.is_empty());
        assert_eq!((again.no_system, again.already_filed), (1, 7));
    }

    #[test]
    fn sort_by_system_respects_the_category_limit() {
        let mut d = Data::default();
        d.settings.categories = (0..MAX_CATEGORIES - 1).map(|i| format!("c{}", i)).collect();
        for (i, n) in ["A (PS4)", "B (PS3)", "C (PS3)"].iter().enumerate() {
            let mut p = p("o", &format!("r{}", i), None);
            p.custom_name = Some(n.to_string());
            d.projects.push(p);
        }
        let plan = plan_by_system(&d);
        // PS3 (2 projects) is the bigger group and takes the last free slot; PS4 does not fit
        assert_eq!(apply_system_plan(&mut d, &plan), (2, 1));
        assert_eq!(d.projects[0].category, None);
        assert_eq!(d.projects[1].category.as_deref(), Some("PS3"));
    }

    #[test]
    fn badge_counts_follow_the_tabs() {
        let rel = |id: i64| Release { id: Id::Int(id), tag: format!("v{}", id), name: String::new(), published_at: String::new(), url: String::new(), prerelease: false, source: "release".into() };
        let mut projects = vec![p("a", "one", Some("Games")), p("a", "two", Some("games")), p("a", "three", Some("Tools")), p("a", "four", None), p("a", "five", Some("Games"))];
        for (i, pr) in projects.iter_mut().enumerate() {
            pr.latest = Some(rel(2));
            pr.seen_id = Some(Id::Int(if i == 1 { 2 } else { 1 })); // "two" is up to date, the others have news
        }
        projects[4].latest = None; // nothing known about it: no update
        assert_eq!(update_count(&projects, None), 3);
        assert_eq!(update_count(&projects, Some("Games")), 1);
        assert_eq!(update_count(&projects, Some("TOOLS")), 1);
        assert_eq!(update_count(&projects, Some("Nothing")), 0);
        assert_eq!(update_count(&[], None), 0);
        assert_eq!((badge_text(1).as_str(), badge_text(99).as_str(), badge_text(100).as_str(), badge_text(5000).as_str()), ("1", "99", "99+", "99+"));
    }

    #[test]
    fn systems_know_their_brand() {
        let all = [
            (Brand::PlayStation, vec!["PS1", "PS4", "ps5", "PS 2", "PSP", "PSVita", "PlayStation 4"]),
            (Brand::Xbox, vec!["X360", "XBOX", "XBOX SE X", "Xbox 360", "xone"]),
            (Brand::Nintendo, vec!["NS", "NS2", "WiiU", "Wii", "3DS", "N64", "GC", "SNES", "Switch 2"]),
            (Brand::Sega, vec!["MODEL3", "Model 2", "Dreamcast", "Saturn", "NAOMI", "Genesis"]),
            (Brand::Arcade, vec!["ARCADE", "MAME", "Neo Geo"]),
            (Brand::Apple, vec!["iOS", "macOS", "Mac"]),
            (Brand::Android, vec!["Android"]),
            (Brand::Pc, vec!["DOS", "MS-DOS", "Windows", "PC", "Linux"]),
        ];
        for (brand, names) in &all {
            for n in names {
                assert_eq!(system_brand(n), Some(*brand), "{}", n);
            }
        }
        for n in ["", "All", "Tools", "PSX2K", "PSA", "NSFW", "Productivity", "Models", "PS"] {
            assert_eq!(system_brand(n), None, "{}", n);
        }
    }

    #[test]
    fn brand_colours_are_distinct_and_readable_on_dark() {
        let brands = [Brand::PlayStation, Brand::Xbox, Brand::Nintendo, Brand::Sega, Brand::Arcade, Brand::Apple, Brand::Android, Brand::Pc];
        for (i, a) in brands.iter().enumerate() {
            let Rgb(r, g, b) = a.rgb();
            let luma = (r as u32 * 299 + g as u32 * 587 + b as u32 * 114) / 1000;
            assert!(luma >= 100, "{:?} is too dark ({})", a, luma);
            for other in &brands[i + 1..] {
                assert_ne!(a.rgb(), other.rgb(), "{:?} / {:?}", a, other);
            }
        }
    }

    #[test]
    fn project_counts_per_tab() {
        let projects = vec![p("a", "one", Some("Games")), p("a", "two", Some("games")), p("a", "three", None)];
        assert_eq!(project_count(&projects, None), 3);
        assert_eq!(project_count(&projects, Some("GAMES")), 2);
        assert_eq!(project_count(&projects, Some("x")), 0);
    }
}

#[cfg(test)]
mod tests_v35 {
    use super::*;
    use serde_json::json;

    fn p(repo: &str, cat: Option<&str>) -> Project {
        let mut p = normalize_project(&json!({"owner": "o", "repo": repo})).unwrap();
        p.category = cat.map(String::from);
        p
    }
    fn data(cats: &[&str], projects: Vec<Project>) -> Data {
        let mut d = Data::default();
        d.settings.categories = cats.iter().map(|c| c.to_string()).collect();
        d.projects = projects;
        d
    }

    #[test]
    fn special_tabs_and_the_trash() {
        let mut a = p("a", Some("PS1"));
        let mut b = p("b", Some("PS1"));
        b.favorite = true;
        a.trashed = true;
        let ps = vec![a, b, p("c", None)];
        assert_eq!(project_count(&ps, None), 2); // the Trash is not in "All"
        assert_eq!(project_count(&ps, Some("ps1")), 1);
        assert_eq!(project_count(&ps, Some(FAV_FILTER)), 1);
        assert_eq!(project_count(&ps, Some(TRASH_FILTER)), 1);
        assert_eq!(update_count(&ps, Some(TRASH_FILTER)), 0);
        assert_eq!(clean_category("\u{1}favorites"), "favorites"); // a typed name can never be a special tab
    }

    #[test]
    fn rename_keeps_projects_order_and_style() {
        let mut d = data(&["A", "PS1", "C"], vec![p("x", Some("ps1")), p("y", Some("A"))]);
        set_category_color(&mut d, "PS1", Some(0x112233));
        assert_eq!(rename_category(&mut d, "ps1", "Sony 1").unwrap(), "Sony 1");
        assert_eq!(d.settings.categories, ["A", "Sony 1", "C"]);
        assert_eq!(d.projects[0].category.as_deref(), Some("Sony 1"));
        assert_eq!(style_of(&d.settings, "sony 1").unwrap().color, Some(0x112233));
        assert!(rename_category(&mut d, "Sony 1", "a").is_err()); // taken
        assert!(rename_category(&mut d, "Sony 1", "  ").is_err());
        assert_eq!(rename_category(&mut d, "Sony 1", "SONY 1").unwrap(), "SONY 1"); // only the capitals
        assert!(rename_category(&mut d, "Nope", "X").is_err());
    }

    #[test]
    fn tabs_sort_a_to_z_with_numbers_by_value() {
        let mut d = data(&["XBOX", "PS10", "ps2", "AMIGA", "PS1", "3DS", "iOS"], vec![p("x", Some("Multi"))]);
        assert!(sort_categories(&mut d));
        assert_eq!(d.settings.categories, ["3DS", "AMIGA", "iOS", "Multi", "PS1", "ps2", "PS10", "XBOX"]);
        assert!(!sort_categories(&mut d)); // already in order
    }

    #[test]
    fn dropping_a_tab() {
        let mut d = data(&["A", "B", "C", "D"], vec![]);
        assert_eq!(drop_place(0, 2, true, 4), Some(2)); // A dropped after C: B C A D
        assert_eq!(drop_place(3, 0, false, 4), Some(0)); // D before A
        assert_eq!(drop_place(1, 1, true, 4), None); // on itself
        assert_eq!(drop_place(1, 2, false, 4), None); // right where it is
        assert_eq!(drop_place(2, 99, true, 4), Some(3)); // past the end
        assert!(move_category_to(&mut d, "A", 2));
        assert_eq!(d.settings.categories, ["B", "C", "A", "D"]);
        assert!(!move_category_to(&mut d, "A", 2));
        assert!(!move_category_to(&mut d, "Nope", 0));
    }

    #[test]
    fn categories_move_and_stop_at_the_ends() {
        let mut d = data(&["A", "B", "C"], vec![p("x", Some("D"))]); // D is only used by a project
        assert!(move_category(&mut d, "C", -1));
        assert_eq!(d.settings.categories, ["A", "C", "B", "D"]);
        assert!(!move_category(&mut d, "A", -1));
        assert!(move_category(&mut d, "D", -3));
        assert_eq!(d.settings.categories, ["D", "A", "C", "B"]);
        assert!(!move_category(&mut d, "B", 1));
    }

    #[test]
    fn styles_are_kept_only_while_something_is_chosen() {
        let mut d = data(&["PS1"], vec![]);
        set_category_icon(&mut d, "ps1", Some("pad"));
        set_category_system(&mut d, "PS1", " Saturn ");
        assert_eq!(style_of(&d.settings, "PS1").unwrap().system.as_deref(), Some("Saturn"));
        assert_eq!(tab_icon(&d.settings, "PS1"), TabIcon::Kind(IconKind::Pad));
        set_category_icon(&mut d, "PS1", None);
        assert!(matches!(tab_icon(&d.settings, "PS1"), TabIcon::Badge(b) if b.label == "PS1")); // automatic again
        set_category_system(&mut d, "PS1", "");
        assert!(d.settings.category_styles.is_empty());
        set_category_color(&mut d, "Unknown", Some(1)); // not a category: nothing stored
        assert!(d.settings.category_styles.is_empty());
        remove_category(&mut d, "PS1");
    }

    #[test]
    fn system_badges_recall_the_machine_without_a_logo() {
        let ps2 = system_badge("ps2").unwrap();
        assert_eq!((ps2.label.as_str(), ps2.bg, ps2.fg), ("PS2", Rgb(0x0B, 0x0B, 0x10), Rgb(255, 255, 255)));
        assert_eq!(system_badge("PS5").unwrap().bg, Rgb(0xF2, 0xF3, 0xF7)); // the white one
        assert_eq!(system_badge("GBA").unwrap().bg, system_badge("gba").unwrap().bg);
        assert_eq!(system_badge("PlayStation 3").unwrap().label, "PS3");
        assert_eq!(system_badge("Xbox").unwrap().fg, Rgb(0x3D, 0xDC, 0x4A));
        assert!(system_badge("Amiga").is_some() && system_badge("DOS").is_some() && system_badge("Windows").is_some());
        assert!(system_badge("Tools").is_none());
        // the systems of a real list
        for n in ["PS5", "XBOX", "X360", "PS4", "NS2", "iOS", "PS3", "PS2", "PS1", "WiiU", "3DS", "NS", "N64", "ARCADE", "MODEL3", "SNES", "GC", "DOS", "ANDROID", "XBOX SERIES X", "AMIGA"] {
            assert!(system_badge(n).is_some(), "{}", n);
        }
        assert_eq!(system_badge("MODEL3").unwrap().label, "M3");
        assert_eq!(system_badge("XBOX SERIES X").unwrap().label, "XSX");
        assert_eq!(system_badge("Multi").unwrap().label, "MULTI"); // one project for several systems
        // the user's colour wins, with a readable text
        let mut s = Settings::default();
        s.category_styles.push(CategoryStyle { name: "PS2".into(), color: Some(0xFFFF00), ..Default::default() });
        assert!(matches!(tab_icon(&s, "PS2"), TabIcon::Badge(b) if b.bg == Rgb(255, 255, 0) && b.fg == Rgb(0x14, 0x16, 0x1F)));
    }

    #[test]
    fn badge_initials_of_names() {
        assert_eq!(badge_initials("PS2"), "PS2");
        assert_eq!(badge_initials("Retro games"), "RG");
        assert_eq!(badge_initials("Handheld"), "HAN");
        assert_eq!(badge_initials("Old school arcade stuff"), "OSA");
    }

    #[test]
    fn favorites_trash_and_the_order_of_checks() {
        let mut d = data(&[], vec![p("a", None), p("b", None), p("c", None)]);
        d.projects[0].last_checked = "2026-12-01T10:00:00".into();
        d.projects[1].last_checked = "2026-11-01T10:00:00".into();
        let keys = vec![project_key(&d.projects[2])];
        assert!(toggle_favorite(&mut d, &keys));
        assert!(d.projects[2].favorite);
        assert_eq!(check_order(&d.projects, false), [2, 1, 0]); // starred first, then the longest unchecked
        assert_eq!(check_order(&d.projects, true), [2]);
        assert_eq!(favorites_first(&d.projects, vec![0, 1, 2]), [2, 0, 1]);
        assert!(!toggle_favorite(&mut d, &keys));
        let kb = vec![project_key(&d.projects[1])];
        assert_eq!(set_trashed(&mut d, &kb, true), 1);
        assert_eq!(check_order(&d.projects, false), [2, 0]);
        d.projects[0].gone = GONE_AFTER;
        assert_eq!(gone_keys(&d.projects), [project_key(&d.projects[0])]);
        assert_eq!(empty_trash(&mut d), 1);
        assert_eq!(d.projects.len(), 2);
    }

    #[test]
    fn project_flags_round_trip() {
        let mut a = p("a", None);
        a.favorite = true;
        a.trashed = true;
        a.gone = 3;
        let back = normalize_project(&serde_json::to_value(&a).unwrap()).unwrap();
        assert!(back.favorite && back.trashed && back.gone == 3);
        let plain = serde_json::to_string(&p("b", None)).unwrap();
        assert!(!plain.contains("favorite") && !plain.contains("trashed") && !plain.contains("gone"));
        let d = parse_data("{\"settings\": {\"category_styles\": [{\"name\": \"PS1\", \"color\": 5, \"icon\": \"disc\"}, {\"name\": \"x\", \"icon\": \"bogus\"}, {\"name\": \"ps1\"}], \"favorites_first\": true}}").unwrap();
        assert!(d.settings.favorites_first);
        assert_eq!(d.settings.category_styles.len(), 2);
        assert_eq!(d.settings.category_styles[1].icon, None);
    }
}
