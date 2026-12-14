//! Stat filter for the Item Info screen - the code half of Item Scroller.
//!
//! The rest of this mod is a `.ui` layout override (`ui/layout/item_info.ui`);
//! this DLL adds the filtering the layout format cannot express.
//!
//! # Why the control is hand-built
//!
//! The `.ui` grammar has a `dropdown` runner, but no layout anywhere declares
//! its entries - the exe fills them and owns the selection - and the stable API
//! exposes dropdown state as read-only (`state_get_json` returns
//! `{"selected_item"}`; `state_set_json` accepts only checkbox / text_edit /
//! slider / selectable). A spawned `dropdown` would render empty and stay
//! empty, so the control is a `color_selectable` header over a panel of
//! `color_selectable` rows, styled with the game's own `main#strategy_option`.
//!
//! That style paints nothing until hovered (`image` is `#00000000` on both fill
//! and stroke), so at rest the header read as bare text rather than a control.
//! It therefore overrides its resting `image` with `main#dropdown`'s frame and
//! carries the game's own chevron sprite, flipped to `dropdown_up` while the
//! panel is open. The caret is an `image` child with `ignore_event: true` - the
//! idiom `database_edit_component/number_list_row` uses for the icon inside its
//! own selectable - so it cannot swallow clicks meant for the header beneath.
//!
//! # Graying rather than hiding
//!
//! Non-matching slots are disabled, not hidden: the grid is a `child_type:
//! Table`, so hiding a child risks holes or a reflow we do not control, and a
//! grayed grid keeps every item where the eye last saw it. The slot template
//! (`item_info_component/item_slot`) is a `color_icon_button` on
//! `main#tertiary_button`, whose `disabled:` palette is muted at 65% alpha - so
//! `disable: true` is the game's own gray-out. Its `#icon:image` child is a
//! separate node the button palette does not reach, so that is tinted directly
//! (it has no explicit color in the template, meaning plain white is the
//! correct value to restore).
//!
//! # The class filter
//!
//! The second dropdown groups items the way `riot_items_tfm2` does - Assassin,
//! Fighter, Tank, Mage, Marksman, Support. The pack writes that mapping down in
//! one place, `text/item_classes.json` (`{ "<slug>": "<class>" }`), which its
//! build compiles in and which also ships with it. No client API reaches the
//! compiled copy, so the shipped file is read from wherever the pack is
//! installed (see [`pack_dirs`]), and new items in the pack are classed here
//! without a change to this mod. Its `Boots`
//! entries, and any class name not in [`CLASSES`], are skipped. An item the
//! file does not know simply has no class, which reads as "grey under every
//! class" rather than as a wrong class; with no file at all (the pack is not
//! installed, or predates it) nothing is classed and the menu stays hidden.
//!
//! Unlike the stat filter, an unknown item is greyed rather than left lit: the
//! base game's items and the pack's own components have no class at all, so
//! leaving every unclassified item lit would filter nothing.
//!
//! The menu hides itself when the pack is not in the grid - a subscribed but
//! disabled pack still has its file on disk. Every slug in the file is one of
//! the pack's own items, so a single match in the grid is proof. The six base items it reskins as its `radiant_` tier are the
//! exception: they are classified, but they cannot count as proof, because
//! they sit in the grid with or without the pack.
//!
//! # The Boots section
//!
//! The grid is built by the exe, one `tier_header` per item tier and the items
//! under their own tier, so `riot_items_tfm2`'s boots land in two places:
//! Boots under Starter, the seven upgrades under Epic. The grid cannot be told
//! otherwise, and the stable API cannot move a node, so [`regroup_boots`]
//! removes the exe's boots slots and appends a Boots header and rebuilt slots
//! after the last section. The rebuilt slots keep the exe's node names (the
//! item ids), which is what the filters above look items up by, and what gives
//! the exe's own click handling its best chance of still reaching them.
//!
//! It only runs when the pack itself is in the grid - the same test that shows
//! the class menu - so another mod's item that happens to share a boots id is
//! left where the exe put it.
//!
//! The exe builds a new grid every time the screen opens (a tab switch
//! included), so the regroup is redone each time. The grid is hidden on
//! Classic until it is done (see [`VEIL_MAX_FRAMES`]), so the exe's order is
//! never seen being turned into the mod's. After the first regroup the grid
//! is rebuilt as soon as the exe has filled it, without waiting for it to
//! settle (see `known_grids`).
//!
//! # Where item stats come from
//!
//! Three sources, because there is no single one:
//!
//! - `setting_get_json(ItemSetting, "")` - the game's item document. Covers the
//!   30 base items, but with their base stats: a mod's merge over that document
//!   does not show through it.
//! - `config-default.json` shipped by mods that register items in code. Items
//!   added through `StableMod::add_item` live in an item vtable that no client
//!   API exposes, so their stats are unreachable at runtime; the Riot pack
//!   ships its 130 items' stats as data next to its DLL, keyed by the same ids
//!   and the same stat names. Without this, ~80% of a modded grid is unreadable
//!   and stays un-grayed.
//! - `setting/item_setting.item_setting` in any mod whose `mod.override_info`
//!   merges it over the game's item document - how the Riot pack rebalances
//!   the base items it renames. Applied last, stat by stat, the way the game
//!   merges it, so it can take a stat away as well as add one.
//!
//! Items resolved by no source are left lit rather than grayed, so an unknown
//! item is never wrongly dimmed.
//!
//! # The total price
//!
//! The card's price is one upgrade step's: Bastionbreaker's 650 is what turns
//! a Serrated Dirk into it, not what it costs from nothing. [`show_total`]
//! replaces it with the whole way up - the item's price plus the cheapest and
//! the dearest way to the item it is built from, as one number or a range.
//! An item's `previous_tier` items are alternatives, any one of them, which is
//! how the Riot pack sums what a held item has cost in a match.
//!
//! The paths come from the game's item settings, and from mods' merges over
//! them last. The settings hold every mod's items under `mod_items`, with
//! their prices and `next_tier`, and the game has written each one into the
//! `next_tier` of the items it is built from - the only place the links from
//! the game's items to a mod's components are written out, since a mod names
//! them as its own item's `previous_tier`. Links add up across the sources
//! rather than replace, so a merge file listing a game item's own `next_tier`
//! cannot cut them.
//!
//! The settings are the save's, and the game only ever adds those links, so a
//! save older than a recipe change still has the old one: Long Sword into
//! Madred's Razors, long after Madred's came to build from Hunter's Machete
//! alone. The Riot pack clears its own from the management server's copy, so
//! that copy is read ([`ServerItems`]) in preference to the client's, which
//! stays as the save was loaded.
//!
//! The exe says which item the card shows only by its name, so the item is
//! found by name, matched against the names on the grid's own slots - which
//! are in the player's language, whatever it is, and each slot is named after
//! its item. An item it cannot name, or price, keeps the exe's own number.

use mod_api_stable::*;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;

const MOD_ID: &str = "item_scroller_tfm2";

/// The exe addresses the grid as `data.item_list.contents`, but the screen's
/// root prefix is not part of the stable contract, so we search for the node.
const LIST_NODE: &str = "item_list";
const CONTENTS_NODE: &str = "contents";
/// Where the exe mounts the screen a tab switches to (`main.contents.<screen>`),
/// and the grid's path under that screen's root. Neither is in the stable
/// contract either, so they only make a fast path in front of the search.
const SCREEN_MOUNT: &str = "main.contents";
const SCREEN_LIST: &str = "data.item_list";
/// The item art and the name label inside a slot, from the `item_slot`
/// template.
const SLOT_ICON: &str = "icon";
const SLOT_NAME: &str = "name";
const SLOT_NAME_BG: &str = "name_bg";

const ROOT_NODE: &str = "item_filter";
/// The card column, and the node the control keeps itself pinned above.
const CARD_NODE: &str = "item_detail_bg";
const CARET_NODE: &str = "caret";

const MAX_DEPTH: usize = 16;
/// The full search for the screen walks the whole UI tree, and it runs all
/// game long while Item Info is closed, matches included. So it is spread over
/// frames, at most this many child lookups a frame, and a new sweep starts
/// only this long after the last one ended. It used to walk the whole tree in
/// one frame, every 30 frames.
const SEARCH_BUDGET: usize = 128;
const SEARCH_INTERVAL_US: u64 = 500_000;

/// Steam app id, for locating subscribed mods alongside the game folder.
const APP_ID: &str = "3009300";
/// Convention filename for a code mod that ships its item stats as data.
const MOD_ITEM_CONFIG: &str = "config-default.json";
/// A mod's merge over the game's item document, relative to its folder, and the
/// asset its `mod.override_info` has to name for the game to apply it.
const MOD_ITEM_SETTING: &str = "setting/item_setting.item_setting";
const MOD_OVERRIDE_INFO: &str = "mod.override_info";
const ITEM_SETTING_ASSET: &str = "asset/base/setting/item_setting";
/// What the client sends for the server to read its item settings now, rather
/// than at its next management tick, which only comes once the calendar moves.
const SERVER_COMMAND: &str = "item_scroller_tfm2.read_items";
/// How a label refers to an item's name for the game to resolve.
const ITEM_NAME_PREFIX: &str = "#asset/base/text/item?";
const ITEM_NAME_SUFFIX: &str = ".name";

/// The card's name and price labels, under the screen's `data` node - the exe
/// writes `data.item_detail.name` and `data.item_detail.price_area.price`.
const DETAIL_NAME: &str = "item_detail.name";
const DETAIL_PRICE: &str = "item_detail.price_area.price";
/// Upgrade steps a path is followed for at most: more than there are tiers,
/// and what ends a path that runs in a circle.
const MAX_STEPS: usize = 8;

/// The item pack whose classes the class menu lists: its folder name under
/// `mods/` when installed by hand, and its Workshop published file id when
/// subscribed.
const PACK_ID: &str = "riot_items_tfm2";
const PACK_WORKSHOP_ID: &str = "3739568852";
/// The pack's item -> class table, relative to its mod folder.
const PACK_CLASS_FILE: &str = "text/item_classes.json";

/// The game's own dropdown chevron and its flipped twin. Both sprites are
/// 8.78x5.06, so swapping one for the other never moves or resizes the caret.
const CARET_DOWN: &str = "source: \"asset/base/ui/icons/dropdown\";";
const CARET_UP: &str = "source: \"asset/base/ui/icons/dropdown_up\";";

const DIM_SLOT: &str = "disable: true;";
const LIT_SLOT: &str = "disable: false;";
const DIM_ICON: &str = "color: #ffffff59;";
const LIT_ICON: &str = "color: #ffffffff;";

/// `riot_items_tfm2`'s boots, in the order the Boots section shows them: the
/// tier-1 pair first, then its upgrades alphabetically.
const BOOTS: [&str; 8] = [
    "boots",
    "berserkers_greaves",
    "boots_of_swiftness",
    "gluttonous_greaves",
    "ionian_boots_of_lucidity",
    "mercurys_treads",
    "plated_steelcaps",
    "sorcerers_shoes",
];
/// The Boots section's header node. The exe names its own `<tier>_header`.
const BOOTS_HEADER: &str = "boots_header";
/// The header's text, which `riot_items_tfm2` ships beside the tier names it
/// already renames (`tier_header.1` .. `tier_header.5`).
const BOOTS_HEADER_TEXT: &str = "#asset/base/text/item?tier_header.boots";
/// The sheet every item icon is cut from, by `rect_tag` = the item's icon key.
const ICON_SHEET: &str = "asset/base/aseprite_resources/ingame/item_icons_18x18";

/// Written by the click handlers, which get only a reduced context and cannot
/// touch our state; one slot per menu. `usize::MAX` means "nothing clicked
/// since last read".
static CLICKED_ROW: [AtomicUsize; MENU_COUNT] =
    [const { AtomicUsize::new(usize::MAX) }; MENU_COUNT];
static CLICKED_HEAD: [AtomicBool; MENU_COUNT] = [const { AtomicBool::new(false) }; MENU_COUNT];

/// The dropdown, in order. Index 0 clears the filter; the rest match an item if
/// it grants ANY of the listed stat keys, so the flat and percentage forms both
/// count (an item giving +10% Attack Damage does grant AD). `adaptive_force`
/// scales with whichever of AD/AP the holder favours, so it counts for both.
const FILTERS: [(&str, &[&str]); 12] = [
    ("All Items", &[]),
    (
        "Attack Damage",
        &["attack", "attack_mult", "adaptive_force"],
    ),
    (
        "Magic Power",
        &["magic_power", "magic_power_mult", "adaptive_force"],
    ),
    ("Attack Speed", &["attack_speed_mult"]),
    ("Ability Haste", &["skill_cooldown_mult"]),
    ("Crit Chance", &["crit_chance"]),
    ("Health", &["hp", "hp_mult"]),
    ("Armor", &["defence", "defence_mult"]),
    (
        "Magic Resist",
        &["magic_resistance", "magic_resistance_mult"],
    ),
    ("Omnivamp", &["vamp"]),
    ("Movement Speed", &["move_speed_mult"]),
    ("Tenacity", &["toughness"]),
];

/// The class dropdown, in order. Index 0 clears the filter; every later index
/// is a class code, offset by one. The names are what the pack's class file
/// spells them as.
const CLASSES: [&str; 7] = [
    "All Classes",
    "Assassin",
    "Fighter",
    "Tank",
    "Mage",
    "Marksman",
    "Support",
];

/// item slug -> class code, which indexes [`CLASSES`] minus its first entry.
type ClassTable = BTreeMap<String, u8>;

/// The six base game items the pack reskins as its `radiant_` tier, mapped to
/// the slug the class table knows them by. They keep their base ids, so they
/// are the one kind of classified item that is in the grid whether or not the
/// pack is installed - which is why [`pack_class`] does not look at them.
const RESKINNED: [(&str, &str); 6] = [
    ("giants_horn_shard", "sunfire_cape"),
    ("impregnable_fortress", "thornmail"),
    ("prophet_of_the_abyss", "ludens_tempest"),
    ("storm_sovereign", "phantom_dancer"),
    ("veil_of_annihilation", "dragons_claw"),
    ("warlords_final_judgement", "bloodthirster"),
];

/// The class of an item the pack itself adds - and so also the test for whether
/// the pack is installed at all, since every slug in the table is one of its
/// items. A `radiant_` upgrade carries its base item's id under the prefix.
fn pack_class(classes: &ClassTable, id: &str) -> Option<u8> {
    classes
        .get(id.strip_prefix("radiant_").unwrap_or(id))
        .copied()
}

/// The class of any item in the grid, the reskinned base items included.
fn class_of(classes: &ClassTable, id: &str) -> Option<u8> {
    pack_class(classes, id).or_else(|| {
        RESKINNED
            .iter()
            .find(|(key, _)| *key == id)
            .and_then(|(_, slug)| classes.get(*slug).copied())
    })
}

/// The class code a dropdown index selects, or `None` for "All Classes".
fn class_filter(index: usize) -> Option<u8> {
    index.checked_sub(1).map(|code| code as u8)
}

// --- paths ----------------------------------------------------------------

fn join(path: &str, child: &str) -> String {
    if path.is_empty() {
        child.to_string()
    } else {
        format!("{path}.{child}")
    }
}

fn parent_of(path: &str) -> &str {
    path.rsplit_once('.').map_or("", |(head, _)| head)
}

/// The grid of an Item Info screen mounted at [`SCREEN_MOUNT`] or one of
/// `mounts`. One level down from each, so cheap enough for every frame: the
/// screen is found the frame it opens, and the Boots section and the menus are
/// in place before it is seen. The full search ([`search_step`]) takes many
/// frames to come round, and the grid used to be drawn as the exe built it
/// for that long before it was regrouped under the player's eyes.
fn find_mounted(ctx: &StableClient<'_>, mounts: &[String]) -> Option<String> {
    std::iter::once(SCREEN_MOUNT)
        .chain(mounts.iter().map(String::as_str))
        .flat_map(|mount| {
            ctx.ui_child_names(mount)
                .into_iter()
                .map(move |screen| join(&join(mount, &screen), SCREEN_LIST))
        })
        .find(|list| ctx.ui_exists(list))
}

/// Where the screen holding the grid at `list` is mounted, for
/// [`find_mounted`] to look next time: the item builds screen's popup, say.
fn mount_of(list: &str) -> Option<&str> {
    let screen = list.strip_suffix(SCREEN_LIST)?.strip_suffix('.')?;
    Some(parent_of(screen))
}

/// One frame's share of the search for `target`: walks the tree depth first
/// from the nodes on `stack`, children in order, until it finds the target or
/// has spent [`SEARCH_BUDGET`]. The tree can change between frames; a path on
/// the stack that has gone simply has no children.
fn search_step(ctx: &StableClient<'_>, stack: &mut Vec<(String, usize)>, target: &str) -> Option<String> {
    let mut spent = 0;
    while spent < SEARCH_BUDGET {
        let (path, depth) = stack.pop()?;
        let children = ctx.ui_child_names(&path);
        spent += children.len() + 1;
        if let Some(child) = children.iter().find(|child| *child == target) {
            let found = join(&path, child);
            if ctx.ui_exists(&found) {
                stack.clear();
                return Some(found);
            }
        }
        if depth < MAX_DEPTH {
            stack.extend(children.iter().rev().map(|child| (join(&path, child), depth + 1)));
        }
    }
    None
}

// --- item data ------------------------------------------------------------

/// item id -> the stat keys it grants (only non-zero ones are kept).
type ItemStats = BTreeMap<String, Vec<String>>;

fn nonzero(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Bool(flag) => *flag,
        serde_json::Value::Number(number) => number.as_f64().is_some_and(|value| value != 0.0),
        _ => false,
    }
}

fn record(items: &mut ItemStats, id: &str, keys: impl Iterator<Item = String>) {
    let entry = items.entry(id.to_string()).or_default();
    for key in keys {
        if !entry.contains(&key) {
            entry.push(key);
        }
    }
}

/// The id a settings entry is filed under.
///
/// The map key and the entry's own `key` agree for all but one base item -
/// `iron_blade` is `ironsword` - and it is the inner `key` the grid names its
/// slots by, so that is what we file under.
fn setting_id<'a>(map_key: &'a str, entry: &'a serde_json::Value) -> &'a str {
    entry
        .get("key")
        .and_then(|value| value.as_str())
        .filter(|key| !key.is_empty())
        .unwrap_or(map_key)
}

/// Every item in the game's item document - `{ "<id>": { "key": "<id>",
/// "stat": { ... } }, "mod_items": [...] }` - or in a mod's merge over it,
/// which has the same shape with fewer items and fields, by the id it is
/// filed under.
fn each_setting_item(document: &str, mut visit: impl FnMut(&str, &serde_json::Value)) {
    let document = document.trim_start_matches('\u{feff}');
    let Ok(root) = serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(document)
    else {
        return;
    };

    for (id, entry) in &root {
        if id == "mod_items" {
            for entry in entry.as_array().into_iter().flatten() {
                // Mod items carry their own id; the field name is not in the
                // stable contract, so accept the usual spellings.
                let id = ["id", "key", "name"]
                    .iter()
                    .find_map(|field| entry.get(field).and_then(|value| value.as_str()));
                if let Some(id) = id {
                    visit(id, entry);
                }
            }
        } else {
            visit(setting_id(id, entry), entry);
        }
    }
}

/// The game's item document.
fn absorb_item_setting(document: &str, items: &mut ItemStats) {
    each_setting_item(document, |id, entry| {
        let granted: Vec<String> = entry
            .get("stat")
            .and_then(|stat| stat.as_object())
            .map(|stat| {
                stat.iter()
                    .filter(|(_, value)| nonzero(value))
                    .map(|(key, _)| key.clone())
                    .collect()
            })
            .unwrap_or_default();
        record(items, id, granted.into_iter());
    });
}

/// A code mod's shipped stat table: `{ "<id>": { "attack": 65, ... } }` - flat,
/// with the same stat names the game uses. `price` and the `effect_*` keys
/// describe passives rather than granted stats, so they are skipped.
fn absorb_mod_config(document: &str, items: &mut ItemStats) {
    let document = document.trim_start_matches('\u{feff}');
    let Ok(root) = serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(document)
    else {
        return;
    };

    for (id, entry) in &root {
        let Some(fields) = entry.as_object() else {
            continue;
        };
        let keys = fields
            .iter()
            .filter(|(key, value)| {
                key.as_str() != "price" && !key.starts_with("effect_") && nonzero(value)
            })
            .map(|(key, _)| key.clone());
        record(items, id, keys);
    }
}

/// A mod's merge over the game's item document - the same shape, usually with
/// only some items, and possibly only some of their stats. Each stat it names
/// replaces the one already read, and the rest are left alone, as the game's
/// merge does. Replacing rather than adding matters: the Riot pack takes
/// Health off the Null-Magic Mantle (`mystic_cloak`) as well as giving its
/// Phantom Dancer (`thunderclaw`) movement speed.
fn absorb_setting_merge(document: &str, items: &mut ItemStats) {
    each_setting_item(document, |id, entry| {
        let Some(stat) = entry.get("stat").and_then(|stat| stat.as_object()) else {
            return;
        };
        let granted = items.entry(id.to_string()).or_default();
        for (key, value) in stat {
            granted.retain(|had| had != key);
            if nonzero(value) {
                granted.push(key.clone());
            }
        }
    });
}

/// Whether a mod's `mod.override_info` merges one of its files over the game's
/// `asset`. Only then does the game apply it - and only then do we, which keeps
/// a settings file that is merely lying in a folder (an unpacked copy of the
/// base game's, say) from being read as a mod's.
fn merges(override_info: &str, asset: &str) -> bool {
    serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(
        override_info.trim_start_matches('\u{feff}'),
    )
    .is_ok_and(|root| root.contains_key(asset))
}

/// Where subscribed Workshop items live: beside the game install rather than
/// inside it, one folder per published file id.
fn workshop_root(game: &Path) -> Option<PathBuf> {
    // ...steamapps/common/<game> -> ...steamapps/workshop/content/<app id>
    let steamapps = game.parent()?.parent()?;
    Some(steamapps.join("workshop").join("content").join(APP_ID))
}

/// Mod folders to look in: the game's own `mods/`, and subscribed Workshop
/// items.
fn mod_roots() -> Vec<PathBuf> {
    let Ok(cwd) = std::env::current_dir() else {
        return Vec::new();
    };
    let mut roots = vec![cwd.join("mods")];
    roots.extend(workshop_root(&cwd));
    roots
}

/// Where the item pack can be installed: by hand under its mod id, or from the
/// Workshop under its published file id. The manual copy comes first - with
/// both present, it is the one being worked on.
fn pack_dirs() -> Vec<PathBuf> {
    let Ok(cwd) = std::env::current_dir() else {
        return Vec::new();
    };
    let mut dirs = vec![cwd.join("mods").join(PACK_ID)];
    dirs.extend(workshop_root(&cwd).map(|root| root.join(PACK_WORKSHOP_ID)));
    dirs
}

/// The pack's class file: `{ "<slug>": "<class>" }`. Entries whose class is
/// not one the menu lists - `Boots`, chiefly - are dropped.
fn parse_class_file(document: &str) -> ClassTable {
    let document = document.trim_start_matches('\u{feff}');
    let Ok(root) = serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(document)
    else {
        return ClassTable::new();
    };
    root.iter()
        .filter_map(|(slug, class)| {
            let class = class.as_str()?;
            let code = CLASSES[1..].iter().position(|name| *name == class)?;
            Some((slug.clone(), code as u8))
        })
        .collect()
}

/// The first class file found in [`pack_dirs`], or an empty table.
fn load_class_file() -> ClassTable {
    pack_dirs()
        .into_iter()
        .find_map(|dir| std::fs::read_to_string(dir.join(PACK_CLASS_FILE)).ok())
        .map_or_else(ClassTable::new, |text| parse_class_file(&text))
}

/// Every mod's folder, in [`mod_roots`].
fn mod_dirs() -> Vec<PathBuf> {
    mod_roots()
        .into_iter()
        .filter_map(|root| std::fs::read_dir(root).ok())
        .flat_map(|entries| entries.flatten().map(|entry| entry.path()))
        .collect()
}

/// A mod's `file`, if its `mod.override_info` merges it over the game's `asset`.
fn merged_file(dir: &Path, asset: &str, file: &str) -> Option<String> {
    let override_info = std::fs::read_to_string(dir.join(MOD_OVERRIDE_INFO)).ok()?;
    if !merges(&override_info, asset) {
        return None;
    }
    std::fs::read_to_string(dir.join(file)).ok()
}

fn absorb_mod_files(dirs: &[PathBuf], items: &mut ItemStats) {
    for dir in dirs {
        if let Ok(text) = std::fs::read_to_string(dir.join(MOD_ITEM_CONFIG)) {
            absorb_mod_config(&text, items);
        }
    }
    // Merges go last: they are what the game actually applies to the items
    // they name, so they get the final word on those items' stats.
    for dir in dirs {
        if let Some(text) = merged_file(dir, ITEM_SETTING_ASSET, MOD_ITEM_SETTING) {
            absorb_setting_merge(&text, items);
        }
    }
}

/// Prices and build paths from mods' merges over the game's item document.
fn absorb_mod_paths(dirs: &[PathBuf], entries: &mut PathEntries, icons: &mut BTreeMap<String, String>) {
    for dir in dirs {
        if let Some(text) = merged_file(dir, ITEM_SETTING_ASSET, MOD_ITEM_SETTING) {
            each_setting_item(&text, |id, entry| {
                absorb_path_entry(entries, id, entry);
                absorb_icon(icons, id, entry);
            });
        }
    }
}

/// An item's icon frame in the item icon sheet, which a later source replaces.
fn absorb_icon(icons: &mut BTreeMap<String, String>, id: &str, entry: &serde_json::Value) {
    if let Some(icon) = entry.get("icon").and_then(|icon| icon.as_str()) {
        icons.insert(id.to_string(), icon.to_string());
    }
}

// --- the control ----------------------------------------------------------

const ROW_WIDTH: u32 = 246;
const ROW_HEIGHT: u32 = 28;
const PANEL_WIDTH: u32 = 260;
const HEAD_WIDTH: u32 = 260;
const HEAD_HEIGHT: u32 = 32;
/// Space between the two heads. The pair is right-anchored, so it grows left
/// into the gap above the item grid: 2 * 260 + 8 leaves 12px of the 540px root
/// to spare, and stops 64px clear of `#sub_tabs`, which ends at x 1008.
const MENU_GAP: u32 = 8;
/// The pair is only ever as wide as the root it is anchored inside.
const _: () = assert!(HEAD_WIDTH * 2 + MENU_GAP <= ROOT_WIDTH);
/// Right inset of the caret, matching `main#dropdown`'s own `icon_layout`.
const CARET_INSET: u32 = 20;
/// Gap between rows, and the panel's inset. Both are written into the spawn
/// source below, so they live here to keep `panel_height` honest.
const ROW_SPACING: u32 = 2;
const PANEL_PADDING: u32 = 6;
/// Where the panel hangs below the head, and how tall the root is with the
/// panel closed.
const PANEL_Y: u32 = 36;
const ROOT_HEIGHT: u32 = 40;
/// The root spans the card column, so the right-anchored head lands over it.
const ROOT_WIDTH: u32 = 540;
const ROOT_X: i32 = 1060;
/// Where `#item_detail_bg` sits on the full Game Info screen: below the tab
/// strip. The prematch popup has no tab strip and the exe shifts it up to 0.
const CARD_Y: u32 = 52;
/// Space left between the control's bottom edge and the top of the card column.
const CONTROL_GAP: u32 = 6;
/// How far left the control is pulled once it has ridden up out of the screen
/// body and into the prematch popup's title bar, whose right end is the close
/// button. Without it the head would sit under the X.
const POPUP_X_INSET: i32 = 50;
/// How much further up the control goes in that same title bar. `place` can
/// only measure down to the top of the card, and the bar is chrome the exe
/// draws outside `#data`, so there is no node to centre against - this is the
/// rest of the way to level with the title and the close button.
const POPUP_Y_LIFT: i32 = 6;

const MENU_COUNT: usize = 2;
/// Index of each menu in [`MENUS`], and into `State::current`.
const STAT: usize = 0;
const CLASS: usize = 1;

#[derive(Clone, Copy)]
struct Menu {
    head: &'static str,
    panel: &'static str,
    /// Offset from the root's right edge. Both menus are right-anchored, so
    /// the stat one keeps the spot it has always had and the class one hangs
    /// off its left.
    x: i32,
}

const MENUS: [Menu; MENU_COUNT] = [
    Menu {
        head: "head",
        panel: "panel",
        x: 0,
    },
    Menu {
        head: "class_head",
        panel: "class_panel",
        x: -((HEAD_WIDTH + MENU_GAP) as i32),
    },
];

fn options(menu: usize) -> usize {
    if menu == STAT {
        FILTERS.len()
    } else {
        CLASSES.len()
    }
}

fn option_label(menu: usize, index: usize) -> &'static str {
    if menu == STAT {
        FILTERS[index].0
    } else {
        CLASSES[index]
    }
}

/// A head shows the chosen option, and does so twice: the runner reads the
/// declared `text` property, and `ui_set_text` covers the label node itself.
fn set_head_label(ctx: &mut StableClient<'_>, head: &str, label: &str) {
    ctx.ui_set_properties(head, &format!("text: \"{label}\";"));
    ctx.ui_set_text(head, label);
}

/// The panel paints its own background, and a painted node needs a real height.
///
/// With `height: auto` the fill covered only the first row while the rest of the
/// list drew straight over the item card behind it. Every other `auto` in this
/// mod is on an `:empty` or `:label` node, and the panel's parent
/// (`item_filter`) is a fixed 40px, so `auto` has nothing to grow against.
/// Computed rather than hardcoded so adding a filter cannot silently re-open the
/// same gap.
fn panel_height(menu: usize) -> u32 {
    let rows = options(menu) as u32;
    rows * ROW_HEIGHT + rows.saturating_sub(1) * ROW_SPACING + PANEL_PADDING * 2
}

/// How tall the root has to be for the open panel to fit inside it. The two
/// panels are different lengths, so this is asked of whichever one is open.
fn root_open_height(menu: usize) -> u32 {
    PANEL_Y + panel_height(menu)
}

/// Shows the open menu's panel and hides the other's - only ever one at a
/// time, so the two lists can never overlap.
///
/// The panel is a child of the root, and the root is a fixed 40px strip, so the
/// panel's painted background was being clipped to that 40px — covering only the
/// first row while the `color_selectable` rows, which draw separately and carry
/// no `z`, spilled out over the item card behind. Giving the panel its own
/// height was not enough on its own; the root has to make room for it. It is
/// restored on close so the collapsed control still occupies just its own strip
/// and never sits over the card.
fn set_open(ctx: &mut StableClient<'_>, root: &str, open: Option<usize>) {
    for (menu, spec) in MENUS.iter().enumerate() {
        let shown = open == Some(menu);
        ctx.ui_set_visible(&join(root, spec.panel), shown);
        let caret = join(&join(root, spec.head), CARET_NODE);
        ctx.ui_set_properties(&caret, if shown { CARET_UP } else { CARET_DOWN });
    }
    let height = open.map_or(ROOT_HEIGHT, root_open_height);
    ctx.ui_set_properties(root, &format!("height: {height}px;"));
}

/// One menu: the head, and the panel that drops out of it.
fn menu_source(menu: usize) -> String {
    let mut rows = String::new();
    for index in 0..options(menu) {
        let label = option_label(menu, index);
        rows.push_str(&format!(
            "#opt{index}:color_selectable {{ @\"asset/base/style/main#strategy_option\"; \
             width: {ROW_WIDTH}px; height: {ROW_HEIGHT}px; \
             label: {{ size: 14; }} selected_label: {{ size: 14; }} \
             text: \"{label}\"; }} "
        ));
    }

    let Menu { head, panel, x } = MENUS[menu];
    let height = panel_height(menu);
    let title = option_label(menu, 0);
    // The class menu stays hidden until the pack whose classes it lists has
    // been seen in the grid, so it never offers a filter that matches nothing.
    let hidden = if menu == STAT { "" } else { "visible: false; " };
    format!(
        "#{head}:color_selectable {{ @\"asset/base/style/main#strategy_option\"; \
           anchor_x: 1; pivot_x: 1; x: {x}px; {hidden}\
           width: {HEAD_WIDTH}px; height: {HEAD_HEIGHT}px; \
           image: {{ color: #4a4c56ff; back_color: #1d1f2cff; stroke: 1; \
                     rounding: Uniform {{ rounding: 8; }} \
                     hover: {{ color: #a5a5abff; }} }} \
           label: {{ size: 15; }} selected_label: {{ size: 15; }} \
           text: \"{title}\"; \
           #{CARET_NODE}:image {{ {CARET_DOWN} ignore_event: true; color: #a5a5abff; \
             anchor_x: 1; pivot_x: 1; x: -{CARET_INSET}px; \
             anchor_y: 0.5; pivot_y: 0.5; width: 8.78px; height: 5.06px; }} }} \
         #{panel}:color {{ anchor_x: 1; pivot_x: 1; x: {x}px; y: {PANEL_Y}px; \
           width: {PANEL_WIDTH}px; height: {height}px; visible: false; \
           color: #4a4c56ff; back_color: #161721ff; stroke: 1; \
           rounding: Uniform {{ rounding: 8; }} \
           padding: {{ left: {PANEL_PADDING}px; right: {PANEL_PADDING}px; \
                       top: {PANEL_PADDING}px; bottom: {PANEL_PADDING}px; }} \
           child_type: TopToBottom {{ spacing: {ROW_SPACING}px; }} \
           {rows} }} "
    )
}

fn control_source() -> String {
    let menus: String = (0..MENU_COUNT).map(menu_source).collect();
    // Where the control lands on the full Game Info screen; `place` corrects it
    // from the card's real position as soon as there is a layout pass to read.
    let spawn_y = CARD_Y as i32 - (ROOT_HEIGHT + CONTROL_GAP) as i32;
    format!(
        "{ROOT_NODE}:empty {{ x: {ROOT_X}px; y: {spawn_y}px; \
         width: {ROOT_WIDTH}px; height: {ROOT_HEIGHT}px; {menus} }}"
    )
}

/// Keeps the control pinned just above the card column, and reports the `y` it
/// settled on.
///
/// `#item_detail_bg` is declared at `y: 52`, clear of the tab strip above it.
/// The prematch popup has no tab strip, so the exe shifts the whole column up
/// to `y: 0` - and the control, being our node rather than one of the exe's,
/// did not come along. It stayed at `y: 6` and sat on the card's Tier label.
/// Measuring off the card each frame tracks whichever screen we are on instead
/// of guessing which one it is.
///
/// Rects come back in drawn pixels, so they are divided by the scale the root
/// is drawn at - its measured width over the `ROOT_WIDTH` it declares - to get
/// back to the units `ui_set_properties` expects.
fn place(ctx: &StableClient<'_>, host: &str, root: &str) -> Option<i32> {
    let (_, host_y, _, _) = ctx.ui_node_rect(host)?;
    let (_, card_y, _, _) = ctx.ui_node_rect(&join(host, CARD_NODE))?;
    let (_, _, root_w, _) = ctx.ui_node_rect(root)?;

    let scale = root_w / ROOT_WIDTH as f32;
    if !scale.is_finite() || scale <= 0.0 {
        return None;
    }
    let card_top = ((card_y - host_y) / scale).round() as i32;
    Some(card_top - (ROOT_HEIGHT + CONTROL_GAP) as i32)
}

// --- filtering ------------------------------------------------------------

/// Applies both filters by graying every slot that fails either one.
///
/// A slot we have no stats for is left lit, but a slot we have no class for is
/// grayed: see the class-filter note at the top of the file for why the two
/// unknowns are treated as opposites.
fn apply(
    items: &ItemStats,
    classes: &ClassTable,
    ctx: &mut StableClient<'_>,
    contents: &str,
    keys: &[&str],
    class: Option<u8>,
) {
    let mut unresolved: Vec<String> = Vec::new();

    for child in ctx.ui_child_names(contents) {
        let slot = join(contents, &child);
        let icon = join(&slot, SLOT_ICON);
        // The tier headers are children of the grid too, and are not items.
        // The slot template's `#icon` is what tells the two apart.
        if !ctx.ui_exists(&icon) {
            continue;
        }

        let stat_dim = !keys.is_empty()
            && match items.get(&child) {
                Some(granted) => !keys.iter().any(|key| granted.iter().any(|had| had == key)),
                None => {
                    unresolved.push(child.clone());
                    false
                }
            };
        let class_dim = class.is_some_and(|wanted| class_of(classes, &child) != Some(wanted));
        let dim = stat_dim || class_dim;

        ctx.ui_set_properties(&slot, if dim { DIM_SLOT } else { LIT_SLOT });
        ctx.ui_set_properties(&icon, if dim { DIM_ICON } else { LIT_ICON });
    }

    dump_unresolved(&unresolved);
}

/// One-shot dump of the child names `apply` could not resolve to an item.
///
/// `apply` deliberately leaves them lit so a real item is never wrongly dimmed,
/// which also means a name that never resolves stays highlighted under every
/// filter with nothing on screen saying so. Written once, beside the game
/// executable, purely so they can be identified.
static UNRESOLVED_DUMPED: AtomicBool = AtomicBool::new(false);

fn dump_unresolved(names: &[String]) {
    if names.is_empty() || UNRESOLVED_DUMPED.swap(true, Ordering::Relaxed) {
        return;
    }
    let mut body = format!(
        "item_scroller_tfm2: {} child node name(s) in the item grid matched no entry in either stat source, so they stay lit under every filter:\n\n",
        names.len()
    );
    for name in names {
        body.push_str(name);
        body.push('\n');
    }
    if let Ok(cwd) = std::env::current_dir() {
        let _ = std::fs::write(cwd.join("item_scroller_unresolved.txt"), body);
    }
}

// --- the UI style ---------------------------------------------------------

/// The game's settings file, relative to its folder, and the setting in it
/// that picks the UI style: `Classic`, or game 0.8.0's redesign in `Light` or
/// `Dark`. The redesign swaps every layout for a `_d` twin, Item Info's grid
/// included, and builds that grid its own way.
const GAME_CONFIG: &str = "config/game/base.json";
const UI_STYLE_KEY: &str = "ui_style";
const CLASSIC_STYLE: &str = "Classic";

/// Whether the game is on its Classic UI style, the one the Boots section is
/// built for. A missing file or setting means a game from before the
/// redesign, which only had Classic.
fn classic_style() -> bool {
    let Some(path) = game_config() else {
        return true;
    };
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|config| config.get(UI_STYLE_KEY)?.as_str().map(str::to_string))
        .is_none_or(|style| style == CLASSIC_STYLE)
}

/// The game config's full path, worked out once. The game runs from its own
/// folder.
fn game_config() -> Option<&'static Path> {
    static PATH: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    PATH.get_or_init(|| std::env::current_dir().ok().map(|cwd| cwd.join(GAME_CONFIG))).as_deref()
}

/// When the game config was last written, which is when the style can have
/// changed: it is checked every frame the screen is open, one file time
/// lookup, so a switch is caught the frame it is saved (a style read late
/// would rebuild the new style's grid as the old one's). [`classic_style`]
/// only re-reads the file when it moves.
fn style_stamp() -> Option<std::time::SystemTime> {
    std::fs::metadata(game_config()?).ok()?.modified().ok()
}

// --- one layout for every UI style ----------------------------------------

/// The override serves every UI style, because a mod's layout wins over the
/// theme's remap to the redesign's `item_info_d`. So the layout is the
/// redesign's node tree (Classic's plus the card's `chips`, `effect_box`,
/// `path_line`, `path` and `spacer`, without which the redesign left the card
/// blank) with Classic's sizes, and this sets what differs per style, as
/// `(path under the screen's data node, properties)`.
///
/// Only sizes, visibility and child layout: colours stay in the layout, where
/// the theme recolours them. The redesign's grid and builds lists have no
/// child layout (the exe places every piece), so Classic's tables are set
/// here rather than in the layout.
const CLASSIC_PROPS: &[(&str, &str)] = &[
    ("item_list_bg", "width: 1045px;"),
    ("item_list", "width: 1043px;"),
    ("item_list.contents", "x: 20px; y: 12px; width: 1002px; child_type: Table { spacing_x: 8px; spacing_y: 8px; }"),
    ("item_detail_bg", "x: 1060px; width: 540px;"),
    ("item_detail", "x: 1060px; width: 540px; speed: 0; bar_width: 0;"),
    ("item_detail.icon_slot", "width: 60px; height: 60px;"),
    ("item_detail.icon_slot.icon", "width: 40px; height: 40px;"),
    ("item_detail.name", "x: 92px; y: 20px; width: 428px;"),
    ("item_detail.price_area", "x: 92px; y: 50px;"),
    ("item_detail.chips", "visible: false;"),
    ("item_detail.desc", "x: 20px; y: 100px; width: 500px; height: 300px; size: 16; line_height: 20;"),
    ("item_detail.effect_box", "visible: false;"),
    ("item_detail.path_line", "visible: false;"),
    ("item_detail.sub_items_section", "width: 500px;"),
    ("item_detail.sub_items_section.header", "width: 500px;"),
    ("item_detail.sub_items_section.slots", "width: 500px; child_type: Table { spacing_x: 10px; spacing_y: 8px; }"),
    ("item_detail.upper_items_section", "width: 500px;"),
    ("item_detail.upper_items_section.header", "width: 500px;"),
    ("item_detail.upper_items_section.slots", "width: 512px; child_type: Table { spacing_x: 10px; spacing_y: 8px; }"),
];

/// The redesign (`item_info_d`) where the exe does not set it itself. It
/// sizes the panels and places the name, price, description and paths; the
/// rest is the redesign layout's own.
const REDESIGN_PROPS: &[(&str, &str)] = &[
    ("item_detail", "speed: 100; bar_width: 4;"),
    ("item_detail.icon_slot", "width: 72px; height: 72px;"),
    ("item_detail.icon_slot.icon", "width: 54px; height: 54px;"),
    ("item_detail.chips", "visible: true;"),
    ("item_detail.desc", "width: 420px; size: 18; line_height: 26;"),
    ("item_detail.path_line", "visible: true;"),
    ("item_detail.sub_items_section", "width: 420px;"),
    ("item_detail.sub_items_section.header", "width: 420px;"),
    ("item_detail.sub_items_section.slots", "width: 420px;"),
    ("item_detail.upper_items_section", "width: 420px;"),
    ("item_detail.upper_items_section.header", "width: 420px;"),
    ("item_detail.upper_items_section.slots", "width: 420px;"),
];

/// The redesign card's effect box, which gets an item's `option` text alone.
const EFFECT_TEXT: &str = "item_detail.effect_box.text";

/// Drops the blank lines an item's effect text starts with, on the redesign.
/// Item packs open it with a newline (`riot_items_tfm2` does), which Classic
/// needs to set the effect apart from the stats in one description; the
/// redesign's box shows it as an empty first line, and is not sized for it,
/// so the last line ran out of the box.
fn trim_effect_text(ctx: &mut StableClient<'_>, host: &str) {
    let path = join(host, EFFECT_TEXT);
    let Some(text) = ctx.ui_text(&path) else {
        return;
    };
    let trimmed = text.trim_start_matches(['\n', '\r']);
    if trimmed.len() != text.len() {
        ctx.ui_set_text(&path, trimmed);
    }
}

/// The redesign card's stats, over the effect box, and its line height there
/// (`REDESIGN_PROPS`).
const DESC_TEXT: &str = "item_detail.desc";
const DESC_LINE_HEIGHT: f32 = 26.0;

/// The stats text with its empty lines taken out: none at either end, and at
/// most one in a row. Item packs write some stats as blank lines or as
/// paragraphs: `riot_items_tfm2` hides `base_attack_damaged_reduce` behind a
/// lone line break and opens its passives with two, for Classic's one long
/// description. The redesign sets the effect apart in its own box, so they
/// only left a gap over it, on the base items the pack reworks. Returns the
/// text and how many line breaks came out.
fn clean_desc(text: &str) -> (String, usize) {
    let mut clean = String::with_capacity(text.len());
    let mut breaks = 0;
    for ch in text.trim_matches(['\n', '\r']).chars() {
        if ch == '\r' {
            continue;
        }
        if ch == '\n' {
            breaks += 1;
            if breaks > 2 {
                continue;
            }
        } else {
            breaks = 0;
        }
        clean.push(ch);
    }
    let lines = |t: &str| t.matches('\n').count();
    let removed = lines(text) - lines(&clean);
    (clean, removed)
}

/// What [`trim_desc_text`] made of the stats on the card.
#[derive(Debug, Default)]
struct DescTrim {
    /// The cleaned text, and how many line breaks came out of the exe's.
    text: String,
    removed: usize,
    /// Frames since the text changed, so rects are read only once they are
    /// past the last item's (see [`fit_effect_box`]).
    held: u32,
}

/// A label off the card, styled as the redesign's stats, that measures the
/// cleaned stats text: the exe sizes the stats from the text it wrote, empty
/// lines and all, and that height is all its rect gives. Off screen, and
/// clear, rather than hidden, so it is still laid out.
const DESC_PROBE: &str = "item_scroller_desc_probe";
const DESC_WIDTH: f32 = 420.0;

fn desc_probe_source() -> String {
    format!(
        "{DESC_PROBE}:label {{ @\"asset/base/style/main#label\"; x: -4000px; y: 0px; \
           width: {DESC_WIDTH}px; size: 18; line_height: {DESC_LINE_HEIGHT}; fit_height: true; \
           color: #00000000; ignore_event: true; text: \"\"; }}"
    )
}

/// The gap the exe leaves between the stats and the effect box, before one
/// has been seen: the mode of those seen is used after.
const DESC_GAP: f32 = 12.0;
/// How many gaps are kept, and the range one has to be in to count: the exe
/// estimates the stats' height, and an item it got a line wrong is no guide.
const DESC_GAPS_KEPT: usize = 32;
const DESC_GAP_RANGE: std::ops::RangeInclusive<f32> = 0.0..=40.0;

/// The gap seen most often, rounded to the pixel.
fn usual_gap(gaps: &[f32]) -> Option<f32> {
    let mut counts: BTreeMap<i32, usize> = BTreeMap::new();
    for gap in gaps {
        *counts.entry(gap.round() as i32).or_default() += 1;
    }
    counts.into_iter().max_by_key(|(gap, count)| (*count, -gap)).map(|(gap, _)| gap as f32)
}

/// Takes the empty lines out of the redesign card's stats (see
/// [`clean_desc`]) and closes the gap they left over the effect box. The exe
/// places the box from the text it wrote, once per item, so cleaning the text
/// alone left the gap where it was.
///
/// The box goes under the cleaned text as measured by [`DESC_PROBE`], with the
/// gap the exe leaves on items it had nothing to clean, learned as they are
/// shown. Those items' boxes are left where the exe put them.
fn trim_desc_text(state: &mut State, ctx: &mut StableClient<'_>, host: &str) {
    let path = join(host, DESC_TEXT);
    let Some(text) = ctx.ui_text(&path) else {
        return;
    };
    let (clean, removed) = clean_desc(&text);
    if removed > 0 {
        ctx.ui_set_text(&path, &clean);
    }
    let probe = join(host, DESC_PROBE);
    if !state.desc_probe {
        state.desc_probe = ctx.ui_exists(&probe) || ctx.ui_spawn_source(host, &desc_probe_source());
        state.desc = None;
        return;
    }
    match state.desc.as_mut() {
        Some(desc) if desc.text == clean => {
            // The exe wrote the text again, for this item or another with the
            // same stats; what came out of it holds.
            desc.removed = desc.removed.max(removed);
        }
        _ => {
            ctx.ui_set_text(&probe, &clean);
            state.desc = Some(DescTrim { text: clean, removed, held: 0 });
        }
    }
    let Some(desc) = state.desc.as_mut() else {
        return;
    };
    // A probe just spawned can miss the text, being not yet addressable: it
    // is only trusted once it says what was set.
    if ctx.ui_text(&probe).as_deref() != Some(desc.text.as_str()) {
        ctx.ui_set_text(&probe, &desc.text);
        desc.held = 0;
        return;
    }
    desc.held = desc.held.saturating_add(1);
    // The probe is measured, and the rects are this item's, from the third
    // frame on.
    if desc.held < 3 {
        return;
    }
    let box_path = join(host, EFFECT_BOX);
    if ctx.ui_visible(&box_path) != Some(true) {
        return;
    }
    let (Some((_, desc_y, _, _)), Some((_, _, _, text_h)), Some((_, box_y, _, _)), Some((_, anchor_y, _, _))) = (
        ctx.ui_node_rect(&path),
        ctx.ui_node_rect(&probe),
        ctx.ui_node_rect(&box_path),
        ctx.ui_node_rect(&join(host, CARD_ANCHOR)),
    ) else {
        return;
    };
    if text_h <= 0.0 {
        return;
    }
    let origin = anchor_y - CARD_ANCHOR_Y;
    let text_bottom = desc_y + text_h;
    if desc.removed == 0 {
        if desc.held == 3 {
            let gap = box_y - text_bottom;
            if DESC_GAP_RANGE.contains(&gap) {
                if state.desc_gaps.len() >= DESC_GAPS_KEPT {
                    state.desc_gaps.remove(0);
                }
                state.desc_gaps.push(gap);
            }
        }
        return;
    }
    let gap = usual_gap(&state.desc_gaps).unwrap_or(DESC_GAP);
    let target = (text_bottom + gap - origin).round();
    if (box_y - origin - target).abs() > 0.5 {
        ctx.ui_set_properties(&box_path, &format!("y: {target}px;"));
    }
}

/// The effect box, the rule and builds list the exe stacks under it, and a
/// piece it never moves, to tell layout positions from on-screen ones in the
/// scrolling card.
const EFFECT_BOX: &str = "item_detail.effect_box";
const PATH_LINE: &str = "item_detail.path_line";
const PATH: &str = "item_detail.path";
/// An invisible strip from the card's top whose height is how far the card
/// scrolls. It is never stacked with the rest: moved down, it pushed the
/// builds list out of sight and made the card scroll over nothing.
const CARD_SPACER: &str = "item_detail.spacer";
const CARD_ANCHOR: &str = "item_detail.icon_slot";
const CARD_ANCHOR_Y: f32 = 20.0;
/// The box's room around its text: the text's y in it, above and below.
const EFFECT_PAD: f32 = 24.0;
/// The exe's own spacing (`item_info_d.rs`, game 0.8.0): from the box's bottom
/// to the rule, to the builds list, and to the card's end without a list, and
/// what it leaves under the list.
const BOX_TO_LINE: f32 = 16.0;
const BOX_TO_PATH: f32 = 32.0;
const BOX_TO_END: f32 = 34.0;
const PATH_TO_END: f32 = 20.0;

/// How far the card scrolls: past the builds list when there is one (its
/// height), or past the effect box, which ends at `box_bottom`.
fn card_length(box_bottom: f32, path_height: Option<f32>) -> f32 {
    match path_height {
        Some(height) => box_bottom + BOX_TO_PATH + height + PATH_TO_END,
        None => box_bottom + BOX_TO_END,
    }
}

/// Sizes the effect box to its text. The exe estimates the height, a line
/// out either way (a long effect ran out of the box, a short one left a blank
/// line under it), so the text measures itself (`fit_height` in the layout)
/// and the box and everything under it follow, spaced as the exe spaces them.
///
/// Rects are a layout pass behind, and a hidden node's is empty, so nothing is
/// placed from a box that was only just shown.
fn fit_effect_box(ctx: &mut StableClient<'_>, host: &str) {
    let box_path = join(host, EFFECT_BOX);
    if ctx.ui_visible(&box_path) != Some(true) {
        return;
    }
    let (Some((_, box_y, _, box_h)), Some((_, _, _, text_h)), Some((_, anchor_y, _, anchor_h))) = (
        ctx.ui_node_rect(&box_path),
        ctx.ui_node_rect(&join(host, EFFECT_TEXT)),
        ctx.ui_node_rect(&join(host, CARD_ANCHOR)),
    ) else {
        return;
    };
    if box_h <= 0.0 || text_h <= 0.0 || anchor_h <= 0.0 {
        return;
    }
    let origin = anchor_y - CARD_ANCHOR_Y;
    let height = (text_h + EFFECT_PAD).round();
    if (box_h - height).abs() > 0.5 {
        ctx.ui_set_properties(&box_path, &format!("height: {height}px;"));
    }
    let bottom = box_y - origin + height;
    for (path, gap) in [(PATH_LINE, BOX_TO_LINE), (PATH, BOX_TO_PATH)] {
        let path = join(host, path);
        let target = (bottom + gap).round();
        if ctx.ui_visible(&path) == Some(true)
            && ctx.ui_node_rect(&path).is_some_and(|(_, y, _, _)| (y - origin - target).abs() > 0.5)
        {
            ctx.ui_set_properties(&path, &format!("y: {target}px;"));
        }
    }
    let path = join(host, PATH);
    let path_height = (ctx.ui_visible(&path) == Some(true))
        .then(|| ctx.ui_node_rect(&path).map_or(0.0, |(_, _, _, h)| h));
    let length = card_length(bottom, path_height).round();
    let spacer = join(host, CARD_SPACER);
    if ctx.ui_node_rect(&spacer).is_some_and(|(_, _, _, h)| (h - length).abs() > 0.5) {
        ctx.ui_set_properties(&spacer, &format!("height: {length}px;"));
    }
}

/// Sets the screen up for its style. Run once each time the screen opens and
/// each time the style changes.
fn apply_style(ctx: &mut StableClient<'_>, host: &str, classic: bool) {
    let props = if classic { CLASSIC_PROPS } else { REDESIGN_PROPS };
    for (path, source) in props {
        ctx.ui_set_properties(&join(host, path), source);
    }
}

// --- the redesign's catalog -----------------------------------------------

/// The redesigned grid is a catalog: a column per item category, under the
/// headings `head0`..`head6`, and rows grouped by tier, each tier marked by
/// `tier_rowN` badges. The exe only puts the base game's items under their
/// headings; mod items it deals out in order after them, seven to a row, so
/// with an item pack most of them sat under the wrong heading. This places
/// every item under its own category instead, giving each tier as many rows
/// as its fullest column needs.
const CATEGORY_COUNT: usize = 7;
/// `ItemCategoryV1`'s codes, which are also the columns' order.
const SUPPORT_CATEGORY: usize = 6;
const CATALOG_HEAD_PREFIX: &str = "head";
const CATALOG_TIER_PREFIX: &str = "tier_row";
const CATALOG_BADGE_TEXT: &str = "badge.text";
/// Where the columns and rows fall when the exe's own pieces cannot be read
/// (`#contents` 1082 wide, the tier badges' 64 px column, 8 px apart).
const CATALOG_COLUMN_X: f32 = 72.0;
const CATALOG_COLUMN_PITCH: f32 = 145.0;
const CATALOG_ROW_GAP: f32 = 10.0;
const CATALOG_ROW_HEIGHT: f32 = 119.0;
/// The redesign layout's `#contents` y, and the room left under the last
/// row (see [`BOOTS_BOTTOM_PAD`] for why the one is added to the other).
const CATALOG_GRID_Y: f32 = 16.0;
const CATALOG_BOTTOM_MARGIN: f32 = 12.0;

/// The base game's items, in the six lines it files under the first six
/// headings: tier 1 to 5 of attack damage, attack speed, armor, magic
/// resistance, ability power and health. Mod items carry their category.
const BASE_LINES: [[&str; 5]; 6] = [
    ["iron_blade", "soldiers_longsword", "ruinous_blade", "conquerors_greatsword", "warlords_final_judgement"],
    ["dagger", "wind_dagger", "twin_stormblade", "thunderclaw", "storm_sovereign"],
    ["steel_armor", "gatekeepers_armor", "black_knights_heavy_plate", "eternal_iron_plate", "impregnable_fortress"],
    ["mystic_cloak", "night_hood", "dusk_raven", "souls_edge", "veil_of_annihilation"],
    ["arcane_crystal", "spirit_crystal", "staff_of_rapture", "angels_fang", "prophet_of_the_abyss"],
    ["vital_orb", "hardened_heart", "ring_of_reincarnation", "hourglass_of_eternity", "giants_horn_shard"],
];

/// Item id -> (tier, from 0, and category column).
type ItemPlaces = BTreeMap<String, (u32, usize)>;

/// A category as the item document may spell it: `ItemCategoryV1`'s code,
/// or its name in snake or camel case.
fn parse_category(value: &serde_json::Value) -> Option<usize> {
    if let Some(code) = value.as_u64() {
        return (code < CATEGORY_COUNT as u64).then_some(code as usize);
    }
    let name: String = value.as_str()?.chars().filter(|c| *c != '_').collect::<String>().to_lowercase();
    Some(match name.as_str() {
        "ad" | "attackdamage" | "attack" => 0,
        "attackspeed" => 1,
        "defense" | "defence" | "armor" => 2,
        "magicresistance" | "mr" => 3,
        "magic" | "ap" | "abilitypower" => 4,
        "hp" | "health" => 5,
        "support" => SUPPORT_CATEGORY,
        _ => return None,
    })
}

fn base_category(map_key: &str) -> Option<usize> {
    BASE_LINES.iter().position(|line| line.contains(&map_key))
}

/// Every item's tier and category from the game's item document. An item
/// without a category it can read goes under Support.
fn absorb_places(places: &mut ItemPlaces, document: &str) {
    let Ok(root) =
        serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(document.trim_start_matches('\u{feff}'))
    else {
        return;
    };
    let mut place = |id: &str, entry: &serde_json::Value, base: Option<usize>| {
        let Some(tier) = entry.get("tier").and_then(|tier| tier.as_u64()) else {
            return;
        };
        let category = base
            .or_else(|| entry.get("category").and_then(parse_category))
            .unwrap_or(SUPPORT_CATEGORY);
        places.insert(id.to_string(), (tier as u32, category));
    };
    for (map_key, entry) in &root {
        if map_key == "mod_items" {
            for entry in entry.as_array().into_iter().flatten() {
                let id = ["id", "key", "name"]
                    .iter()
                    .find_map(|field| entry.get(field).and_then(|value| value.as_str()));
                if let Some(id) = id {
                    place(id, entry, None);
                }
            }
        } else {
            place(setting_id(map_key, entry), entry, base_category(map_key));
        }
    }
}

/// Whether a node is on screen as far as it and its parents say: none of them
/// is hidden.
fn shown(ctx: &StableClient<'_>, path: &str) -> bool {
    path.match_indices('.')
        .map(|(end, _)| &path[..end])
        .chain([path])
        .all(|node| ctx.ui_visible(node) != Some(false))
}

/// Whether each of `starts` is known and past the one before it.
fn spread(starts: impl IntoIterator<Item = Option<f32>>) -> bool {
    let mut last = f32::NEG_INFINITY;
    starts.into_iter().all(|start| {
        let Some(start) = start.filter(|start| *start > last) else {
            return false;
        };
        last = start;
        true
    })
}

/// Whether the exe's placement of the catalog has reached the rects. Until a
/// layout pass has run on it, every piece is at the grid's corner at its
/// template's size; read then, every column came out as the first, and all
/// the items were stacked in it. The headings, side by side once placed, tell.
/// A grid without headings cannot be told, and is taken as it is.
fn catalog_placed(ctx: &StableClient<'_>, contents: &str) -> bool {
    let head = |col: usize| join(contents, &format!("{CATALOG_HEAD_PREFIX}{col}"));
    !ctx.ui_exists(&head(0))
        || spread((0..CATEGORY_COUNT).map(|col| {
            let (x, _, w, _) = ctx.ui_node_rect(&head(col))?;
            (w > 0.0).then_some(x)
        }))
}

/// The catalog as the exe laid it out, read once each time it builds the
/// grid, since the rest is moved afterwards. Positions are within `#contents`.
#[derive(Clone, Debug, Default, PartialEq)]
struct Catalog {
    /// The grid's child count it was read at.
    count: usize,
    columns: [f32; CATEGORY_COUNT],
    /// Each column's width: its heading's, which the exe sizes its own slots
    /// in that column to (one column is wider than the rest).
    widths: [f32; CATEGORY_COUNT],
    first_row: f32,
    row_gap: f32,
    row_height: f32,
    /// The tallest name strip, which goes with `row_height`.
    strip: Option<f32>,
    /// Each tier badge's node name, tier number (from 1) and y.
    tier_rows: Vec<(String, u32, f32)>,
    /// Each item slot's id and y, in the grid's order.
    slots: Vec<(String, f32)>,
}

/// A catalog read earlier this session. The exe builds the grid again every
/// time the screen opens, the same way each time, so the one read the first
/// time is used from then on: the items are placed as soon as the grid is
/// filled, instead of being seen in the exe's order until it has settled and
/// been measured.
#[derive(Clone, Debug)]
struct KnownCatalog {
    /// The grid it was read from: each place Item Info opens in has its own.
    contents: String,
    /// The game config's modified time (see [`style_stamp`]): another style or
    /// language lays the grid out differently.
    stamp: Option<std::time::SystemTime>,
    /// The names of everything in that grid (see [`catalog_pieces`]).
    pieces: BTreeSet<String>,
    catalog: Catalog,
}

/// What tells one catalog from another: its children's names, without the
/// padding, which is unnamed or the mod's own.
fn catalog_pieces(children: Vec<String>) -> BTreeSet<String> {
    children.into_iter().filter(|name| !name.is_empty() && !name.starts_with(PAD_PREFIX)).collect()
}

/// Frames a catalog is written out in full after it is placed or comes on
/// screen. The exe may still be placing its pieces then, and the rects that
/// would show it are a layout pass behind, so going by them let the exe's
/// order through for a frame.
const CATALOG_REWRITE_FRAMES: u32 = 6;
/// The longest the grid is hidden on opening while it is not yet filled the
/// way it was when its catalog was read. Past this it is not the same grid,
/// and is shown and read again.
const CATALOG_VEIL_FRAMES: u32 = 10;

/// Where everything goes, from [`catalog_layout`].
#[derive(Debug, Default, PartialEq)]
struct CatalogLayout {
    /// `(slot, x, y)`.
    slots: Vec<(String, f32, f32)>,
    /// `(badge node, Some(y) to show it there, None to hide it)`.
    badges: Vec<(String, Option<f32>)>,
    /// The grid's height, its bottom margin included.
    height: f32,
}

/// Reads the exe's catalog, or `None` when the grid is not one (no tier
/// badges: Classic, or not built yet).
fn read_catalog(ctx: &StableClient<'_>, contents: &str, count: usize, places: &ItemPlaces) -> Option<Catalog> {
    let (cx, cy, _, _) = ctx.ui_node_rect(contents)?;
    let children = ctx.ui_child_names(contents);
    let rect = |name: &str| ctx.ui_node_rect(&join(contents, name)).filter(|(_, _, w, h)| *w > 0.0 && *h > 0.0);

    let mut tier_rows = Vec::new();
    for name in children.iter().filter(|name| name.starts_with(CATALOG_TIER_PREFIX)) {
        let tier = ctx
            .ui_text(&join(&join(contents, name), CATALOG_BADGE_TEXT))
            .and_then(|text| text.trim().parse::<u32>().ok());
        if let (Some(tier), Some((_, y, _, _))) = (tier, rect(name)) {
            tier_rows.push((name.clone(), tier, y - cy));
        }
    }
    if tier_rows.is_empty() {
        return None;
    }
    tier_rows.sort_by(|a, b| a.2.total_cmp(&b.2));

    let mut columns = [0.0; CATEGORY_COUNT];
    let mut widths = [CATALOG_COLUMN_PITCH - GRID_SPACING; CATEGORY_COUNT];
    for col in 0..CATEGORY_COUNT {
        let head = rect(&format!("{CATALOG_HEAD_PREFIX}{col}"));
        columns[col] = head.map_or(CATALOG_COLUMN_X + CATALOG_COLUMN_PITCH * col as f32, |(x, _, _, _)| x - cx);
        if let Some((_, _, w, _)) = head {
            widths[col] = w;
        }
    }

    let mut slots = Vec::new();
    let mut slot_xs: Vec<f32> = Vec::new();
    let mut row_height: f32 = 0.0;
    let mut strip: Option<f32> = None;
    for name in &children {
        if name.is_empty() || name.starts_with(PAD_PREFIX) {
            continue;
        }
        let node = join(contents, name);
        if !places.contains_key(name) && !ctx.ui_exists(&join(&node, SLOT_ICON)) {
            continue;
        }
        // A repeated slot is one item: its path reaches the first copy only.
        if slots.iter().any(|(id, _)| id == name) {
            continue;
        }
        let Some((x, y, _, h)) = rect(name) else {
            continue;
        };
        slots.push((name.clone(), y - cy));
        if !slot_xs.iter().any(|seen| (seen - (x - cx)).abs() < 1.0) {
            slot_xs.push(x - cx);
        }
        row_height = row_height.max(h);
        if let Some((_, _, _, strip_h)) = ctx.ui_node_rect(&join(&node, SLOT_NAME_BG)) {
            strip = Some(strip.map_or(strip_h, |s: f32| s.max(strip_h)));
        }
    }
    // The exe's own slots stand exactly in the columns; the headings are a
    // little narrower than them. So the slots, when they fill all seven.
    if slot_xs.len() == CATEGORY_COUNT {
        slot_xs.sort_by(f32::total_cmp);
        columns.copy_from_slice(&slot_xs);
    }

    // The gap between two badges the exe stacked directly.
    let row_gap = tier_rows
        .windows(2)
        .filter_map(|pair| {
            let (_, _, top) = pair[0];
            let below = pair[1].2;
            rect(&pair[0].0).map(|(_, _, _, h)| below - (top + h))
        })
        .filter(|gap| *gap >= 0.0 && *gap < 40.0)
        .fold(None, |least: Option<f32>, gap| Some(least.map_or(gap, |l| l.min(gap))))
        .unwrap_or(CATALOG_ROW_GAP);

    Some(Catalog {
        count,
        columns,
        widths,
        first_row: tier_rows[0].2,
        row_gap,
        row_height: if row_height > 0.0 { row_height } else { CATALOG_ROW_HEIGHT },
        strip,
        tier_rows,
        slots,
    })
}

/// Places every slot under its category, tier by tier. A slot the item
/// document does not know keeps the tier the exe put it in, under Support.
fn catalog_layout(catalog: &Catalog, places: &ItemPlaces) -> CatalogLayout {
    // The tier the exe filed a slot under: the last badge at or above it.
    let exe_tier = |y: f32| {
        catalog
            .tier_rows
            .iter()
            .filter(|(_, _, row)| *row <= y + 0.5)
            .last()
            .map_or(0, |(_, tier, _)| tier.saturating_sub(1))
    };
    let mut tiers: BTreeMap<u32, [Vec<&str>; CATEGORY_COUNT]> = BTreeMap::new();
    for (id, y) in &catalog.slots {
        let (tier, category) = places.get(id).copied().unwrap_or((exe_tier(*y), SUPPORT_CATEGORY));
        tiers.entry(tier).or_default()[category.min(CATEGORY_COUNT - 1)].push(id);
    }

    let pitch = catalog.row_height + catalog.row_gap;
    let mut layout = CatalogLayout::default();
    let mut top = catalog.first_row;
    let mut shown = Vec::new();
    for (tier, columns) in &tiers {
        let rows = columns.iter().map(Vec::len).max().unwrap_or(0);
        if rows == 0 {
            continue;
        }
        for (col, ids) in columns.iter().enumerate() {
            for (row, id) in ids.iter().enumerate() {
                layout.slots.push((id.to_string(), catalog.columns[col], top + row as f32 * pitch));
            }
        }
        // One badge per tier, by its first row; the exe's others are hidden.
        if let Some((badge, _, _)) = catalog.tier_rows.iter().find(|(_, number, _)| *number == tier + 1) {
            shown.push(badge.clone());
            layout.badges.push((badge.clone(), Some(top)));
        }
        top += rows as f32 * pitch;
    }
    for (badge, _, _) in &catalog.tier_rows {
        if !shown.contains(badge) {
            layout.badges.push((badge.clone(), None));
        }
    }
    layout.height = (top - catalog.row_gap).max(catalog.first_row) + CATALOG_GRID_Y + CATALOG_BOTTOM_MARGIN;
    layout
}

/// Writes a layout to the grid. With `moved_only`, only the slots that are
/// not where the layout puts them, as when the exe has moved some back.
///
/// A slot also takes its new column's width: the exe sizes each slot for the
/// column it put it in, so a slot moved to another column kept the width of
/// the one it came from, and tiles in one column came out of varying widths.
/// The name strip and label keep the template's insets ([`NAME_BG_INSET`],
/// [`NAME_INSET`]).
fn apply_catalog(ctx: &mut StableClient<'_>, contents: &str, catalog: &Catalog, layout: &CatalogLayout, moved_only: bool) {
    let height = catalog.row_height;
    let origin = ctx.ui_node_rect(contents).map(|(cx, cy, _, _)| (cx, cy));
    for (id, x, y) in &layout.slots {
        let slot = join(contents, id);
        let width = catalog_column_width(catalog, *x);
        if moved_only {
            let placed = origin.zip(ctx.ui_node_rect(&slot)).is_some_and(|((cx, cy), (sx, sy, sw, _))| {
                (sx - cx - x).abs() <= 0.5 && (sy - cy - y).abs() <= 0.5 && width.is_none_or(|w| (sw - w).abs() <= 0.5)
            });
            if placed {
                continue;
            }
        }
        let size = |width: Option<f32>, height: Option<f32>| {
            let width = width.map(|w| format!("width: {w}px;")).unwrap_or_default();
            let height = height.map(|h| format!("height: {h}px;")).unwrap_or_default();
            format!("{width} {height}")
        };
        ctx.ui_set_properties(&slot, &format!("x: {x}px; y: {y}px; {}", size(width, Some(height))));
        if width.is_some() || catalog.strip.is_some() {
            for (label, inset) in [(SLOT_NAME_BG, NAME_BG_INSET), (SLOT_NAME, NAME_INSET)] {
                ctx.ui_set_properties(&join(&slot, label), &size(width.map(|w| w - inset), catalog.strip));
            }
        }
    }
    for (badge, y) in &layout.badges {
        let node = join(contents, badge);
        match y {
            Some(y) => ctx.ui_set_properties(&node, &format!("y: {y}px; visible: true;")),
            None => ctx.ui_set_properties(&node, "visible: false;"),
        };
    }
    ctx.ui_set_properties(contents, &format!("height: {}px;", layout.height));
}

/// Written once a session: what the catalog was read as, and the grid's other
/// pieces (bands, headings), for checking the placement against the exe's.
/// Temporary, while the redesign support is new.
const CATALOG_DUMP: &str = "item_scroller_catalog.txt";
static CATALOG_DUMPED: AtomicBool = AtomicBool::new(false);

fn dump_catalog(ctx: &StableClient<'_>, contents: &str, catalog: &Catalog) {
    if CATALOG_DUMPED.swap(true, Ordering::Relaxed) {
        return;
    }
    let Some((cx, cy, _, _)) = ctx.ui_node_rect(contents) else {
        return;
    };
    let mut body = format!(
        "item_scroller_tfm2 {}: {contents}\ncolumns {:?}\nfirst_row {} row_gap {} row_height {} strip {:?}\ntier_rows {:?}\nslots {}\n\nother children:\n",
        env!("CARGO_PKG_VERSION"),
        catalog.columns,
        catalog.first_row,
        catalog.row_gap,
        catalog.row_height,
        catalog.strip,
        catalog.tier_rows,
        catalog.slots.len(),
    );
    for name in ctx.ui_child_names(contents) {
        if catalog.slots.iter().any(|(id, _)| *id == name) {
            continue;
        }
        let node = join(contents, &name);
        let rect = ctx.ui_node_rect(&node).map(|(x, y, w, h)| format!("{},{} {}x{}", x - cx, y - cy, w, h));
        let runner = ctx.ui_runner_name(&node).unwrap_or_default();
        body.push_str(&format!("  {name:?}:{runner} {} visible={:?}\n", rect.unwrap_or_default(), ctx.ui_visible(&node)));
    }
    body.push_str("\nslots (id, exe y):\n");
    for (id, y) in &catalog.slots {
        body.push_str(&format!("  {id} {y}\n"));
    }
    if let Ok(cwd) = std::env::current_dir() {
        let _ = std::fs::write(cwd.join(CATALOG_DUMP), body);
    }
}

/// The width of the catalog column at `x`, as [`catalog_layout`] placed it.
fn catalog_column_width(catalog: &Catalog, x: f32) -> Option<f32> {
    let col = catalog.columns.iter().position(|column| (column - x).abs() < 0.5)?;
    Some(catalog.widths[col]).filter(|width| *width > 0.0)
}

/// Whether the exe has moved the catalog back since it was placed: checks a
/// few of the placed slots, the first and last among them.
fn catalog_moved(ctx: &StableClient<'_>, contents: &str, layout: &CatalogLayout) -> bool {
    let Some((cx, cy, _, _)) = ctx.ui_node_rect(contents) else {
        return false;
    };
    [layout.slots.first(), layout.slots.get(layout.slots.len() / 2), layout.slots.last()]
        .into_iter()
        .flatten()
        .any(|(id, x, y)| {
            ctx.ui_node_rect(&join(contents, id))
                .is_some_and(|(sx, sy, _, _)| (sx - cx - x).abs() > 0.5 || (sy - cy - y).abs() > 0.5)
        })
}

// --- the builds sections --------------------------------------------------

/// The card's "Builds From" and "Builds Into" sections, under the screen's
/// `data` node, and the list inside each.
const SUB_SECTION: &str = "item_detail.sub_items_section";
const UPPER_SECTION: &str = "item_detail.upper_items_section";
const SECTION_SLOTS: &str = "slots";
/// Where "Builds From" sits on the card, whatever the description's length:
/// below the 300 px the layout gives the description, from y 100.
const SUB_Y: u32 = 410;
/// A section's title above its list (the layout's `slots` y), one
/// `related_item_slot` row and the gap between rows (the list's `spacing_y`).
const SECTION_HEADER: u32 = 27;
const RELATED_ROW: u32 = 40;
const RELATED_SPACING: u32 = 8;
/// Between the end of "Builds From" and the "Builds Into" title.
const SECTION_GAP: u32 = 16;
/// The builds-into list's height in the layout (seven rows), the card's
/// height, and the room the list keeps above the card's bottom edge.
const INTO_HEIGHT: u32 = 328;
const CARD_HEIGHT: u32 = 916;
const CARD_BOTTOM_PAD: u32 = 20;
/// The list never shrinks below one row, even when it has to run past the
/// card's edge to keep it.
const INTO_MIN_HEIGHT: u32 = RELATED_ROW;

/// Where "Builds Into" sits: right under "Builds From" and its `rows`, or
/// in its place when there are none.
fn builds_into_y(rows: usize) -> u32 {
    if rows == 0 {
        return SUB_Y;
    }
    let rows = rows as u32;
    SUB_Y + SECTION_HEADER + rows * RELATED_ROW + (rows - 1) * RELATED_SPACING + SECTION_GAP
}

/// The builds-into list's height when its section sits at `y`: the layout's,
/// or less when that would run past the card's bottom edge, which would leave
/// the list's last rows where no scrolling reaches them.
fn builds_into_height(y: u32) -> u32 {
    let room = CARD_HEIGHT.saturating_sub(CARD_BOTTOM_PAD + y + SECTION_HEADER);
    room.clamp(INTO_MIN_HEIGHT, INTO_HEIGHT)
}

/// Puts the card's builds sections back at fixed places on the Classic style.
/// Game 0.8.0 moves them to follow the description, so they jumped about from
/// item to item. The exe sets their `y` when it fills the card, so this
/// writes it back every frame; the list's height only changes with the rows
/// above it.
fn pin_sections(state: &mut State, ctx: &mut StableClient<'_>, host: &str) {
    let sub = join(host, SUB_SECTION);
    let upper = join(host, UPPER_SECTION);
    if !ctx.ui_exists(&sub) || !ctx.ui_exists(&upper) {
        return;
    }
    let rows = match ctx.ui_visible(&sub) {
        Some(true) => ctx.ui_child_count(&join(&sub, SECTION_SLOTS)).unwrap_or(0),
        _ => 0,
    };
    let y = builds_into_y(rows);
    ctx.ui_set_properties(&sub, &format!("y: {SUB_Y}px;"));
    ctx.ui_set_properties(&upper, &format!("y: {y}px;"));
    let height = builds_into_height(y);
    if state.into_height != Some(height) {
        let list = join(&upper, SECTION_SLOTS);
        if ctx.ui_set_properties(&list, &format!("height: {height}px;")) {
            state.into_height = Some(height);
        }
    }
}

// --- the Boots section ----------------------------------------------------

/// How much narrower than its slot a slot's name strip and label are. The
/// slot itself is as wide as its column (see [`column_width`]).
const NAME_BG_INSET: f32 = 2.0;
const NAME_INSET: f32 = 5.0;
/// A tier header is told from a slot by this child, as the exe tells them.
const HEADER_TEXT: &str = "text";
/// Game 0.8.0's Classic grid is seven columns. Its sizing pass
/// (`item_info_ui.rs`, around line 320) walks the grid's children, treats
/// every child without a `text` child as a cell, and sizes them seven at a
/// time; a cell count that is not a whole number of rows panics the game
/// ("range end index 371 out of range for slice of length 369"). The exe pads
/// every tier with empty cells to whole rows, and so does the rebuilt grid.
const GRID_COLUMNS: usize = 7;
/// Padding cells the rebuilt grid adds, named so they can be told apart.
const PAD_PREFIX: &str = "pad_";
/// Frames the grid's child count must hold still before it is rebuilt, so a
/// grid the exe is still filling is never taken apart half made.
const SETTLE_FRAMES: u32 = 3;
/// The longest the grid stays hidden while the Boots regroup is pending. It
/// is shown when the regroup is done or found to have nothing to do; this is
/// only a backstop, so a grid that never settles is not hidden for good.
const VEIL_MAX_FRAMES: u32 = 60;

/// One section of the grid as the exe built it: a header, and the items under
/// it as `(id, name text)`.
#[derive(Clone, Default)]
struct GridSection {
    header: Option<(String, String)>,
    slots: Vec<(String, String)>,
}

/// Escapes text for a `.ui` string literal.
fn ui_string(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

/// One rebuilt item slot: the exe's `item_info_component/item_slot` template,
/// named by the item id the way the exe names its own, with the icon and name
/// the exe gave it.
fn slot_source(id: &str, name: &str, icon: &str, width: f32) -> String {
    let name_bg = width - NAME_BG_INSET;
    let label = width - NAME_INSET;
    let name = ui_string(name);
    let icon = ui_string(icon);
    format!(
        "{id}:color_icon_button {{ @\"asset/base/style/main#tertiary_button\"; \
           width: {width}px; height: 124px; rounding: 12; \
           #{SLOT_ICON}:image {{ width: 64px; height: 64px; anchor_x: 0.5; pivot_x: 0.5; \
             y: 10px; ignore_event: true; source: \"{ICON_SHEET}\"; rect_tag: \"{icon}\"; }} \
           #{SLOT_NAME_BG}:color {{ width: {name_bg}px; height: 41px; anchor_x: 0.5; pivot_x: 0.5; \
             anchor_y: 1; pivot_y: 1; y: -1px; color: #0f1016ff; \
             rounding: Individual {{ top_left: 0; top_right: 0; bottom_left: 12; \
               bottom_right: 12; }} ignore_event: true; }} \
           #{SLOT_NAME}:label {{ @\"asset/base/style/main#label\"; width: {label}px; height: 41px; \
             anchor_x: 0.5; pivot_x: 0.5; anchor_y: 1; pivot_y: 1; \
             align_x: Center; align_y: Center; size: 14; \
             text: \"{name}\"; }} }}"
    )
}

/// The name text a slot is spawned with when the exe's own could not be read.
fn item_name_ref(id: &str) -> String {
    format!("{ITEM_NAME_PREFIX}{id}{ITEM_NAME_SUFFIX}")
}

/// A tier header: the exe's `item_info_component/tier_header`.
fn header_source(name: &str, text: &str) -> String {
    let text = ui_string(text);
    format!(
        "{name}:empty {{ width: 1010px; height: 32px; \
           #{HEADER_TEXT}:label {{ @\"asset/base/style/main#label\"; width: 100%; height: 32px; \
             size: 16; color: #e8e8e8ff; align_y: Center; text: \"{text}\"; }} }}"
    )
}

/// An empty cell, as the exe pads a tier's last row with.
fn pad_source(index: usize, width: f32) -> String {
    format!("{PAD_PREFIX}{index}:empty {{ width: {width}px; height: 124px; ignore_event: true; }}")
}

/// The grid's width in the layout (`#contents`) and the gap between its
/// columns (its Table's `spacing_x`).
const GRID_WIDTH: f32 = 1002.0;
const GRID_SPACING: f32 = 8.0;

/// The width of the grid's column `col`. The exe widens its own cells from
/// the template's 117 px to fill seven columns, but not cells spawned after
/// it built the grid: at 117 px eight fit in a row, so a tier's padding
/// spilled onto a row of its own and left a gap. The columns share the room
/// in whole pixels (136 or 137), as the exe's do.
fn column_width(col: usize) -> f32 {
    let room = GRID_WIDTH - GRID_SPACING * (GRID_COLUMNS - 1) as f32;
    let edge = |n: usize| (room * n as f32 / GRID_COLUMNS as f32).round();
    edge(col % GRID_COLUMNS + 1) - edge(col % GRID_COLUMNS)
}

/// How many empty cells round `cells` up to whole rows.
fn padding_for(cells: usize) -> usize {
    (GRID_COLUMNS - cells % GRID_COLUMNS) % GRID_COLUMNS
}

/// Hidden cells that keep a grid built by another UI style a whole number of
/// rows. The override serves every style from one layout, so switching from
/// Light or Dark back to Classic keeps the screen and runs the Classic sizing
/// pass over the redesign's grid: its `band`, `tier_rowN`s and slots all count
/// as cells there, unpadded, and the game panicked ("range end index 371 out
/// of range for slice of length 369"). They start with [`PAD_PREFIX`], so the
/// Boots rebuild takes them down with its own padding.
const GUARD_PREFIX: &str = "pad_guard_";

/// The grid's cells as game 0.8.0's Classic sizing pass counts them: every
/// child without a `text` child. Unnamed children are the exe's padding.
fn grid_cells(ctx: &StableClient<'_>, contents: &str, children: &[String]) -> usize {
    children
        .iter()
        .filter(|name| name.is_empty() || !ctx.ui_exists(&join(&join(contents, name), HEADER_TEXT)))
        .count()
}

fn guard_source(index: usize) -> String {
    format!("{GUARD_PREFIX}{index}:empty {{ width: 0px; height: 0px; visible: false; ignore_event: true; }}")
}

/// Pads the grid with guard cells to whole rows (see [`GUARD_PREFIX`]). Only
/// for the styles other than Classic: on Classic the exe and the Boots rebuild
/// keep the grid whole themselves, and a guard there would throw it off.
/// Checked whenever the child count changes; returns whether it added any.
fn guard_grid(state: &mut State, ctx: &mut StableClient<'_>, contents: &str, count: usize) -> bool {
    if state.guarded == Some(count) {
        return false;
    }
    let children = ctx.ui_child_names(contents);
    let missing = padding_for(grid_cells(ctx, contents, &children));
    for _ in 0..missing {
        ctx.ui_spawn_source(contents, &guard_source(state.guards));
        state.guards += 1;
    }
    state.guarded = Some(ctx.ui_child_count(contents).unwrap_or(0));
    missing > 0
}

/// The names that more than one item slot in the grid goes by, each with how
/// many extra there are. Game 0.8.0 spawns a slot per base item and another
/// per mod item, and `riot_items_tfm2` registers its versions of the base
/// items under the base keys (`ironsword` ...), so each of those came twice.
/// A path only reaches the first node of a name, so the second copy could be
/// neither placed, filtered nor hidden.
fn duplicate_slots(ctx: &StableClient<'_>, contents: &str, children: &[String]) -> Vec<(String, usize)> {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for name in children.iter().filter(|name| !name.is_empty()) {
        *counts.entry(name).or_default() += 1;
    }
    counts
        .into_iter()
        .filter(|(name, n)| *n > 1 && ctx.ui_exists(&join(&join(contents, name), SLOT_ICON)))
        .map(|(name, n)| (name.to_string(), n - 1))
        .collect()
}

/// Takes the extra copies of a repeated item slot out of the grid, so one
/// slot is left per item (see [`duplicate_slots`]). Only on the styles other
/// than Classic, which place every piece themselves; on Classic, taking cells
/// out would break the sizing pass's whole rows (see [`GRID_COLUMNS`]), and
/// the Boots rebuild leaves the copies out instead ([`read_grid`]). Checked
/// whenever the child count changes; returns whether it took any out.
fn drop_duplicate_slots(state: &mut State, ctx: &mut StableClient<'_>, contents: &str, count: usize) -> bool {
    if state.deduped == Some(count) {
        return false;
    }
    let children = ctx.ui_child_names(contents);
    let mut dropped = false;
    for (name, extra) in duplicate_slots(ctx, contents, &children) {
        let node = join(contents, &name);
        for _ in 0..extra {
            dropped |= ctx.ui_remove_node(&node);
        }
    }
    state.deduped = Some(ctx.ui_child_count(contents).unwrap_or(0));
    dropped
}

/// Reads the grid's sections in order, or `None` when it holds anything this
/// does not know, which is then left alone. An item slot that comes twice is
/// read once, the first time (see [`duplicate_slots`]).
fn read_grid(ctx: &StableClient<'_>, contents: &str, children: &[String]) -> Option<Vec<GridSection>> {
    let mut sections: Vec<GridSection> = Vec::new();
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for name in children {
        // The exe's padding is unnamed; the rebuilt grid has its own, and so
        // does the guard. All of it is made again for the rebuilt grid.
        if name.is_empty() || name.starts_with(PAD_PREFIX) {
            continue;
        }
        let node = join(contents, name);
        let text = join(&node, HEADER_TEXT);
        if ctx.ui_exists(&text) {
            let text = ctx.ui_text(&text).unwrap_or_default();
            sections.push(GridSection { header: Some((name.clone(), text)), slots: Vec::new() });
        } else if ctx.ui_exists(&join(&node, SLOT_ICON)) {
            if !seen.insert(name) {
                continue;
            }
            let label = ctx
                .ui_text(&join(&node, SLOT_NAME))
                .filter(|label| !label.is_empty())
                .unwrap_or_else(|| item_name_ref(name));
            if sections.is_empty() {
                sections.push(GridSection { header: None, slots: Vec::new() });
            }
            sections.last_mut()?.slots.push((name.clone(), label));
        } else {
            return None;
        }
    }
    Some(sections)
}

/// Moves every boots slot in the grid into a Boots section after the last tier.
/// Returns the grid's sections as the exe built them when it changed the grid,
/// which it does not when no boots are in it (the pack is not installed), the
/// grid has not been populated yet, or it holds a child this does not
/// recognise.
///
/// The stable API can only append, so the grid is taken down and built again
/// in order, each tier padded to whole rows (see [`GRID_COLUMNS`]). The exe
/// finds its slots by name, which the rebuilt ones keep, and sizes them to
/// their columns itself.
fn regroup_boots(ctx: &mut StableClient<'_>, contents: &str, icons: &BTreeMap<String, String>) -> Option<Vec<GridSection>> {
    let children = ctx.ui_child_names(contents);
    if children.iter().any(|name| name == BOOTS_HEADER) {
        return None;
    }
    if !BOOTS.iter().any(|id| children.iter().any(|name| name == id)) {
        return None;
    }
    let sections = read_grid(ctx, contents, &children)?;
    clear_grid(ctx, contents, &children);
    spawn_grid(ctx, contents, &sections, icons, true);
    Some(sections)
}

/// Takes every child out of the grid.
fn clear_grid(ctx: &mut StableClient<'_>, contents: &str, children: &[String]) {
    for name in children.iter().filter(|name| !name.is_empty()) {
        ctx.ui_remove_node(&join(contents, name));
    }
    drop_spacers(ctx, contents, children.len());
}

/// Fills the emptied grid with `sections` in order, each padded to whole rows.
/// With `boots`, `riot_items_tfm2`'s boots are left out of their sections and
/// put in a Boots section after the last one.
///
/// Only cells that actually spawned are counted, and the grid is topped up at
/// the end, so a spawn that fails can never leave the cell count off a whole
/// number of rows, which would panic the exe's sizing pass (see
/// [`GRID_COLUMNS`]).
fn spawn_grid(
    ctx: &mut StableClient<'_>,
    contents: &str,
    sections: &[GridSection],
    icons: &BTreeMap<String, String>,
    boots: bool,
) {
    let icon = |id: &str| icons.get(id).cloned().unwrap_or_else(|| id.to_string());
    let moved = |id: &str| boots && BOOTS.contains(&id);
    let mut pads = 0;
    let mut total = 0;
    // Every section starts a row, so a cell's column is its place in it.
    let mut pad = |ctx: &mut StableClient<'_>, cells: usize, total: &mut usize| {
        for col in cells..cells + padding_for(cells) {
            if ctx.ui_spawn_source(contents, &pad_source(pads, column_width(col))) {
                *total += 1;
            }
            pads += 1;
        }
    };
    let slot = |ctx: &mut StableClient<'_>, id: &str, name: &str, cells: &mut usize| {
        if ctx.ui_spawn_source(contents, &slot_source(id, name, &icon(id), column_width(*cells))) {
            *cells += 1;
        }
    };
    for section in sections {
        if let Some((name, text)) = &section.header {
            ctx.ui_spawn_source(contents, &header_source(name, text));
        }
        let mut cells = 0;
        for (id, name) in section.slots.iter().filter(|(id, _)| !moved(id)) {
            slot(ctx, id, name, &mut cells);
        }
        total += cells;
        pad(ctx, cells, &mut total);
    }
    let boots: Vec<&(String, String)> = BOOTS
        .iter()
        .filter(|_| boots)
        .filter_map(|id| sections.iter().flat_map(|section| &section.slots).find(|(slot, _)| slot == id))
        .collect();
    if !boots.is_empty() {
        ctx.ui_spawn_source(contents, &header_source(BOOTS_HEADER, BOOTS_HEADER_TEXT));
        let mut cells = 0;
        for (id, name) in boots {
            slot(ctx, id, name, &mut cells);
        }
        total += cells;
        pad(ctx, cells, &mut total);
    }
    // Only short if a pad itself failed to spawn; a few more tries.
    for _ in 0..GRID_COLUMNS {
        if total % GRID_COLUMNS == 0 {
            break;
        }
        pad(ctx, total % GRID_COLUMNS, &mut total);
    }
}

/// The exe's Classic tier header for `tier` (from 0): it looks them up as
/// `data.item_list.contents.tier_<n>_header`, `n` from 1, and labels them
/// `tier_header.<n>`.
fn tier_header(tier: u32) -> (String, String) {
    let n = tier + 1;
    (format!("tier_{n}_header"), format!("{ITEM_NAME_PREFIX}tier_header.{n}"))
}

/// Whether `name` is one of the redesign's own grid pieces: its band,
/// corner, captions, column headings or tier badges. Classic's grid has none.
fn redesign_piece(name: &str) -> bool {
    let numbered = |prefix: &str| {
        name.strip_prefix(prefix)
            .is_some_and(|n| !n.is_empty() && n.len() <= 3 && n.bytes().all(|b| b.is_ascii_digit()))
    };
    matches!(name, "band" | "corner") || numbered("cap") || numbered(CATALOG_HEAD_PREFIX) || numbered(CATALOG_TIER_PREFIX)
}

/// Rebuilds a grid the redesign built into Classic's: tier headers, the items
/// under their tier, and the Boots section with `boots`. Switching the style
/// back to Classic keeps the screen and the grid the redesign built, which
/// Classic cannot lay out. Items go in the order of `classic`, the exe's own
/// Classic grid when one was read this session, and otherwise in the
/// redesign's order under the tier the item document gives them. Returns
/// whether it rebuilt the grid, which it does only for a redesign grid.
fn classicize_grid(
    ctx: &mut StableClient<'_>,
    contents: &str,
    places: &ItemPlaces,
    classic: &[GridSection],
    icons: &BTreeMap<String, String>,
    boots: bool,
) -> bool {
    let children = ctx.ui_child_names(contents);
    if !children.iter().any(|name| redesign_piece(name)) {
        return false;
    }
    let slots: Vec<(String, String)> = children
        .iter()
        .filter(|name| !name.is_empty() && !name.starts_with(PAD_PREFIX) && !redesign_piece(name))
        .filter(|name| ctx.ui_exists(&join(&join(contents, name), SLOT_ICON)))
        .map(|name| {
            let label = ctx
                .ui_text(&join(&join(contents, name), SLOT_NAME))
                .filter(|label| !label.is_empty())
                .unwrap_or_else(|| item_name_ref(name));
            (name.clone(), label)
        })
        .collect();
    if slots.is_empty() {
        return false;
    }

    // Where the Classic grid put each item: its section, and its place in it.
    let known: BTreeMap<&str, (usize, usize)> = classic
        .iter()
        .enumerate()
        .flat_map(|(s, section)| section.slots.iter().enumerate().map(move |(i, (id, _))| (id.as_str(), (s, i))))
        .collect();
    // Sections sort by their place in the Classic grid, then by tier, and a
    // section without a header (an item with no known tier) goes last.
    let mut sections: Vec<(usize, GridSection)> = Vec::new();
    for (id, label) in slots {
        let (key, header) = match known.get(id.as_str()) {
            Some(&(s, _)) => (s, classic[s].header.clone()),
            None => match places.get(&id) {
                Some(&(tier, _)) => (classic.len() + tier as usize, Some(tier_header(tier))),
                None => (usize::MAX, None),
            },
        };
        let name = header.as_ref().map(|(name, _)| name.clone());
        let at = match sections
            .iter()
            .position(|(_, section)| section.header.as_ref().map(|(n, _)| n.clone()) == name)
        {
            Some(at) => at,
            None => {
                sections.push((key, GridSection { header, slots: Vec::new() }));
                sections.len() - 1
            }
        };
        sections[at].1.slots.push((id, label));
    }
    sections.sort_by_key(|(key, _)| *key);
    let mut sections: Vec<GridSection> = sections.into_iter().map(|(_, section)| section).collect();
    for section in &mut sections {
        // Stable, so items the Classic grid never had keep the redesign's
        // order after the ones it had.
        section.slots.sort_by_key(|(id, _)| known.get(id.as_str()).map_or(usize::MAX, |&(_, i)| i));
    }

    clear_grid(ctx, contents, &children);
    spawn_grid(ctx, contents, &sections, icons, boots);
    true
}

/// Removes the exe's padding: the unnamed, empty cells it fills each tier's
/// last row with. An unnamed child can only be reached as `contents` plus an
/// empty segment, so each removal first proves that path names a childless
/// `empty` node, and never the grid itself.
fn drop_spacers(ctx: &mut StableClient<'_>, contents: &str, at_most: usize) {
    let spacer = format!("{contents}.");
    for _ in 0..at_most {
        let is_spacer = ctx.ui_exists(&spacer)
            && ctx.ui_child_count(&spacer) == Some(0)
            && ctx.ui_runner_name(&spacer).as_deref() == Some("empty");
        if !is_spacer || !ctx.ui_remove_node(&spacer) {
            return;
        }
    }
}

/// Fits the grid's height to the Boots section, its last row. The exe sizes
/// the grid for what it put in, so the rebuilt slots past its end could not be
/// scrolled to on game 0.8.0. Rects come from the last layout pass, and one
/// taken while the exe is still sizing the slots can be far off, so this runs
/// every frame the screen is up and corrects the height both ways: a grid
/// left too tall scrolled far past its last row.
fn fit_boots_section(ctx: &mut StableClient<'_>, contents: &str) {
    let Some(last) = BOOTS.iter().rev().map(|id| join(contents, id)).find(|slot| ctx.ui_exists(slot)) else {
        return;
    };
    let (Some((_, top, _, height)), Some((_, y, _, h))) = (ctx.ui_node_rect(contents), ctx.ui_node_rect(&last)) else {
        return;
    };
    let needed = (y + h - top).ceil() + BOOTS_BOTTOM_PAD;
    if h >= 1.0 && y >= top && (needed - height).abs() > 0.5 {
        ctx.ui_set_properties(contents, &format!("height: {needed}px;"));
    }
}

/// Room left under the Boots section's last row when scrolled to the end: the
/// same margin as above the first row. The list scrolls by the grid's height
/// alone, not counting the grid's own offset (`#contents` y), so that much is
/// added on top or the margin is lost under the list's bottom edge.
const GRID_Y: f32 = 12.0;
const BOOTS_BOTTOM_MARGIN: f32 = 12.0;
const BOOTS_BOTTOM_PAD: f32 = GRID_Y + BOOTS_BOTTOM_MARGIN;

// --- the total price ------------------------------------------------------

/// What is known of one item's place in the build paths. A price a source
/// gives replaces the one read before; the items it is upgraded into add up
/// across sources, since no one source has them all.
#[derive(Default)]
struct PathEntry {
    price: Option<u32>,
    next: Vec<String>,
}

type PathEntries = BTreeMap<String, PathEntry>;

/// item id -> its own price and the items it can be built from, any one of
/// them. Made by [`link`].
type Paths = BTreeMap<String, (u32, Vec<String>)>;

/// An item's name, in any language read -> its id.
type ItemNames = BTreeMap<String, String>;

/// One item's `price` and `next_tier`, from any copy of the item settings or a
/// mod's merge over them.
fn absorb_path_entry(entries: &mut PathEntries, id: &str, entry: &serde_json::Value) {
    let known = entries.entry(id.to_string()).or_default();
    if let Some(price) = entry.get("price").and_then(|price| price.as_f64()) {
        known.price = Some(price.max(0.0).round() as u32);
    }
    let next = entry.get("next_tier").and_then(|next| next.as_array());
    for next in next.into_iter().flatten().filter_map(|next| next.as_str()) {
        if !known.next.iter().any(|known| known == next) {
            known.next.push(next.to_string());
        }
    }
}

/// Turns every item's `next_tier` round, into what each item is built from:
/// every item whose `next_tier` names it. A link to or from an item with no
/// price, such as one from a mod that is not installed, leads nowhere and is
/// dropped.
fn link(entries: &PathEntries) -> Paths {
    let mut paths: Paths = entries
        .iter()
        .filter_map(|(id, entry)| Some((id.clone(), (entry.price?, Vec::new()))))
        .collect();
    let links = entries
        .iter()
        .flat_map(|(id, entry)| entry.next.iter().map(move |next| (id, next)));
    for (from, into) in links {
        if !paths.contains_key(from) {
            continue;
        }
        if let Some((_, sources)) = paths.get_mut(into) {
            if !sources.contains(from) {
                sources.push(from.clone());
            }
        }
    }
    paths
}

/// The least and the most an item costs from nothing: its own price, plus the
/// cheapest and the dearest way up to any item it is built from. Followed for
/// at most `steps` items, which is what ends a path that runs in a circle.
fn total_price(paths: &Paths, id: &str, steps: usize) -> Option<(u32, u32)> {
    let (price, sources) = paths.get(id)?;
    let below = if steps > 1 {
        sources
            .iter()
            .filter_map(|source| total_price(paths, source, steps - 1))
            .reduce(|(low, high), (other_low, other_high)| {
                (low.min(other_low), high.max(other_high))
            })
    } else {
        None
    };
    let (low, high) = below.unwrap_or((0, 0));
    Some((price + low, price + high))
}

/// A total as the card shows it: one number, or a range when the ways up cost
/// different amounts.
fn price_text((low, high): (u32, u32)) -> String {
    if low == high {
        low.to_string()
    } else {
        format!("{low} - {high}")
    }
}

/// Every slot's name in the grid, by the item id the slot is named after. The
/// exe fills those labels the way it fills the card's, in the player's
/// language, so whatever the card says is in here. Nothing else knows the game
/// items' names outside English: `i18n` only ever answers in English.
///
/// Read before [`regroup_boots`] replaces the exe's boots slots, whose rebuilt
/// labels hold only a reference. Names are added, never cleared, so a name
/// read from the exe's slot outlives that slot.
fn index_grid_names(ctx: &StableClient<'_>, contents: &str, names: &mut ItemNames) {
    for id in ctx.ui_child_names(contents) {
        let Some(name) = ctx.ui_text(&join(&join(contents, &id), SLOT_NAME)) else {
            continue;
        };
        let name = name.trim();
        if !name.is_empty() {
            names.insert(name.to_string(), id);
        }
    }
}

/// The item a name label shows: by the reference it was handed for the game
/// to resolve, or by the name that reference resolved to.
fn item_named<'a>(paths: &'a Paths, names: &'a ItemNames, label: &str) -> Option<&'a str> {
    let reference = label
        .strip_prefix(ITEM_NAME_PREFIX)
        .and_then(|path| path.strip_suffix(ITEM_NAME_SUFFIX));
    match reference {
        Some(id) => paths.get_key_value(id).map(|(id, _)| id.as_str()),
        None => names.get(label.trim()).map(String::as_str),
    }
}

/// What the card's price label was last set to, and for which item.
struct PriceShown {
    /// The name label at the time.
    name: String,
    /// The exe's own price text for that item.
    game: String,
    /// What the label was set to.
    shown: String,
}

/// Puts the total price on the card in place of the step price the exe
/// writes, whenever the label stops saying what was last put there - which
/// covers the exe filling it once per item or every frame. An item that
/// cannot be named or priced keeps the exe's text.
fn show_total(state: &mut State, ctx: &mut StableClient<'_>, host: &str) {
    let label = join(host, DETAIL_PRICE);
    let Some(text) = ctx.ui_text(&label) else {
        return;
    };
    let name = ctx.ui_text(&join(host, DETAIL_NAME)).unwrap_or_default();
    let game = match &state.price {
        Some(last) if last.shown == text => {
            if last.name == name {
                return;
            }
            // The card moved on to another item but the exe left the label
            // as it was, so that item's price is the one the exe last wrote.
            last.game.clone()
        }
        _ => text.clone(),
    };
    let shown = item_named(&state.paths, &state.names, &name)
        .and_then(|id| total_price(&state.paths, id, MAX_STEPS))
        .map_or_else(|| game.clone(), price_text);
    if shown != text {
        ctx.ui_set_text(&label, &shown);
    }
    state.price = Some(PriceShown { name, game, shown });
}

// --- the server's item settings -------------------------------------------

/// The management server's item settings, as last read. The server runs in
/// the client's process, so the two halves of this mod share it.
static SERVER_ITEMS: Mutex<Option<String>> = Mutex::new(None);
/// How many times [`SERVER_ITEMS`] has been read, for the client to notice a
/// new one by.
static SERVER_ITEMS_READ: AtomicUsize = AtomicUsize::new(0);
/// Whether the running server's settings have been read yet.
static SERVER_READ: AtomicBool = AtomicBool::new(false);

/// Reads the server's item settings into [`SERVER_ITEMS`]. A server that has
/// not loaded them yet answers with nothing, or with items that all cost 0,
/// and that read does not count.
fn read_server_items(ctx: &StableServerCtx<'_>) {
    let Some(document) = ctx.setting_get_json(SettingTargetV1::ItemSetting, "") else {
        return;
    };
    let mut priced = false;
    each_setting_item(&document, |_, entry| {
        priced |= entry
            .get("price")
            .and_then(|price| price.as_f64())
            .is_some_and(|price| price > 0.0);
    });
    if !priced {
        return;
    }
    SERVER_READ.store(true, Ordering::Relaxed);
    let Ok(mut items) = SERVER_ITEMS.lock() else {
        return;
    };
    if items.as_deref() != Some(document.as_str()) {
        *items = Some(document);
        SERVER_ITEMS_READ.fetch_add(1, Ordering::Relaxed);
    }
}

/// Reads the server's item settings: as each save starts its server, at every
/// management tick until that has worked, and whenever Item Info opens
/// ([`SERVER_COMMAND`]). The ticks only run while the calendar moves, so a
/// save just loaded would otherwise have none until the player proceeds; and
/// another mod can still be rewriting them when the server starts - the Riot
/// pack clears an old save's stale recipe links then - so the copy read as
/// Item Info opens is the one that counts.
struct ServerItems;

impl StableServerExtension for ServerItems {
    fn on_server_start(&self, ctx: &mut StableServerCtx<'_>) {
        SERVER_READ.store(false, Ordering::Relaxed);
        read_server_items(ctx);
    }

    fn before_management_tick(&self, ctx: &mut StableServerCtx<'_>) {
        if !SERVER_READ.load(Ordering::Relaxed) {
            read_server_items(ctx);
        }
    }

    fn handle_command(
        &self,
        ctx: &mut StableServerCtx<'_>,
        command: &StableCommand<'_>,
    ) -> CommandResultV1 {
        if command.command != SERVER_COMMAND {
            return CommandResultV1::Pass;
        }
        read_server_items(ctx);
        CommandResultV1::Handled
    }
}

// --- extension ------------------------------------------------------------

#[derive(Default)]
struct State {
    /// Path of `item_list`, once found; cleared when the screen goes away.
    list: Option<String>,
    /// Time since the game started, from the frame deltas, for spacing the
    /// search.
    clock_us: u64,
    /// The nodes the search has still to look under, and when the next sweep
    /// may start (see [`SEARCH_BUDGET`]).
    search_stack: Vec<(String, usize)>,
    search_at: u64,
    /// Frames the Boots header has been missing from a grid it was built in.
    header_missing: u32,
    /// Whether the control spawned on this screen has been seen in the tree.
    root_seen: bool,
    /// Places other than [`SCREEN_MOUNT`] the search has found the screen
    /// mounted at. Kept for the session, since the exe reuses them.
    mounts: Vec<String>,
    built: bool,
    /// Which menu's panel is down, if any. Only one is ever open.
    open: Option<usize>,
    /// Chosen option per menu, indexed by [`STAT`] / [`CLASS`].
    current: [usize; MENU_COUNT],
    items: ItemStats,
    /// The pack's item -> class table, empty when its file was not found.
    classes: ClassTable,
    loaded: bool,
    /// Whether the item pack that defines the classes is installed, which is
    /// also whether the class menu is on screen.
    classed: bool,
    applied: Option<([usize; MENU_COUNT], usize)>,
    /// Last `y` written by `place`, so the properties are only rewritten when
    /// the control actually has to move.
    placed: Option<i32>,
    /// Whether [`regroup_boots`] has rebuilt the current grid's Boots section.
    regrouped: bool,
    /// The grid's child count last frame, and for how many frames since it
    /// has held (see [`SETTLE_FRAMES`]).
    grid_seen: Option<usize>,
    grid_held: u32,
    /// Every item's icon frame, from the item settings, for rebuilding slots.
    icons: BTreeMap<String, String>,
    /// The child count [`regroup_boots`] last found nothing to move at, so it
    /// is not retried every frame until the grid changes.
    regroup_missed: Option<usize>,
    /// The child counts of the exe's grids that [`regroup_boots`] has
    /// rebuilt. Kept for the session: a grid the exe fills to one of these
    /// is complete, so it is rebuilt at once rather than after
    /// [`SETTLE_FRAMES`].
    known_grids: Vec<usize>,
    /// The exe's own Classic grid as last read this session, for putting a
    /// grid the redesign built back in Classic's order (see
    /// [`classicize_grid`]).
    classic_sections: Vec<GridSection>,
    /// Whether the grid is hidden until the regroup is done, and for how many
    /// frames it has been (see [`VEIL_MAX_FRAMES`]).
    veiled: bool,
    veil_frames: u32,
    /// Whether the game is on its Classic UI style (see [`classic_style`]),
    /// read each time the screen opens, since the player can change it.
    classic: Option<bool>,
    /// The game config's modified time when `classic` was read, so a style
    /// changed while the screen is open is noticed (see [`style_stamp`]).
    style_stamp: Option<std::time::SystemTime>,
    /// The style [`apply_style`] last set the screen up for.
    styled: Option<bool>,
    /// Every item's tier and category, for the redesign's catalog.
    places: ItemPlaces,
    /// The catalog as the exe laid it out, and where it was placed from it
    /// with which read of `places` (see [`catalog_layout`]).
    catalog: Option<Catalog>,
    catalog_layout: Option<CatalogLayout>,
    catalog_places: usize,
    /// The child count the grid last held, for how many frames, and the one
    /// it was found not to be a catalog at.
    catalog_seen: Option<usize>,
    catalog_held: u32,
    catalog_missed: Option<usize>,
    /// The catalogs read this session, one per place the screen opens in.
    known_catalogs: Vec<KnownCatalog>,
    /// The child count the grid was last found not to be the known one at.
    recall_missed: Option<usize>,
    /// Frames left to write the catalog out in full
    /// (see [`CATALOG_REWRITE_FRAMES`]).
    catalog_rewrites: u32,
    /// Whether this screen's grid has been placed by the mod. One read again
    /// after that, as when an option is saved with the screen open, is not
    /// the exe's layout, and is not kept for the next opening.
    catalog_touched: bool,
    /// The card's stats as cleaned, and the effect box raised to match.
    desc: Option<DescTrim>,
    /// Whether [`DESC_PROBE`] is on this screen.
    desc_probe: bool,
    /// The gaps the exe has left between the stats and the effect box, kept
    /// for the session (see [`usual_gap`]).
    desc_gaps: Vec<f32>,
    /// The grid's child count [`guard_grid`] last checked, and how many
    /// guard cells it has added.
    guarded: Option<usize>,
    guards: usize,
    /// The grid's child count [`drop_duplicate_slots`] last checked.
    deduped: Option<usize>,
    /// The builds-into list's height as last written by [`pin_sections`].
    into_height: Option<u32>,
    /// Every item's price and what it is built from, for [`show_total`].
    paths: Paths,
    /// The [`SERVER_ITEMS_READ`] count `paths` was made from.
    paths_read: usize,
    /// Whether Item Info, while open, has asked the server for its settings.
    asked_server: bool,
    names: ItemNames,
    /// What [`show_total`] last put on the card.
    price: Option<PriceShown>,
}

impl State {
    /// Forgets everything about the screen that was open, so the next one is
    /// found and set up from the start. What is kept for the session (the
    /// item data, the mounts, the known grids) stays.
    fn reset_screen(&mut self) {
        self.list = None;
        self.built = false;
        self.open = None;
        self.classed = false;
        self.applied = None;
        self.placed = None;
        self.regrouped = false;
        self.header_missing = 0;
        self.root_seen = false;
        self.grid_seen = None;
        self.grid_held = 0;
        self.regroup_missed = None;
        self.veiled = false;
        self.veil_frames = 0;
        self.classic = None;
        self.style_stamp = None;
        self.styled = None;
        self.catalog = None;
        self.catalog_layout = None;
        self.catalog_seen = None;
        self.catalog_held = 0;
        self.catalog_missed = None;
        self.recall_missed = None;
        self.catalog_rewrites = 0;
        self.catalog_touched = false;
        self.desc = None;
        self.desc_probe = false;
        self.guarded = None;
        self.guards = 0;
        self.deduped = None;
        self.into_height = None;
        self.price = None;
        self.asked_server = false;
    }
}

struct ItemFilter {
    state: Mutex<State>,
}

impl ItemFilter {
    /// Reads every source of item stats and classes. None of them can change
    /// while the game runs, so this happens once.
    fn load(state: &mut State, ctx: &StableClient<'_>) {
        if let Some(document) = ctx.setting_get_json(SettingTargetV1::ItemSetting, "") {
            absorb_item_setting(&document, &mut state.items);
        }
        absorb_mod_files(&mod_dirs(), &mut state.items);
        state.classes = load_class_file();
    }

    /// Makes the build paths from the item settings - the server's as last
    /// read, or the client's until there is one - and mods' merges over them
    /// last, whose prices are the ones matches are played with.
    ///
    /// Never both copies: they are the same save's, but the client's is as
    /// the save was loaded, so it keeps the stale recipe links the Riot pack
    /// clears from the server's.
    fn load_paths(state: &mut State, ctx: &StableClient<'_>) {
        let mut entries = PathEntries::new();
        state.paths_read = SERVER_ITEMS_READ.load(Ordering::Relaxed);
        let settings = SERVER_ITEMS
            .lock()
            .ok()
            .and_then(|items| items.clone())
            .or_else(|| ctx.setting_get_json(SettingTargetV1::ItemSetting, ""));
        let mut icons = BTreeMap::new();
        let mut places = ItemPlaces::new();
        if let Some(document) = settings {
            each_setting_item(&document, |id, entry| {
                absorb_path_entry(&mut entries, id, entry);
                absorb_icon(&mut icons, id, entry);
            });
            absorb_places(&mut places, &document);
        }
        absorb_mod_paths(&mod_dirs(), &mut entries, &mut icons);
        state.icons = icons;
        state.places = places;
        state.paths = link(&entries);
        // The card is priced afresh from the new paths.
        state.price = None;
    }

    /// The catalog read from this same grid earlier in the session, if any.
    fn known_catalog<'a>(state: &'a State, contents: &str) -> Option<&'a KnownCatalog> {
        state.known_catalogs.iter().find(|known| known.contents == contents && known.stamp == state.style_stamp)
    }

    /// Takes up the catalog read earlier this session, once the grid holds
    /// what it did then. Nothing is measured, so it works on the frame the
    /// exe fills the grid, and while the screen is still hidden.
    fn recall_catalog(state: &mut State, ctx: &StableClient<'_>, contents: &str, count: usize) -> bool {
        if count == 0 || state.recall_missed == Some(count) {
            return false;
        }
        let Some(known) = Self::known_catalog(state, contents) else {
            return false;
        };
        if known.pieces != catalog_pieces(ctx.ui_child_names(contents)) {
            state.recall_missed = Some(count);
            return false;
        }
        state.catalog = Some(Catalog { count, ..known.catalog.clone() });
        state.catalog_layout = None;
        state.veil_frames = 0;
        true
    }

    /// Puts the redesign's catalog in category order (see [`catalog_layout`]).
    /// The first time, the exe's layout is read once it is in place
    /// ([`catalog_placed`]) and has held still for [`SETTLE_FRAMES`]; after
    /// that the same reading is used at once ([`KnownCatalog`]). The placement
    /// is made again when the item document is re-read, and written again
    /// whenever the exe moves the slots back.
    ///
    /// `shown` is whether the grid is on screen. Rects mean nothing while it
    /// is not: the prematch popup is built hidden, long before it is opened.
    fn place_catalog(state: &mut State, ctx: &mut StableClient<'_>, contents: &str, count: usize, shown: bool) {
        if state.catalog.as_ref().is_none_or(|catalog| catalog.count != count)
            && !Self::recall_catalog(state, ctx, contents, count)
        {
            if !shown {
                state.catalog_held = 0;
                return;
            }
            if state.catalog_missed == Some(count) {
                return;
            }
            if count > 0 && state.catalog_seen == Some(count) && catalog_placed(ctx, contents) {
                state.catalog_held += 1;
            } else {
                state.catalog_seen = Some(count);
                state.catalog_held = 0;
            }
            if state.catalog_held < SETTLE_FRAMES {
                return;
            }
            let Some(catalog) = read_catalog(ctx, contents, count, &state.places) else {
                state.catalog_missed = Some(count);
                return;
            };
            dump_catalog(ctx, contents, &catalog);
            if !state.catalog_touched {
                state.known_catalogs.retain(|known| known.contents != contents);
                state.known_catalogs.push(KnownCatalog {
                    contents: contents.to_string(),
                    stamp: state.style_stamp,
                    pieces: catalog_pieces(ctx.ui_child_names(contents)),
                    catalog: catalog.clone(),
                });
            }
            state.catalog = Some(catalog);
            state.catalog_layout = None;
        }
        let Some(catalog) = state.catalog.as_ref() else {
            return;
        };
        if state.catalog_layout.is_none() || state.catalog_places != state.paths_read {
            let layout = catalog_layout(catalog, &state.places);
            apply_catalog(ctx, contents, catalog, &layout, false);
            state.catalog_layout = Some(layout);
            state.catalog_places = state.paths_read;
            state.catalog_rewrites = CATALOG_REWRITE_FRAMES;
            state.catalog_touched = true;
        } else if !shown {
            state.catalog_rewrites = CATALOG_REWRITE_FRAMES;
        } else if let Some(layout) = state.catalog_layout.as_ref() {
            if state.catalog_rewrites > 0 {
                state.catalog_rewrites -= 1;
                apply_catalog(ctx, contents, catalog, layout, false);
            } else if catalog_moved(ctx, contents, layout) {
                apply_catalog(ctx, contents, catalog, layout, true);
            }
        }
    }

    /// Spawns the control and wires click handlers to the atomics.
    fn build(state: &mut State, ctx: &mut StableClient<'_>, host: &str) {
        if !ctx.ui_spawn_source(host, &control_source()) {
            return;
        }
        state.built = true;

        // A fresh control comes up on the labels its source declares - option 0
        // in both menus - so the filters have to come back to zero with it.
        // They used to outlive the control, and the grid kept a greying the
        // heads no longer admitted to: reopening Item Info from the item builds
        // screen showed "All Items" over a still-greyed grid. Writing the old
        // labels back onto the fresh heads instead does not work, because the
        // spawn is not addressable until a layout pass has run.
        state.current = [0; MENU_COUNT];
        state.open = None;

        let root = join(host, ROOT_NODE);
        for (menu, spec) in MENUS.iter().enumerate() {
            let head = join(&root, spec.head);
            ctx.ui_register_click(&head, "", move |_| {
                CLICKED_HEAD[menu].store(true, Ordering::Relaxed);
            });
            let panel = join(&root, spec.panel);
            for index in 0..options(menu) {
                ctx.ui_register_click(&join(&panel, &format!("opt{index}")), "", move |_| {
                    CLICKED_ROW[menu].store(index, Ordering::Relaxed);
                });
            }
        }

        // The clicks that chose the old filters may still be sitting in the
        // atomics if the screen went away between the click and this frame;
        // draining them here keeps them from selecting into the new control.
        for menu in 0..MENU_COUNT {
            CLICKED_HEAD[menu].store(false, Ordering::Relaxed);
            CLICKED_ROW[menu].store(usize::MAX, Ordering::Relaxed);
        }
    }

    /// Shows or hides the class menu, which only earns its place when the pack
    /// that defines the classes is installed. The grid is the test: every slug
    /// in its class file is one of the pack's own items.
    fn detect_classes(state: &mut State, ctx: &mut StableClient<'_>, root: &str, contents: &str) {
        let classed = ctx
            .ui_child_names(contents)
            .iter()
            .any(|name| pack_class(&state.classes, name).is_some());
        if classed == state.classed {
            return;
        }
        state.classed = classed;
        ctx.ui_set_visible(&join(root, MENUS[CLASS].head), classed);
        if !classed {
            // Nothing left to filter by, and no head to say so.
            state.current[CLASS] = 0;
            if state.open == Some(CLASS) {
                state.open = None;
            }
            set_open(ctx, root, state.open);
        }
    }

    /// Clicks arrive either through a registered handler or as the row's own
    /// `selected` flag; both are drained here, and the flag is cleared so the
    /// rows never look stuck.
    fn poll(state: &mut State, ctx: &mut StableClient<'_>, root: &str) -> bool {
        let mut changed = false;

        for (menu, spec) in MENUS.iter().enumerate() {
            // A hidden menu cannot be clicked, so there is nothing to drain.
            if menu == CLASS && !state.classed {
                continue;
            }

            let head = join(root, spec.head);
            let head_selected = ctx.ui_selectable_selected(&head).unwrap_or(false);
            if head_selected {
                ctx.ui_set_selectable_selected(&head, false);
            }
            if CLICKED_HEAD[menu].swap(false, Ordering::Relaxed) || head_selected {
                // Opening either menu closes the other, so the two panels can
                // never be down at once.
                state.open = (state.open != Some(menu)).then_some(menu);
                set_open(ctx, root, state.open);
            }

            let panel = join(root, spec.panel);
            let mut chosen = match CLICKED_ROW[menu].swap(usize::MAX, Ordering::Relaxed) {
                usize::MAX => None,
                index => Some(index),
            };
            // A row can only be clicked while its panel is down.
            if state.open == Some(menu) {
                for index in 0..options(menu) {
                    let row = join(&panel, &format!("opt{index}"));
                    if ctx.ui_selectable_selected(&row).unwrap_or(false) {
                        ctx.ui_set_selectable_selected(&row, false);
                        chosen = Some(index);
                    }
                }
            }

            let Some(index) = chosen.filter(|index| *index < options(menu)) else {
                continue;
            };

            state.current[menu] = index;
            state.open = None;
            set_open(ctx, root, None);
            set_head_label(ctx, &head, option_label(menu, index));
            changed = true;
        }

        changed
    }
}

impl StableExtension for ItemFilter {
    fn post_update(&self, ctx: &mut StableClient<'_>, dt_micros: u64) {
        // A panic in here is caught at the boundary, but it would poison the
        // lock and stop the mod for the rest of the session, possibly with
        // the grid still hidden. The screen is set up again from the start
        // instead, since the panic may have left it half done.
        let mut state = match self.state.lock() {
            Ok(state) => state,
            Err(poisoned) => {
                self.state.clear_poison();
                let mut state = poisoned.into_inner();
                if state.veiled {
                    if let Some(list) = state.list.clone() {
                        ctx.ui_set_visible(&join(&list, CONTENTS_NODE), true);
                    }
                }
                state.reset_screen();
                state
            }
        };
        state.clock_us = state.clock_us.saturating_add(dt_micros.min(1_000_000));

        // Drop a stale path the moment the screen closes, so the next open
        // re-finds it and re-spawns the control.
        if state
            .list
            .as_deref()
            .is_some_and(|path| !ctx.ui_exists(path))
        {
            state.reset_screen();
        }

        if state.list.is_none() {
            state.list = find_mounted(ctx, &state.mounts);
        }
        if state.list.is_some() {
            state.search_stack.clear();
        } else {
            if state.search_stack.is_empty() {
                if state.clock_us < state.search_at {
                    return;
                }
                state.search_stack.push((String::new(), 0));
            }
            let mut stack = std::mem::take(&mut state.search_stack);
            state.list = search_step(ctx, &mut stack, LIST_NODE);
            state.search_stack = stack;
            if state.search_stack.is_empty() {
                state.search_at = state.clock_us + SEARCH_INTERVAL_US;
            }
            let mount = state.list.as_deref().and_then(mount_of).map(str::to_string);
            if let Some(mount) = mount {
                if mount != SCREEN_MOUNT && !state.mounts.contains(&mount) {
                    state.mounts.push(mount);
                }
            }
        }

        let Some(list) = state.list.clone() else {
            return;
        };
        let contents = join(&list, CONTENTS_NODE);
        if !ctx.ui_exists(&contents) {
            return;
        }
        let host = parent_of(&list).to_string();

        // First of all, since Classic's grid has no rows until this sets them
        // (see [`CLASSIC_PROPS`]). The style can change with the screen open,
        // from the options.
        let stamp = style_stamp();
        if state.style_stamp != stamp {
            state.style_stamp = stamp;
            state.classic = None;
            state.guarded = None;
            state.deduped = None;
            state.catalog = None;
            state.catalog_layout = None;
            state.catalog_missed = None;
            state.recall_missed = None;
            state.regroup_missed = None;
            state.grid_seen = None;
            state.grid_held = 0;
            // Checked again from the start in the new style: the classes, the
            // Boots section, the filters, and the grid hidden meanwhile.
            state.applied = None;
            state.veil_frames = 0;
        }
        let classic = *state.classic.get_or_insert_with(classic_style);
        if state.styled != Some(classic) {
            apply_style(ctx, &host, classic);
            state.styled = Some(classic);
        }

        if !state.loaded {
            state.loaded = true;
            Self::load(&mut state, ctx);
            Self::load_paths(&mut state, ctx);
        }
        // The server reads its item settings when asked, which lands after
        // the screen opens: it is asked once per opening, and the paths are
        // made again whenever a read finds them changed.
        if !state.asked_server {
            state.asked_server = true;
            ctx.send_command(SERVER_COMMAND, &[]);
        }
        if SERVER_ITEMS_READ.load(Ordering::Relaxed) != state.paths_read {
            Self::load_paths(&mut state, ctx);
        }

        if !state.built {
            Self::build(&mut state, ctx, &host);
            if !state.built {
                return;
            }
        }

        let root = join(&host, ROOT_NODE);
        // The screen can be replaced at the same path between two frames,
        // which takes the control with it while the list still exists: set the
        // new screen up from the start. A control just spawned is not there
        // until a layout pass has run, so only one that has been seen and is
        // gone again: one that never shows up is never spawned twice.
        if ctx.ui_exists(&root) {
            state.root_seen = true;
        } else if state.root_seen {
            state.reset_screen();
            return;
        }

        if let Some(y) = place(ctx, &host, &root) {
            if state.placed != Some(y) {
                state.placed = Some(y);
                // A negative `y` means the card had no strip above it to sit
                // in, so the control has ridden up into the prematch popup's
                // title bar: it has to clear the close button at that bar's
                // right end, and sit level with the title rather than hanging
                // below it.
                let (x, y) = if y < 0 {
                    (ROOT_X - POPUP_X_INSET, y - POPUP_Y_LIFT)
                } else {
                    (ROOT_X, y)
                };
                ctx.ui_set_properties(&root, &format!("x: {x}px; y: {y}px;"));
            }
        }

        // The game repopulates the grid when the tab is reopened, so a changed
        // child count is both when the filters have to be reapplied and when
        // the pack's items could first have appeared.
        let mut count = ctx.ui_child_count(&contents).unwrap_or(0);
        if state.applied.is_none_or(|(_, applied)| applied != count) {
            Self::detect_classes(&mut state, ctx, &root, &contents);
            // Before the boots are regrouped, while their slots are the exe's.
            index_grid_names(ctx, &contents, &mut state.names);
        }
        // Only for `riot_items_tfm2`'s boots: `classed` is set by its own
        // legendaries being in the grid, so another mod's item that happens
        // to be called `boots` is never moved. It waits for the grid to hold
        // still, unless it is one already rebuilt this session.
        //
        // The redesigned UI styles build the grid another way, which the Boots
        // section is not made for: there the grid is left as the exe built it,
        // but for the second copies of repeated items, which go first so the
        // guard counts the grid without them.
        if !classic && drop_duplicate_slots(&mut state, ctx, &contents, count) {
            count = ctx.ui_child_count(&contents).unwrap_or(0);
        }
        if !classic && guard_grid(&mut state, ctx, &contents, count) {
            count = ctx.ui_child_count(&contents).unwrap_or(0);
        }
        if !classic {
            let on_screen = shown(ctx, &contents);
            Self::place_catalog(&mut state, ctx, &contents, count, on_screen);
            // These go by where the exe has put things, which is not known
            // until the screen is drawn.
            if on_screen {
                trim_effect_text(ctx, &host);
                trim_desc_text(&mut state, ctx, &host);
                fit_effect_box(ctx, &host);
            }
        }
        if classic && !state.regrouped && state.regroup_missed != Some(count) {
            if count > 0 && state.grid_seen == Some(count) {
                state.grid_held += 1;
            } else {
                state.grid_seen = (count > 0).then_some(count);
                state.grid_held = 0;
            }
            let settled = state.grid_held >= SETTLE_FRAMES;
            let known = count > 0 && state.known_grids.contains(&count);
            // A grid the redesign built, kept when the style went back to
            // Classic, is made a Classic one first, Boots section and all.
            if settled
                && classicize_grid(ctx, &contents, &state.places, &state.classic_sections, &state.icons, state.classed)
            {
                count = ctx.ui_child_count(&contents).unwrap_or(0);
                state.regrouped = state.classed && ctx.ui_exists(&join(&contents, BOOTS_HEADER));
                if !state.regrouped {
                    state.regroup_missed = Some(count);
                }
                state.grid_seen = None;
                state.grid_held = 0;
            } else if state.classed && (settled || known) {
                if ctx.ui_exists(&join(&contents, BOOTS_HEADER)) {
                    // Already built, and lost track of: nothing to redo.
                    state.regrouped = true;
                } else if let Some(sections) = regroup_boots(ctx, &contents, &state.icons) {
                    state.regrouped = true;
                    state.classic_sections = sections;
                    if !known {
                        state.known_grids.push(count);
                    }
                    count = ctx.ui_child_count(&contents).unwrap_or(0);
                } else {
                    state.regroup_missed = Some(count);
                }
                state.grid_seen = None;
                state.grid_held = 0;
            } else if settled {
                // Filled and still, without the pack: nothing to regroup.
                state.regroup_missed = Some(count);
            }
        }
        // Hidden while a regroup is still to come, so the player sees the
        // grid only once it is in its final order. The redesign's grid is
        // hidden only when its catalog is known and the exe has yet to fill
        // the grid with it, which is a frame or two at most.
        let veil = if classic {
            !state.regrouped && state.regroup_missed != Some(count) && state.veil_frames < VEIL_MAX_FRAMES
        } else {
            state.catalog.as_ref().is_none_or(|catalog| catalog.count != count)
                && state.veil_frames < CATALOG_VEIL_FRAMES
                && Self::known_catalog(&state, &contents).is_some()
        };
        if veil {
            state.veil_frames += 1;
        }
        if veil != state.veiled {
            ctx.ui_set_visible(&contents, !veil);
            state.veiled = veil;
        }
        if classic {
            pin_sections(&mut state, ctx, &host);
        }
        // Once laid out, the Boots section has to be inside the grid's height
        // to be scrolled to (game 0.8.0). A grid the exe has filled again has
        // lost it, even at the same child count, so it is checked every frame
        // and rebuilt once it has been gone a few: just after the rebuild it
        // can be missing for a frame, until a layout pass adds it.
        if state.regrouped && classic {
            if ctx.ui_exists(&join(&contents, BOOTS_HEADER)) {
                state.header_missing = 0;
                fit_boots_section(ctx, &contents);
            } else {
                state.header_missing += 1;
                if state.header_missing > SETTLE_FRAMES {
                    state.regrouped = false;
                    state.header_missing = 0;
                    state.regroup_missed = None;
                    state.veil_frames = 0;
                }
            }
        }

        let changed = Self::poll(&mut state, ctx, &root);

        if changed || state.applied != Some((state.current, count)) {
            let keys = FILTERS[state.current[STAT]].1;
            let class = class_filter(state.current[CLASS]);
            apply(&state.items, &state.classes, ctx, &contents, keys, class);
            state.applied = Some((state.current, count));
        }

        show_total(&mut state, ctx, &host);
    }
}

fn init(host: &StableHost) -> StableMod {
    host.log(
        LogLevel::Info,
        "item_scroller_tfm2: item stat filter registering",
    );
    let mut reg = StableMod::new(MOD_ID);
    reg.set_extension(ItemFilter {
        state: Mutex::new(State::default()),
    });
    reg.set_server_extension(ServerItems);
    reg
}

declare_stable_mod!(init);

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\u{feff}{ \"hubris\": \"Assassin\", \"thornmail\": \"Tank\", \
         \"plated_steelcaps\": \"Boots\", \"odd\": \"Jungler\", \"bad\": 3 }";

    #[test]
    fn class_file_parses() {
        let classes = parse_class_file(SAMPLE);
        // Boots, a class the menu does not list, and a non-string are dropped.
        assert_eq!(classes.len(), 2);
        assert_eq!(classes.get("hubris"), Some(&0));
        assert_eq!(classes.get("thornmail"), Some(&2));
        assert!(parse_class_file("not json").is_empty());
    }

    #[test]
    fn classes_resolve() {
        let classes = parse_class_file(SAMPLE);
        // The pack's own item, its radiant upgrade, and a base item the pack
        // reskins as a radiant - the last classified, but never proof the pack
        // is installed.
        assert_eq!(class_of(&classes, "hubris"), Some(0));
        assert_eq!(class_of(&classes, "radiant_thornmail"), Some(2));
        assert_eq!(class_of(&classes, "impregnable_fortress"), Some(2));
        assert!(pack_class(&classes, "impregnable_fortress").is_none());
        // A base item and one of the pack's components have no class at all.
        assert!(class_of(&classes, "iron_blade").is_none());
        assert!(class_of(&classes, "bf_sword").is_none());
    }

    /// The pack's real class file, when it is checked out beside this repo. A
    /// class the pack adds would be silently dropped by the parser, so it has
    /// to be caught here and given a row in [`CLASSES`].
    #[test]
    fn pack_class_file_is_covered() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(PACK_ID)
            .join(PACK_CLASS_FILE);
        let Ok(text) = std::fs::read_to_string(&path) else {
            return;
        };
        let root: serde_json::Map<String, serde_json::Value> =
            serde_json::from_str(text.trim_start_matches('\u{feff}')).unwrap();
        for (slug, class) in &root {
            let class = class.as_str().unwrap();
            assert!(
                class == "Boots" || CLASSES[1..].contains(&class),
                "{slug}: class {class:?} has no row in CLASSES"
            );
        }
        let classes = parse_class_file(&text);
        for (base, slug) in RESKINNED {
            assert!(classes.contains_key(slug), "{base} reskins unclassed {slug}");
        }
    }

    #[test]
    fn setting_merge_replaces_stats() {
        let mut items = ItemStats::new();
        absorb_item_setting(
            r#"{ "thunderclaw": { "key": "thunderclaw",
                   "stat": { "attack_speed_mult": 45, "move_speed_mult": 0 } },
                 "mystic_cloak": { "key": "mystic_cloak",
                   "stat": { "hp": 50, "magic_resistance": 20 } },
                 "iron_blade": { "key": "ironsword", "stat": { "attack": 5 } } }"#,
            &mut items,
        );
        // Partial entries, as a merge may be: only the stats it names change.
        absorb_setting_merge(
            r#"{ "thunderclaw": { "stat": { "move_speed_mult": 5 } },
                 "mystic_cloak": { "stat": { "hp": 0 } },
                 "iron_blade": { "key": "ironsword", "stat": { "crit_chance": 5 } } }"#,
            &mut items,
        );
        let has = |id: &str, key: &str| items[id].iter().any(|had| had == key);
        assert!(has("thunderclaw", "attack_speed_mult") && has("thunderclaw", "move_speed_mult"));
        assert!(!has("mystic_cloak", "hp") && has("mystic_cloak", "magic_resistance"));
        assert!(has("ironsword", "attack") && has("ironsword", "crit_chance"));
    }

    #[test]
    fn only_wired_merges_count() {
        assert!(merges(
            r#"{ "asset/base/setting/item_setting": { "type": "merge" } }"#,
            ITEM_SETTING_ASSET
        ));
        assert!(!merges(r#"{ "asset/base/text/item": {} }"#, ITEM_SETTING_ASSET));
        assert!(!merges("not json", ITEM_SETTING_ASSET));
    }

    #[test]
    fn totals_follow_every_way_up() {
        let mut entries = PathEntries::new();
        let mut absorb = |document: &str| {
            each_setting_item(document, |id, entry| {
                absorb_path_entry(&mut entries, id, entry)
            })
        };
        // The client's copy: the game's own items, at the game's prices.
        absorb(
            r#"{ "iron_blade": { "key": "ironsword", "price": 500,
                   "next_tier": ["soldiers_longsword"] },
                 "soldiers_longsword": { "key": "soldiers_longsword", "price": 500,
                   "next_tier": ["ruinous_blade"] },
                 "ruinous_blade": { "key": "ruinous_blade", "price": 800, "next_tier": [] },
                 "vital_orb": { "key": "vital_orb", "price": 500,
                   "next_tier": ["hardened_heart"] },
                 "hardened_heart": { "key": "hardened_heart", "price": 500, "next_tier": [] },
                 "mod_items": [] }"#,
        );
        // The server's: a mod's items too, and the game's items' `next_tier`
        // with the mod's components the game has added to them.
        absorb(
            r#"{ "soldiers_longsword": { "key": "soldiers_longsword", "price": 500,
                   "next_tier": ["ruinous_blade", "serrated_dirk"] },
                 "ruinous_blade": { "key": "ruinous_blade", "price": 800,
                   "next_tier": ["phage"] },
                 "hardened_heart": { "key": "hardened_heart", "price": 500,
                   "next_tier": ["phage"] },
                 "mod_items": [
                   { "key": "serrated_dirk", "price": 400, "next_tier": ["bastionbreaker"] },
                   { "key": "bastionbreaker", "price": 650, "next_tier": [] },
                   { "key": "phage", "price": 500, "next_tier": [] },
                   { "key": "orphan", "price": 100, "next_tier": ["not_installed"] } ] }"#,
        );
        // A mod's merge last: its prices win, and its own `next_tier`, which
        // knows nothing of the mod's components, cannot take the links away.
        absorb(
            "\u{feff}{ \"iron_blade\": { \"key\": \"ironsword\", \"price\": 250 }, \
             \"soldiers_longsword\": { \"price\": 250, \"next_tier\": [\"ruinous_blade\"] }, \
             \"ruinous_blade\": { \"price\": 400 }, \
             \"vital_orb\": { \"price\": 250 }, \
             \"hardened_heart\": { \"price\": 250 } }",
        );
        let paths = link(&entries);
        let total = |id: &str| total_price(&paths, id, MAX_STEPS);

        assert_eq!(total("ironsword"), Some((250, 250)));
        assert_eq!(total("ruinous_blade"), Some((900, 900)));
        // 650 + Serrated Dirk 400 + Long Sword 250 + its Starter 250.
        assert_eq!(total("bastionbreaker"), Some((1550, 1550)));
        // From the 500 Heart, or the 900 Blade.
        assert_eq!(total("phage"), Some((1000, 1400)));
        assert_eq!(total("orphan"), Some((100, 100)));
        assert_eq!(total("not_installed"), None);

        assert_eq!(price_text((1550, 1550)), "1550");
        assert_eq!(price_text((1000, 1400)), "1000 - 1400");
    }

    #[test]
    fn screens_are_remembered_by_mount() {
        assert_eq!(
            mount_of("main.contents.item_info.data.item_list"),
            Some("main.contents")
        );
        assert_eq!(
            mount_of("item_info_popup.popup.content.item_info.data.item_list"),
            Some("item_info_popup.popup.content")
        );
        // A screen at the UI root is mounted at the root, whose path is "".
        assert_eq!(mount_of("item_info.data.item_list"), Some(""));
        // Not where the exe puts the grid under a screen.
        assert_eq!(mount_of("shop.item_list"), None);
        assert_eq!(mount_of("data.item_list"), None);
        assert_eq!(mount_of("main.metadata.item_list"), None);
    }

    #[test]
    fn a_circle_ends() {
        let mut entries = PathEntries::new();
        each_setting_item(
            r#"{ "mod_items": [ { "key": "a", "price": 1, "next_tier": ["b"] },
                                { "key": "b", "price": 1, "next_tier": ["a"] } ] }"#,
            |id, entry| absorb_path_entry(&mut entries, id, entry),
        );
        assert_eq!(total_price(&link(&entries), "a", MAX_STEPS), Some((8, 8)));
    }

    #[test]
    fn items_are_found_by_name() {
        // As the grid gives them: whatever language its labels are in.
        let names: ItemNames = [
            ("Quebra-Bastião".to_string(), "bastionbreaker".to_string()),
            ("Long Sword".to_string(), "ironsword".to_string()),
        ]
        .into();
        let paths: Paths = [("bastionbreaker".to_string(), (650, Vec::new()))].into();
        let named = |label: &str| item_named(&paths, &names, label);

        assert_eq!(named("Quebra-Bastião "), Some("bastionbreaker"));
        assert_eq!(named("Long Sword"), Some("ironsword"));
        assert_eq!(
            named("#asset/base/text/item?bastionbreaker.name"),
            Some("bastionbreaker")
        );
        assert_eq!(named("#asset/base/text/item?unknown.name"), None);
        assert_eq!(named("Price"), None);
    }

    #[test]
    fn builds_sections_stay_on_the_card() {
        assert_eq!(builds_into_y(0), SUB_Y);
        assert_eq!(builds_into_y(1), 410 + 27 + 40 + 16);
        assert_eq!(builds_into_y(2), 410 + 27 + 88 + 16);
        // Up to two rows above, the whole seven-row list fits.
        assert_eq!(builds_into_height(builds_into_y(2)), INTO_HEIGHT);
        for rows in 0..12 {
            let y = builds_into_y(rows);
            let height = builds_into_height(y);
            assert!(height >= INTO_MIN_HEIGHT && height <= INTO_HEIGHT);
            if height > INTO_MIN_HEIGHT {
                assert!(y + SECTION_HEADER + height + CARD_BOTTOM_PAD <= CARD_HEIGHT);
            }
        }
    }

    #[test]
    fn boots_section_sources() {
        assert_eq!(BOOTS[0], "boots");
        let slot = slot_source("mercurys_treads", "Mercury's \"Treads\"", "mercurys_treads", 137.0);
        assert!(slot.starts_with("mercurys_treads:color_icon_button"));
        assert!(slot.contains("rect_tag: \"mercurys_treads\""));
        assert!(slot.contains("width: 137px;"));
        assert!(slot.contains("#name_bg:color { width: 135px;"));
        assert!(slot.contains("text: \"Mercury's \\\"Treads\\\"\";"));
        assert!(header_source(BOOTS_HEADER, BOOTS_HEADER_TEXT).starts_with("boots_header:empty"));
        assert_eq!(
            clean_desc("\u{2665}150 Health\n\u{1f6e1}45 Armor\n\n"),
            ("\u{2665}150 Health\n\u{1f6e1}45 Armor".to_string(), 2)
        );
        assert_eq!(clean_desc("A\n\n\nGrowth: more"), ("A\n\nGrowth: more".to_string(), 1));
        assert_eq!(clean_desc("\r\nA\r\nB"), ("A\nB".to_string(), 1));
        assert_eq!(clean_desc("A\nB"), ("A\nB".to_string(), 0));
        assert_eq!(usual_gap(&[12.2, 38.0, 11.8, 12.0, -14.0]), Some(12.0));
        assert_eq!(usual_gap(&[]), None);
        let desc = REDESIGN_PROPS.iter().find(|(path, _)| *path == DESC_TEXT).map(|(_, props)| *props);
        let desc = desc.expect("the redesign sizes the stats");
        assert!(desc.contains(&format!("width: {DESC_WIDTH}px;")), "{desc}");
        assert!(desc.contains(&format!("line_height: {DESC_LINE_HEIGHT};")), "{desc}");
        assert!(desc_probe_source().contains("fit_height: true;"));
        assert_eq!(tier_header(0), ("tier_1_header".into(), "#asset/base/text/item?tier_header.1".into()));
        for piece in ["band", "corner", "cap0", "cap1", "head0", "head6", "tier_row0", "tier_row45"] {
            assert!(redesign_piece(piece), "{piece}");
        }
        for slot in ["boots", "headhunter", "tier_row", "capstone", "tier_1_header", "pad_guard_3"] {
            assert!(!redesign_piece(slot), "{slot}");
        }
        assert!(pad_source(3, 136.0).starts_with("pad_3:empty { width: 136px;"));
        assert!(!pad_source(3, 136.0).contains(HEADER_TEXT));
        // Guard cells are cells to the exe and padding to the Boots rebuild.
        assert!(GUARD_PREFIX.starts_with(PAD_PREFIX));
        assert!(guard_source(2).starts_with("pad_guard_2:empty"));
        assert!(!guard_source(2).contains(HEADER_TEXT));
    }

    #[test]
    fn every_section_fills_whole_rows() {
        assert_eq!(padding_for(0), 0);
        assert_eq!(padding_for(7), 0);
        assert_eq!(padding_for(8), 6);
        assert_eq!(padding_for(10), 4);
        for cells in 0..40 {
            assert_eq!((cells + padding_for(cells)) % GRID_COLUMNS, 0);
        }
    }

    /// Every node path in a `.ui` source, under its root, as `a.b.c`.
    fn layout_paths(source: &str) -> Vec<String> {
        let mut paths = Vec::new();
        let mut stack: Vec<Option<String>> = Vec::new();
        let mut rest = source;
        while let Some(at) = rest.find(['#', '{', '}']) {
            let tail = &rest[at..];
            if let Some(node) = tail.strip_prefix('#') {
                let name: String = node.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                let after = &node[name.len()..];
                if after.starts_with(':') {
                    if let Some(open) = after.find('{') {
                        stack.push(Some(name));
                        paths.push(stack.iter().flatten().cloned().collect::<Vec<_>>().join("."));
                        rest = &after[open + 1..];
                        continue;
                    }
                }
                rest = &tail[1..];
            } else if tail.starts_with('{') {
                stack.push(None);
                rest = &tail[1..];
            } else {
                stack.pop();
                rest = &tail[1..];
            }
        }
        paths
    }

    #[test]
    fn style_props_name_layout_nodes() {
        let paths = layout_paths(include_str!("../ui/layout/item_info.ui"));
        for (path, source) in CLASSIC_PROPS.iter().chain(REDESIGN_PROPS) {
            assert!(paths.iter().any(|p| *p == format!("data.{path}")), "{path} is not in the layout");
            assert!(source.trim_end().ends_with(';') || source.trim_end().ends_with('}'), "{path}: {source}");
        }
        // Everything the redesign turns on, Classic turns back off.
        for (path, source) in REDESIGN_PROPS {
            if source.contains("visible: true") {
                assert!(CLASSIC_PROPS.iter().any(|(p, s)| p == path && s.contains("visible: false")), "{path}");
            }
        }
        for path in [SUB_SECTION, UPPER_SECTION] {
            assert!(paths.iter().any(|p| *p == format!("data.{path}")), "{path}");
        }
    }

    #[test]
    fn categories_and_tiers_from_the_item_document() {
        assert_eq!(parse_category(&serde_json::json!("attack_speed")), Some(1));
        assert_eq!(parse_category(&serde_json::json!("MagicResistance")), Some(3));
        assert_eq!(parse_category(&serde_json::json!(6)), Some(SUPPORT_CATEGORY));
        assert_eq!(parse_category(&serde_json::json!(7)), None);
        assert_eq!(parse_category(&serde_json::json!("nonsense")), None);

        let document = r#"{
            "iron_blade": { "key": "ironsword", "tier": 0 },
            "vital_orb": { "key": "vital_orb", "tier": 0 },
            "mod_items": [
                { "key": "world_atlas", "tier": 0, "category": "support" },
                { "key": "zeal", "tier": 2, "category": "AttackSpeed" },
                { "key": "mystery", "tier": 1 }
            ]
        }"#;
        let mut places = ItemPlaces::new();
        absorb_places(&mut places, document);
        // Base items by their line, filed under the id the grid uses.
        assert_eq!(places.get("ironsword"), Some(&(0, 0)));
        assert_eq!(places.get("vital_orb"), Some(&(0, 5)));
        assert_eq!(places.get("world_atlas"), Some(&(0, SUPPORT_CATEGORY)));
        assert_eq!(places.get("zeal"), Some(&(2, 1)));
        assert_eq!(places.get("mystery"), Some(&(1, SUPPORT_CATEGORY)));
    }

    #[test]
    fn unplaced_headings_are_not_a_catalog() {
        assert!(spread([72.0, 217.0, 362.0].map(Some)));
        // Before a layout pass they are all at the grid's corner, and a
        // hidden one has no rect at all.
        assert!(!spread([173.0, 173.0, 173.0].map(Some)));
        assert!(!spread([Some(72.0), None, Some(362.0)]));
    }

    #[test]
    fn a_catalog_is_known_by_its_pieces() {
        let pieces = |names: &[&str]| catalog_pieces(names.iter().map(|name| name.to_string()).collect());
        let known = pieces(&["head0", "tier_row0", "boots", "zeal"]);
        // The exe's padding, the guards and second copies make no difference.
        assert_eq!(known, pieces(&["head0", "tier_row0", "boots", "boots", "zeal", "", "pad_guard_0"]));
        // Half filled, or with other items, it is not the same grid.
        assert_ne!(known, pieces(&["head0", "tier_row0", "boots"]));
        assert_ne!(known, pieces(&["head0", "tier_row0", "boots", "zeal", "sheen"]));
    }

    #[test]
    fn card_scrolls_to_the_end_of_what_is_on_it() {
        assert_eq!(card_length(300.0, None), 334.0);
        assert_eq!(card_length(300.0, Some(200.0)), 552.0);
    }

    #[test]
    fn catalog_puts_items_under_their_category() {
        let catalog = Catalog {
            count: 0,
            columns: [72.0, 217.0, 362.0, 507.0, 652.0, 797.0, 942.0],
            widths: [137.0; CATEGORY_COUNT],
            first_row: 40.0,
            row_gap: 10.0,
            row_height: 119.0,
            strip: Some(56.0),
            tier_rows: vec![
                ("tier_row0".into(), 1, 40.0),
                ("tier_row1".into(), 1, 169.0),
                ("tier_row2".into(), 2, 298.0),
            ],
            // As the exe dealt them: in order, wrapping every seven.
            slots: vec![
                ("long_sword".into(), 40.0),
                ("boots".into(), 169.0),
                ("world_atlas".into(), 169.0),
                ("glowing_mote".into(), 169.0),
                ("pickaxe".into(), 298.0),
                ("unknown".into(), 298.0),
            ],
        };
        let places: ItemPlaces = [
            ("long_sword", (0, 0)),
            ("boots", (0, 1)),
            ("world_atlas", (0, SUPPORT_CATEGORY)),
            ("glowing_mote", (0, SUPPORT_CATEGORY)),
            ("pickaxe", (1, 0)),
        ]
        .into_iter()
        .map(|(id, place)| (id.to_string(), place))
        .collect();
        let layout = catalog_layout(&catalog, &places);
        let at = |id: &str| layout.slots.iter().find(|(slot, _, _)| slot == id).map(|(_, x, y)| (*x, *y));
        // Tier 1 needs two rows: Support holds two items.
        assert_eq!(at("long_sword"), Some((72.0, 40.0)));
        assert_eq!(at("boots"), Some((217.0, 40.0)));
        assert_eq!(at("world_atlas"), Some((942.0, 40.0)));
        assert_eq!(at("glowing_mote"), Some((942.0, 169.0)));
        // Tier 2 starts below them; an item the document lacks keeps its
        // tier and goes under Support.
        assert_eq!(at("pickaxe"), Some((72.0, 298.0)));
        assert_eq!(at("unknown"), Some((942.0, 298.0)));
        assert_eq!(
            layout.badges,
            vec![
                ("tier_row0".to_string(), Some(40.0)),
                ("tier_row2".to_string(), Some(298.0)),
                ("tier_row1".to_string(), None),
            ]
        );
        assert_eq!(layout.height, 298.0 + 119.0 + CATALOG_GRID_Y + CATALOG_BOTTOM_MARGIN);
    }

    #[test]
    fn seven_columns_fill_the_grid() {
        let widths: Vec<f32> = (0..GRID_COLUMNS).map(column_width).collect();
        assert!(widths.iter().all(|&w| w == 136.0 || w == 137.0), "{widths:?}");
        let row: f32 = widths.iter().sum::<f32>() + GRID_SPACING * (GRID_COLUMNS - 1) as f32;
        assert_eq!(row, GRID_WIDTH);
        // An eighth cell no longer fits beside them.
        assert!(row + GRID_SPACING + widths[0] > GRID_WIDTH);
        assert_eq!(column_width(GRID_COLUMNS), column_width(0));
    }
}
