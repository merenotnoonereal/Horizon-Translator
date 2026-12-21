// AppleSkin for Horizon: a Horizon native mod made with Horizon Translator's mod kit.
// This file is both the mod's Cargo library (`cargo test` runs the tests at the bottom without the game)
// and the module the bundle adds to the game (crate::game::kit_appleskin). The small files beside it (key.rs, hud.rs...)
// are the hooks: Horizon calls them, and they call the functions here. Change anything you like; the guide
// (Make a mod > Guide in Horizon Translator) says what each hook and game helper does.
// Module files can't hold `//!` comments or inner attributes: keep to plain `//` comments.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

/// The mod's id (its settings folder and its keys' lines), name, version and description.
pub const ID: &str = "appleskin";
pub const NAME: &str = "AppleSkin for Horizon";
pub const VERSION: &str = "1.1.0";
pub const DESCRIPTION: &str = "A remake of AppleSkin: food values in tooltips, saturation and exhaustion on the hunger bar, and a preview of what the food in your hand restores.";
pub const AUTHOR: &str = "Horizon Translator mod kit";

/// The mod's keys, as Options > Mods lists them: name, label, default key. Players can change them there.
pub const KEYS: &[[&str; 3]] = &[
];

/// What a key or a command does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    /// Puts these lines in chat (placeholders filled in).
    Say(&'static [&'static str]),
    /// Shows or hides the HUD box.
    ToggleHud,
    /// Zooms in, or back out.
    ToggleZoom,
    /// Zooms while the key is held.
    HoldZoom,
    /// Lists the mod's commands and keys (the /appleskin command).
    Help,
    /// Says the player's hunger, saturation and exhaustion (the /food command).
    Food,
}

/// What each key (by its name in KEYS) does.
pub const KEY_ACTIONS: &[(&str, Action)] = &[
];

/// The mod's chat commands, without the slash, and what they do. /appleskin (the help) is added by `command`.
pub const COMMANDS: &[(&str, Action)] = &[
    ("food", Action::Food),
];

/// The HUD box: its corner (0 top left, 1 top right, 2 bottom left, 3 bottom right), its lines, the text colour
/// (0xRRGGBB) and the box behind it (0xAARRGGBB, 0 for none).
pub const HUD_CORNER: usize = 0;
pub const HUD_LINES: &[&str] = &[];
pub const HUD_INK: u32 = 0xFFFFFF;
pub const HUD_BACKGROUND: u32 = 0x7800_0000;

/// Zoom: how many times closer, eased like the spyglass (smooth), and whether the mouse wheel changes it while zooming.
pub const ZOOM_FACTOR: f32 = 4.0;
pub const ZOOM_SMOOTH: bool = true;
pub const ZOOM_SCROLL: bool = false;

/// Said in chat on joining a world.
pub const WELCOME: &[&str] = &[];

/// Said in chat every so many seconds while in a world.
pub const TIMERS: &[(u32, &[&str])] = &[
];

/// The ON/OFF options of the mod's settings page (Options > Mods > AppleSkin for Horizon): key, label. All start ON.
pub const TOGGLES: &[(&str, &str)] = &[
    ("saturation", "Saturation on the hunger bar"),
    ("exhaustion", "Exhaustion under the hunger bar"),
    ("preview", "What the held food restores"),
    ("offhand", "Held food in the off hand"),
    ("health", "Health the held food restores"),
    ("showFoodValuesInTooltip", "Food values in tooltips (hold Shift)"),
    ("showFoodValuesInTooltipAlways", "Food values without holding Shift"),
];

// ------------------------------------------------------------------ text

/// What the text placeholders show: the player, in a world.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Info {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f32,
    pub pitch: f32,
    pub dimension: String,
    pub fps: u32,
}

impl Info {
    /// From the game's `native_player()` (x, y, z, yaw, pitch, dimension) and frame rate.
    pub fn new(player: (f64, f64, f64, f32, f32, &str), fps: u32) -> Self {
        let (x, y, z, yaw, pitch, dimension) = player;
        Info { x, y, z, yaw, pitch, dimension: dimension.to_owned(), fps }
    }
}

/// The way the player faces (Minecraft's yaw: 0 faces south, 90 west).
pub fn facing(yaw: f32) -> &'static str {
    let i = (yaw / 90.0 + 0.5).floor() as i32 & 3;
    ["South (+Z)", "West (-X)", "North (-Z)", "East (+X)"][i as usize]
}

/// `minecraft:the_nether` as players say it.
pub fn dimension_name(id: &str) -> String {
    match id {
        "minecraft:overworld" => "Overworld".into(),
        "minecraft:the_nether" => "Nether".into(),
        "minecraft:the_end" => "End".into(),
        other => other.rsplit(':').next().unwrap_or(other).replace('_', " "),
    }
}

/// `text` with its placeholders ({x}, {facing}, {fps}...) filled in. Unknown ones stay as they are; outside a
/// world (`info` None) the ones about the player show `?`.
pub fn fill(text: &str, info: Option<&Info>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            rest = &rest[open..];
            break;
        };
        let name = &after[..close];
        match value(name, info) {
            Some(v) => out.push_str(&v),
            None => {
                out.push('{');
                out.push_str(name);
                out.push('}');
            }
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    out
}

fn value(name: &str, info: Option<&Info>) -> Option<String> {
    match name {
        "name" => return Some(NAME.into()),
        "version" => return Some(VERSION.into()),
        _ => {}
    }
    let known = ["x", "y", "z", "bx", "by", "bz", "facing", "yaw", "pitch", "dimension", "fps"];
    if !known.contains(&name) {
        return None;
    }
    let Some(i) = info else {
        return Some("?".into());
    };
    Some(match name {
        "x" => format!("{:.1}", i.x),
        "y" => format!("{:.1}", i.y),
        "z" => format!("{:.1}", i.z),
        "bx" => format!("{}", i.x.floor() as i64),
        "by" => format!("{}", i.y.floor() as i64),
        "bz" => format!("{}", i.z.floor() as i64),
        "facing" => facing(i.yaw).into(),
        "yaw" => format!("{:.1}", i.yaw),
        "pitch" => format!("{:.1}", i.pitch),
        "dimension" => dimension_name(&i.dimension),
        _ => i.fps.to_string(),
    })
}

// ------------------------------------------------------------------ settings

thread_local! {
    /// The ON/OFF options, read once from their files, then kept.
    static FLAGS: RefCell<HashMap<&'static str, bool>> = RefCell::new(HashMap::new());
}

/// Whether option `key` (of TOGGLES) is ON, read once through `read` (the game's `native_setting`).
pub fn flag(key: &'static str, read: impl FnOnce(&str) -> Option<String>) -> bool {
    if let Some(v) = FLAGS.with(|f| f.borrow().get(key).copied()) {
        return v;
    }
    let v = read(key).is_none_or(|v| v.trim() != "false");
    FLAGS.with(|f| f.borrow_mut().insert(key, v));
    v
}

/// Sets option `key`; the caller keeps it with `native_set_setting`.
pub fn set_flag(key: &'static str, on: bool) {
    FLAGS.with(|f| f.borrow_mut().insert(key, on));
}

/// The settings page's button for an option: `Show the HUD box: ON`.
pub fn toggle_label(label: &str, on: bool) -> String {
    format!("{label}: {}", if on { "ON" } else { "OFF" })
}

/// The text kept for an option's file.
pub fn stored(on: bool) -> &'static str {
    if on { "true" } else { "false" }
}

// ------------------------------------------------------------------ keys and commands

/// What key `name` of KEYS does.
pub fn key_action(name: &str) -> Option<Action> {
    KEY_ACTIONS.iter().find(|(n, _)| *n == name).map(|(_, a)| *a)
}

/// What a chat command (without its slash, with its arguments) does, when it is one of this mod's.
pub fn command(command: &str) -> Option<Action> {
    let name = command.split_whitespace().next().unwrap_or("").to_lowercase();
    if name == ID {
        return Some(Action::Help);
    }
    COMMANDS.iter().find(|(n, _)| *n == name).map(|(_, a)| *a)
}

/// The /appleskin lines: the mod, its commands and its keys. `key_label` gives the key a player chose.
pub fn help(key_label: impl Fn(&str, &str) -> String) -> Vec<String> {
    let mut out = vec![format!("{NAME} {VERSION}")];
    if !DESCRIPTION.is_empty() {
        out.push(DESCRIPTION.into());
    }
    if !COMMANDS.is_empty() {
        let names: Vec<String> = COMMANDS.iter().map(|(n, _)| format!("/{n}")).collect();
        out.push(format!("Commands: {}", names.join(", ")));
    }
    for [name, label, default] in KEYS {
        out.push(format!("{label}: {}", key_label(name, default)));
    }
    if !KEYS.is_empty() || !TOGGLES.is_empty() {
        out.push(format!("Change keys and options in Options > Mods > {NAME}."));
    }
    out
}

/// `key.keyboard.left.shift` as a player reads it: `Left Shift`.
pub fn key_label(key: &str) -> String {
    let short = key.trim_start_matches("key.keyboard.").trim_start_matches("key.");
    short
        .split('.')
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

// ------------------------------------------------------------------ zoom

thread_local! {
    static ZOOMING: Cell<bool> = const { Cell::new(false) };
    static ZOOM_NOW: Cell<f32> = const { Cell::new(ZOOM_FACTOR) };
}

/// Zooms in or out (`Some(on)`), or the other way round (`None`). Zooming out puts the wheel's change back.
pub fn set_zoom(on: Option<bool>) {
    let on = on.unwrap_or(!ZOOMING.get());
    ZOOMING.set(on);
    if !on {
        ZOOM_NOW.set(ZOOM_FACTOR);
    }
}

/// How many times closer the view is now, or None while not zooming.
pub fn zoom_now() -> Option<f32> {
    ZOOMING.get().then(|| ZOOM_NOW.get())
}

/// The mouse's turning while zoomed: slower the closer the view, as with the spyglass.
pub fn zoom_turn(factor: f32) -> f32 {
    (1.0 / factor).clamp(0.05, 1.0)
}

/// Wheel steps while zooming change the zoom: whether they were taken (so the hotbar keeps still).
pub fn zoom_wheel(steps: f32) -> bool {
    if !ZOOM_SCROLL || !ZOOMING.get() {
        return false;
    }
    ZOOM_NOW.set((ZOOM_NOW.get() * 1.25f32.powf(steps)).clamp(1.5, 10.0));
    true
}

// ------------------------------------------------------------------ messages

thread_local! {
    static TICKS: Cell<u64> = const { Cell::new(0) };
    static IN_WORLD: Cell<bool> = const { Cell::new(false) };
}

/// One tick (20 a second) of the window's game: the lines to put in chat now. The welcome on joining a world,
/// then the timed messages every so many seconds, counted from joining.
pub fn tick(in_world: bool, welcome_on: bool, timers_on: bool) -> Vec<&'static str> {
    let mut say = Vec::new();
    let joined = in_world && !IN_WORLD.get();
    IN_WORLD.set(in_world);
    if !in_world {
        TICKS.set(0);
        return say;
    }
    if joined && welcome_on {
        say.extend_from_slice(WELCOME);
    }
    let t = TICKS.get() + 1;
    TICKS.set(t);
    if timers_on {
        for (every, lines) in TIMERS {
            if t.is_multiple_of(u64::from(*every) * 20) {
                say.extend_from_slice(lines);
            }
        }
    }
    say
}

// ------------------------------------------------------------------ AppleSkin

/// The saturation outline's two golds (lit edges, shaded edges) and the exhaustion bar (0xAARRGGBB).
pub const GOLD: u32 = 0xFFFF_DD4A;
pub const GOLD_SHADE: u32 = 0xFFC7_8A12;
pub const EXHAUSTION: u32 = 0x4DFF_FFFF;
/// Exhaustion takes a point of saturation (or hunger) each time it reaches this.
pub const EXHAUSTION_MAX: f32 = 4.0;

/// The shank's shape, 9 by 9 like the game's hunger icons: the outline is drawn round it.
const SHANK: [&str; 9] = [
    "..##.....",
    ".####....",
    "######...",
    "#######..",
    ".######..",
    "..#####..",
    "...######",
    "......###",
    "......##.",
];

fn in_shank(x: i32, y: i32) -> bool {
    (0..9).contains(&x) && (0..9).contains(&y) && SHANK[y as usize].as_bytes()[x as usize] == b'#'
}

/// Something to draw, in GUI pixels; the hooks turn these into Horizon's draws. Sprites are 9 by 9.
#[derive(Clone, Debug, PartialEq)]
pub enum Draw {
    Sprite { name: &'static str, x: i32, y: i32, color: u32 },
    Fill { x0: i32, y0: i32, x1: i32, y1: i32, color: u32 },
    Text { text: String, x: i32, y: i32, color: u32 },
}

/// Which of the options are ON.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shown {
    pub saturation: bool,
    pub exhaustion: bool,
    pub preview: bool,
    pub offhand: bool,
    pub health: bool,
}

impl Shown {
    /// From the settings page (`read` is the game's `native_setting`).
    pub fn read(read: impl Fn(&str) -> Option<String>) -> Self {
        Shown {
            saturation: flag("saturation", &read),
            exhaustion: flag("exhaustion", &read),
            preview: flag("preview", &read),
            offhand: flag("offhand", &read),
            health: flag("health", &read),
        }
    }
    pub fn any(self) -> bool {
        self.saturation || self.exhaustion || self.preview || self.health
    }
}

/// The player's hunger bar: hunger (0-20), saturation, exhaustion, the held food (hunger, saturation it gives),
/// the Hunger effect (green shanks), and the game tick (the preview flashes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bar {
    pub food: i32,
    pub saturation: f32,
    pub exhaustion: f32,
    pub held: Option<(u32, f32)>,
    pub hunger_effect: bool,
    pub tick: i32,
}

/// The most opaque the flashing preview gets (the original's `maxHudOverlayFlashAlpha` default).
pub const MAX_FLASH: f32 = 0.65;

/// The preview's opacity (0 to 255) at game tick `tick`, as the original flashes: it moves by 0.125 a tick
/// between -0.5 and 1.5, is clamped to 0..1, and is scaled by MAX_FLASH. A 32-tick cycle.
pub fn flash(tick: i32) -> u32 {
    let k = tick.rem_euclid(32) as f32;
    let u = if k <= 12.0 {
        0.125 * k
    } else if k <= 28.0 {
        3.0 - 0.125 * k
    } else {
        -0.5 + 0.125 * (k - 28.0)
    };
    (u.clamp(0.0, 1.0) * MAX_FLASH * 255.0) as u32
}

/// `argb` with alpha `alpha`.
fn with_alpha(argb: u32, alpha: u32) -> u32 {
    (alpha.min(255) << 24) | (argb & 0x00FF_FFFF)
}

/// The gold outline round the shank at (x, y), its edge pixels in rows: lit gold where the edge faces up or left,
/// shaded gold where it faces down or right. `part` (0 to 2) of it shows, from the bone end, as a shank fills;
/// `alpha` fades it (the preview).
pub fn outline(x: i32, y: i32, part: f32, alpha: u32) -> Vec<Draw> {
    let shown_from = 9 - ((part / 2.0) * 9.0).ceil().clamp(1.0, 9.0) as i32;
    let (lit, shade) = (with_alpha(GOLD, alpha), with_alpha(GOLD_SHADE, alpha));
    let mut out = Vec::new();
    for py in 0..9 {
        let mut run: Option<(i32, i32, u32)> = None;
        for px in 0..=9 {
            let color = (px >= shown_from && in_shank(px, py)).then(|| {
                let edge = |dx: i32, dy: i32| !in_shank(px + dx, py + dy);
                let (up, left, down, right) = (edge(0, -1), edge(-1, 0), edge(0, 1), edge(1, 0));
                if up || left {
                    Some(lit)
                } else if down || right {
                    Some(shade)
                } else {
                    None
                }
            });
            let color = color.flatten();
            match (run, color) {
                (Some((start, end, c)), Some(n)) if c == n && end == px => run = Some((start, px + 1, c)),
                _ => {
                    if let Some((start, end, c)) = run.take() {
                        out.push(Draw::Fill { x0: x + start, y0: y + py, x1: x + end, y1: y + py + 1, color: c });
                    }
                    if let Some(n) = color {
                        run = Some((px, px + 1, n));
                    }
                }
            }
        }
    }
    out
}

/// How much of shank `i` (0 is the right one, holding points 1 and 2) `amount` fills: 0 to 2.
fn part(amount: f32, i: usize) -> f32 {
    (amount - 2.0 * i as f32).clamp(0.0, 2.0)
}

/// The shank sprites, for the Hunger effect or not: full, half.
fn shanks(hunger_effect: bool) -> (&'static str, &'static str) {
    if hunger_effect {
        ("hud/food_full_hunger", "hud/food_half_hunger")
    } else {
        ("hud/food_full", "hud/food_half")
    }
}

/// What AppleSkin adds to the hunger bar whose shanks are at `icons` (right one first, as the game drew them):
/// what goes under the shanks (the exhaustion bar) and over them (saturation outlines, the held food's flashing
/// shanks and outlines).
pub fn bar(icons: &[(i32, i32)], b: &Bar, shown: Shown) -> (Vec<Draw>, Vec<Draw>) {
    let (mut under, mut over) = (Vec::new(), Vec::new());
    let Some(&(x0, y0)) = icons.first() else {
        return (under, over);
    };
    if shown.exhaustion && b.exhaustion > 0.0 {
        let width = icons.len() as f32 * 8.0 + 1.0;
        let w = ((b.exhaustion / EXHAUSTION_MAX).clamp(0.0, 1.0) * width).round() as i32;
        if w > 0 {
            under.push(Draw::Fill { x0: x0 + 9 - w, y0: y0 + 1, x1: x0 + 9, y1: y0 + 8, color: EXHAUSTION });
        }
    }
    if shown.saturation {
        for (i, &(x, y)) in icons.iter().enumerate() {
            let p = part(b.saturation, i);
            if p > 0.0 {
                over.extend(outline(x, y, p, 0xFF));
            }
        }
    }
    if let (true, Some((nutrition, saturation))) = (shown.preview, b.held) {
        let alpha = flash(b.tick);
        let food = b.food.clamp(0, 20);
        let new_food = (food + nutrition as i32).min(20);
        let (full, half) = shanks(b.hunger_effect);
        for (i, &(x, y)) in icons.iter().enumerate() {
            let level = 2 * i as i32;
            if new_food >= level + 2 && food < level + 2 {
                over.push(Draw::Sprite { name: full, x, y, color: with_alpha(0xFFFFFF, alpha) });
            } else if new_food == level + 1 && food <= level {
                over.push(Draw::Sprite { name: half, x, y, color: with_alpha(0xFFFFFF, alpha) });
            }
        }
        if shown.saturation {
            let new_saturation = (b.saturation + saturation).min(new_food as f32);
            for (i, &(x, y)) in icons.iter().enumerate() {
                let (old, new) = (part(b.saturation, i), part(new_saturation, i));
                if new > old {
                    over.extend(outline(x, y, new, alpha));
                }
            }
        }
    }
    (under, over)
}

/// The health (in points) the held food would restore, as the game regenerates it: only while hurt and while the
/// hunger it leaves is 18 or more; each 4 exhaustion takes a saturation point (or a hunger point), and a heal costs
/// 6 exhaustion - fast (1 per point) at full hunger with saturation, slow (1 per 6) otherwise. Like the original
/// AppleSkin, the Regeneration effect the food may give is not counted.
pub fn estimated_health(food: i32, saturation: f32, exhaustion: f32, held: (u32, f32), hurt: bool) -> f32 {
    if !hurt || !saturation.is_finite() || !exhaustion.is_finite() {
        return 0.0;
    }
    let mut food = (food + held.0 as i32).min(20);
    if food < 18 {
        return 0.0;
    }
    let mut saturation = (saturation + held.1).min(food as f32);
    let mut exhaustion = exhaustion;
    let mut health = 0.0f32;
    const REGEN: f32 = 6.0;
    while food >= 18 {
        while exhaustion > EXHAUSTION_MAX {
            exhaustion -= EXHAUSTION_MAX;
            if saturation > 0.0 {
                saturation = (saturation - 1.0).max(0.0);
            } else {
                food -= 1;
            }
        }
        if food >= 20 && saturation > f32::MIN_POSITIVE {
            // Fast regeneration: as many heals as it takes to pass EXHAUSTION_MAX, done in one step.
            let limited = saturation.min(REGEN);
            let next_up = f32::from_bits(EXHAUSTION_MAX.to_bits() + 1);
            let n = ((next_up - exhaustion) / limited).ceil().max(1.0) as i32;
            health += (limited / REGEN) * n as f32;
            exhaustion += limited * n as f32;
        } else {
            health += 1.0;
            exhaustion += REGEN;
        }
    }
    health
}

/// Whether the held food's estimated health shows at all: below 18 hunger, outside peaceful, and
/// with no poison, wither or Regeneration effect (the original's `shouldShowEstimatedHealth`).
pub fn shows_health_estimate(food: i32, kind: &str, regeneration: bool, peaceful: bool) -> bool {
    food < 18 && !peaceful && !regeneration && kind != "poisoned" && kind != "withered"
}

/// The hearts the held food would restore, flashing like the hunger preview: over the hearts at `icons` (left one
/// first) that go from empty or half to more. `kind` and `hardcore` pick the heart sprites, as the game drew them.
pub fn health_preview(
    icons: &[(i32, i32)],
    health: f32,
    max_health: f32,
    increment: f32,
    kind: &str,
    hardcore: bool,
    tick: i32,
) -> Vec<Draw> {
    let mut out = Vec::new();
    if increment <= 0.0 {
        return out;
    }
    let alpha = flash(tick);
    let new_health = (health + increment).min(max_health);
    let base = match kind {
        "poisoned" => "hud/heart/poisoned_",
        "withered" => "hud/heart/withered_",
        "frozen" => "hud/heart/frozen_",
        _ => "hud/heart/",
    };
    for (i, &(x, y)) in icons.iter().enumerate() {
        let level = 2.0 * i as f32;
        let name = if new_health >= level + 2.0 && health < level + 2.0 {
            "full"
        } else if new_health >= level + 1.0 && health < level + 1.0 {
            "half"
        } else {
            continue;
        };
        // The pack's own sprite names: `hud/heart/full`, `hud/heart/hardcore_full`, `hud/heart/poisoned_full`...
        let name: &'static str = match (base, hardcore, name) {
            ("hud/heart/", false, "full") => "hud/heart/full",
            ("hud/heart/", false, _) => "hud/heart/half",
            ("hud/heart/", true, "full") => "hud/heart/hardcore_full",
            ("hud/heart/", true, _) => "hud/heart/hardcore_half",
            ("hud/heart/poisoned_", false, "full") => "hud/heart/poisoned_full",
            ("hud/heart/poisoned_", false, _) => "hud/heart/poisoned_half",
            ("hud/heart/poisoned_", true, "full") => "hud/heart/poisoned_hardcore_full",
            ("hud/heart/poisoned_", true, _) => "hud/heart/poisoned_hardcore_half",
            ("hud/heart/withered_", false, "full") => "hud/heart/withered_full",
            ("hud/heart/withered_", false, _) => "hud/heart/withered_half",
            ("hud/heart/withered_", true, "full") => "hud/heart/withered_hardcore_full",
            ("hud/heart/withered_", true, _) => "hud/heart/withered_hardcore_half",
            ("hud/heart/frozen_", false, "full") => "hud/heart/frozen_full",
            ("hud/heart/frozen_", false, _) => "hud/heart/frozen_half",
            ("hud/heart/frozen_", true, "full") => "hud/heart/frozen_hardcore_full",
            _ => "hud/heart/frozen_hardcore_half",
        };
        out.push(Draw::Sprite { name, x, y, color: with_alpha(0xFFFFFF, alpha) });
    }
    out
}

/// The food a tooltip shows, if any: with the first option on, when the second one is on or SHIFT is held.
pub fn tooltip_food(gated: bool, always: bool, shift: bool, food: Option<(u32, f32)>) -> Option<(u32, f32)> {
    if gated && (always || shift) { food } else { None }
}

/// Whether the player can eat now: not at full hunger, or the food can always be eaten (a golden apple).
pub fn can_eat(food: i32, always_eat: bool) -> bool {
    always_eat || food < 20
}

/// The food the preview shows: the main hand's if it can be eaten, else the off hand's (when that option is on),
/// as the original does.
pub fn held_food(main: Option<(u32, f32)>, off: Option<(u32, f32)>, offhand: bool) -> Option<(u32, f32)> {
    main.or(if offhand { off } else { None })
}

/// The most icons a tooltip row shows; a bigger value ends its row in `x12` instead.
pub const TOOLTIP_ICONS: usize = 10;

/// The icons one row draws: its bars, or one when its count text gives the rest (as the original does).
fn row_icons(bars: usize) -> usize {
    if bars > TOOLTIP_ICONS { 1 } else { bars }
}

fn icons_of(nutrition: u32, saturation: f32) -> (usize, usize) {
    (nutrition.div_ceil(2) as usize, (saturation.max(0.0) / 2.0).ceil() as usize)
}

/// The text after a row that has too many icons to show: `x12` (shanks), `x15` (outlines); None for short rows.
pub fn tooltip_texts(nutrition: u32, saturation: f32) -> [Option<String>; 2] {
    let (h, s) = icons_of(nutrition, saturation);
    [(h > TOOLTIP_ICONS).then(|| format!("x{h}")), (s > TOOLTIP_ICONS).then(|| format!("x{s}"))]
}

/// A food's tooltip rows, from (0, 0): the hunger it restores as shanks, and under them the saturation it gives as
/// gold-outlined shanks. A row with more than TOOLTIP_ICONS icons ends in its count. Saturation 0 has no row.
pub fn tooltip(nutrition: u32, saturation: f32, hunger_effect: bool) -> Vec<Draw> {
    let mut out = Vec::new();
    let (full, half) = shanks(hunger_effect);
    let (h, s) = icons_of(nutrition, saturation);
    let [hunger_text, saturation_text] = tooltip_texts(nutrition, saturation);
    for k in 0..row_icons(h) {
        let x = (k * 9) as i32;
        out.push(Draw::Sprite { name: "hud/food_empty", x, y: 0, color: 0xFFFF_FFFF });
        let name = if hunger_text.is_some() || 2 * k as u32 + 2 <= nutrition { full } else { half };
        out.push(Draw::Sprite { name, x, y: 0, color: 0xFFFF_FFFF });
    }
    if let Some(text) = hunger_text {
        out.push(Draw::Text { text, x: (row_icons(h) * 9) as i32 + 2, y: 1, color: 0xFFFF_FFFF });
    }
    for k in 0..row_icons(s) {
        let x = (k * 9) as i32;
        out.push(Draw::Sprite { name: "hud/food_empty", x, y: 10, color: 0xFFFF_FFFF });
        let p = if saturation_text.is_some() { 2.0 } else { (saturation - 2.0 * k as f32).clamp(0.0, 2.0) };
        out.extend(outline(x, 10, p, 0xFF));
    }
    if let Some(text) = saturation_text {
        out.push(Draw::Text { text, x: (row_icons(s) * 9) as i32 + 2, y: 11, color: GOLD });
    }
    out
}

/// The tooltip's size for a food, given the width of its longest count text (0 when it has none): none for a food
/// that gives nothing.
pub fn tooltip_size(nutrition: u32, saturation: f32, text_width: f32) -> Option<[f32; 2]> {
    let (h, s) = icons_of(nutrition, saturation);
    if h == 0 && s == 0 {
        return None;
    }
    let icons = row_icons(h).max(row_icons(s));
    let text = if text_width > 0.0 { 2.0 + text_width } else { 0.0 };
    let height = if s > 0 { 19.0 } else { 9.0 };
    Some([icons as f32 * 9.0 + text, height])
}

/// The /food lines.
pub fn food_report(food: i32, saturation: f32, exhaustion: f32) -> Vec<String> {
    vec![
        format!("Hunger: {food} / 20"),
        format!("Saturation: {saturation:.1} / {food}"),
        format!("Exhaustion: {exhaustion:.2} / {EXHAUSTION_MAX:.0} (each 4 takes a point of saturation, then hunger)"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn icons() -> Vec<(i32, i32)> {
        (0..10).map(|n| (100 - n * 8, 50)).collect()
    }
    const ALL: Shown = Shown { saturation: true, exhaustion: true, preview: true, offhand: true, health: true };

    fn pixels(draws: &[Draw]) -> Vec<(i32, i32, u32)> {
        let mut out = Vec::new();
        for d in draws {
            if let Draw::Fill { x0, y0, x1, y1, color } = d {
                for y in *y0..*y1 {
                    for x in *x0..*x1 {
                        out.push((x, y, *color));
                    }
                }
            }
        }
        out
    }

    #[test]
    fn the_outline_follows_the_shank() {
        let px = pixels(&outline(0, 0, 2.0, 0xFF));
        // Every pixel is on the shank's edge, none twice, lit on top and shaded on the bone's underside.
        for &(x, y, _) in &px {
            assert!(in_shank(x, y));
            assert!([(0, -1), (-1, 0), (0, 1), (1, 0)].iter().any(|(dx, dy)| !in_shank(x + dx, y + dy)), "{x},{y}");
        }
        let mut seen = px.iter().map(|&(x, y, _)| (x, y)).collect::<Vec<_>>();
        seen.dedup();
        assert_eq!(seen.len(), px.len());
        assert!(px.contains(&(2, 0, GOLD)));
        assert!(px.contains(&(7, 8, GOLD_SHADE)));
        // The middle of the meat stays clear: the shank shows through.
        assert!(!px.iter().any(|&(x, y, _)| (x, y) == (3, 3)));
        // Part of a shank: only its bone end.
        let half = pixels(&outline(0, 0, 1.0, 0xFF));
        assert!(!half.is_empty() && half.iter().all(|&(x, _, _)| x >= 4));
        // Faded for the preview.
        assert!(pixels(&outline(0, 0, 2.0, 0x80)).iter().all(|&(_, _, c)| c >> 24 == 0x80));
    }

    #[test]
    fn saturation_outlines_follow_the_shanks() {
        let b = Bar { food: 20, saturation: 5.0, ..Bar::default() };
        let (under, over) = bar(&icons(), &b, Shown { exhaustion: false, preview: false, ..ALL });
        assert!(under.is_empty());
        // 5 saturation: shanks 1 and 2 outlined whole, shank 3 its bone end.
        let px = pixels(&over);
        let whole = pixels(&outline(0, 0, 2.0, 0xFF)).len();
        let bone_end = pixels(&outline(0, 0, 1.0, 0xFF)).len();
        assert_eq!(px.len(), 2 * whole + bone_end);
        assert!(px.iter().all(|p| p.0 >= 84 + 4));
        let none = bar(&icons(), &Bar { food: 20, ..Bar::default() }, ALL);
        assert!(none.0.is_empty() && none.1.is_empty());
    }

    #[test]
    fn exhaustion_fills_from_the_right() {
        let b = Bar { food: 20, exhaustion: 2.0, ..Bar::default() };
        let (under, _) = bar(&icons(), &b, ALL);
        assert_eq!(under, vec![Draw::Fill { x0: 109 - 41, y0: 51, x1: 109, y1: 58, color: EXHAUSTION }]);
        let full = bar(&icons(), &Bar { exhaustion: 9.0, ..b }, ALL).0;
        assert_eq!(full, vec![Draw::Fill { x0: 109 - 81, y0: 51, x1: 109, y1: 58, color: EXHAUSTION }]);
    }

    #[test]
    fn the_held_food_flashes_what_it_restores() {
        // Hunger 13 (6 and a half shanks), a steak: +8 hunger (to 20 max), +12.8 saturation.
        let b = Bar { food: 13, saturation: 0.0, held: Some((8, 12.8)), tick: 15, ..Bar::default() };
        let (_, over) = bar(&icons(), &b, Shown { saturation: false, exhaustion: false, preview: true, offhand: false, health: false });
        let sprites: Vec<_> = over.iter().filter_map(|d| match d { Draw::Sprite { name, x, .. } => Some((*name, *x)), _ => None }).collect();
        // Shanks 7 (half now) to 10 become full.
        assert_eq!(sprites, vec![("hud/food_full", 100 - 6 * 8), ("hud/food_full", 100 - 7 * 8), ("hud/food_full", 100 - 8 * 8), ("hud/food_full", 100 - 9 * 8)]);
        assert!(over.iter().all(|d| matches!(d, Draw::Sprite { color, .. } if *color >> 24 == flash(15))));
        // An odd gain ends on a half shank, green under the Hunger effect.
        let b = Bar { food: 4, held: Some((1, 0.6)), hunger_effect: true, ..b };
        let (_, over) = bar(&icons(), &b, Shown { saturation: false, exhaustion: false, preview: true, offhand: false, health: false });
        assert!(matches!(over[..], [Draw::Sprite { name: "hud/food_half_hunger", x: 84, .. }]));
    }

    #[test]
    fn the_held_food_saturation_stops_at_the_new_hunger() {
        let b = Bar { food: 2, saturation: 0.0, held: Some((2, 20.0)), tick: 8, ..Bar::default() };
        let (_, over) = bar(&icons(), &b, ALL);
        // New hunger 4: saturation can't pass 4, so two shanks' outlines flash, no more.
        let px = pixels(&over);
        assert!(!px.is_empty() && px.iter().all(|p| p.0 >= 92));
        assert!(px.iter().all(|p| p.2 >> 24 == flash(8)));
    }

    #[test]
    fn tooltips_follow_shift_and_the_options() {
        let food = Some((4, 2.4));
        // Gated on SHIFT: shown only while it is held, unless "always" is on.
        assert_eq!(tooltip_food(true, false, false, food), None);
        assert_eq!(tooltip_food(true, false, true, food), food);
        assert_eq!(tooltip_food(true, true, false, food), food);
        assert_eq!(tooltip_food(true, true, true, food), food);
        // Turned off: never.
        assert_eq!(tooltip_food(false, true, true, food), None);
        // No food: nothing to show, SHIFT or not.
        for shift in [false, true] {
            for always in [false, true] {
                assert_eq!(tooltip_food(true, always, shift, None), None);
            }
        }
    }

    #[test]
    fn the_offhand_previews_when_the_main_hand_cannot_be_eaten() {
        // At full hunger normal food can't be eaten; food that can always be eaten still can.
        assert!(!can_eat(20, false));
        assert!(can_eat(20, true));
        assert!(can_eat(19, false));
        // The main hand wins when it can be eaten; else the off hand, when that option is on.
        let steak = Some((8, 12.8));
        let apple = Some((4, 2.4));
        assert_eq!(held_food(steak, apple, true), steak);
        assert_eq!(held_food(steak, apple, false), steak);
        assert_eq!(held_food(None, apple, true), apple);
        assert_eq!(held_food(None, apple, false), None);
        assert_eq!(held_food(None, None, true), None);
    }

    #[test]
    fn the_held_food_estimates_health() {
        // Not hurt: nothing to restore.
        assert_eq!(estimated_health(20, 10.0, 0.0, (8, 12.8), false), 0.0);
        // Hunger under 18 after eating: no natural regeneration.
        assert_eq!(estimated_health(9, 0.0, 0.0, (4, 2.4), true), 0.0);
        // Full hunger and saturation: fast regeneration; more saturation heals more.
        let some = estimated_health(20, 5.0, 0.0, (0, 0.0), true);
        assert!(some > 0.0);
        assert!(estimated_health(20, 10.0, 0.0, (0, 0.0), true) > some);
        // A food that fills the bar from below 18 reaches regeneration.
        assert!(estimated_health(17, 0.0, 0.0, (4, 2.4), true) > 0.0);
        // Odd values (NaN from a server that sends nothing) give nothing.
        assert_eq!(estimated_health(20, f32::NAN, 0.0, (0, 0.0), true), 0.0);
        assert_eq!(estimated_health(20, 5.0, f32::NAN, (0, 0.0), true), 0.0);
    }

    #[test]
    fn the_health_estimate_gates_like_the_original() {
        // Shown only below 18 hunger, outside peaceful, and without poison, wither or Regeneration.
        assert!(shows_health_estimate(17, "normal", false, false));
        assert!(!shows_health_estimate(18, "normal", false, false));
        assert!(!shows_health_estimate(20, "normal", false, false));
        assert!(!shows_health_estimate(17, "normal", false, true));
        assert!(!shows_health_estimate(17, "poisoned", false, false));
        assert!(!shows_health_estimate(17, "withered", false, false));
        assert!(!shows_health_estimate(17, "normal", true, false));
        // Frozen hearts (powder snow) are not one of the original's gates.
        assert!(shows_health_estimate(17, "frozen", false, false));
    }

    #[test]
    fn the_held_food_flashes_restored_hearts() {
        let hearts: Vec<(i32, i32)> = (0..10).map(|i| (i * 8, 20)).collect();
        // 7 health (3 and a half hearts) and a +4 estimate: hearts 3 and 4 fill, heart 5 goes half.
        let d = health_preview(&hearts, 7.0, 20.0, 4.0, "normal", false, 750);
        let sprites: Vec<_> = d.iter().filter_map(|d| match d { Draw::Sprite { name, x, .. } => Some((*name, *x)), _ => None }).collect();
        assert_eq!(sprites, vec![("hud/heart/full", 24), ("hud/heart/full", 32), ("hud/heart/half", 40)]);
        assert!(d.iter().all(|d| matches!(d, Draw::Sprite { color, .. } if *color >> 24 == flash(15))));
        // Past the maximum: only what is left.
        let one = health_preview(&hearts, 19.0, 20.0, 100.0, "normal", false, 0);
        assert!(matches!(one[..], [Draw::Sprite { name: "hud/heart/full", x: 72, .. }]));
        // Poisoned and hardcore pick the game's sprites; nothing without an estimate.
        let poisoned = health_preview(&hearts, 2.0, 20.0, 1.0, "poisoned", true, 0);
        assert!(matches!(poisoned[..], [Draw::Sprite { name: "hud/heart/poisoned_hardcore_half", .. }]));
        assert!(health_preview(&hearts, 7.0, 20.0, 0.0, "normal", false, 0).is_empty());
    }

    #[test]
    fn flashing_matches_the_original() {
        // 0.125 a tick between -0.5 and 1.5, clamped to 0..1, times 0.65 (165.75, cut to 165).
        assert_eq!(flash(0), 0);
        assert_eq!(flash(4), 82);
        for t in [8, 12, 16] {
            assert_eq!(flash(t), 165, "{t}");
        }
        for t in [24, 28, 31] {
            assert_eq!(flash(t), 0, "{t}");
        }
        for t in 1..64 {
            assert_eq!(flash(t), flash(t + 32), "{t}");
        }
    }

    #[test]
    fn tooltips_show_the_food_values() {
        assert_eq!(tooltip_size(0, 0.0, 0.0), None);
        // Apple: 4 hunger, 2.4 saturation: 2 shanks, 2 outlined shanks, no text.
        assert_eq!(tooltip_texts(4, 2.4), [None, None]);
        assert_eq!(tooltip_size(4, 2.4, 0.0), Some([18.0, 19.0]));
        let d = tooltip(4, 2.4, false);
        assert_eq!(d.iter().filter(|d| matches!(d, Draw::Sprite { name: "hud/food_full", .. })).count(), 2);
        assert!(!d.iter().any(|d| matches!(d, Draw::Text { .. })));
        assert!(pixels(&d).iter().all(|p| p.1 >= 10));
        // An odd value ends on a half shank; no saturation, one row.
        assert!(tooltip(5, 0.0, false).iter().any(|d| matches!(d, Draw::Sprite { name: "hud/food_half", x: 18, .. })));
        assert_eq!(tooltip_size(5, 0.0, 0.0), Some([27.0, 9.0]));
        // Many: 10 icons, then the count.
        assert_eq!(tooltip_texts(40, 30.0), [Some("x20".into()), Some("x15".into())]);
        let big = tooltip(40, 30.0, false);
        assert_eq!(big.iter().filter(|d| matches!(d, Draw::Sprite { name: "hud/food_empty", y: 0, .. })).count(), 1);
        assert!(big.contains(&Draw::Text { text: "x20".into(), x: 11, y: 1, color: 0xFFFF_FFFF }));
        assert_eq!(tooltip_size(40, 30.0, 12.0), Some([23.0, 19.0]));
    }

    #[test]
    fn food_report_reads_well() {
        let r = food_report(17, 3.25, 1.5);
        assert_eq!(r[0], "Hunger: 17 / 20");
        assert_eq!(r[1], "Saturation: 3.2 / 17");
        assert!(r[2].starts_with("Exhaustion: 1.50 / 4"));
    }

    fn here() -> Info {
        Info::new((12.34, 64.0, -7.5, 180.0, -10.0, "minecraft:the_nether"), 144)
    }

    #[test]
    fn placeholders_fill_in() {
        let i = here();
        assert_eq!(fill("XYZ {x} {y} {z}", Some(&i)), "XYZ 12.3 64.0 -7.5");
        assert_eq!(fill("{bx} {by} {bz}", Some(&i)), "12 64 -8");
        assert_eq!(fill("{facing} in the {dimension}", Some(&i)), "North (-Z) in the Nether");
        assert_eq!(fill("{fps} fps", Some(&i)), "144 fps");
        assert_eq!(fill("{nope} {x", Some(&i)), "{nope} {x");
        assert_eq!(fill("{x} {name}", None), format!("? {NAME}"));
    }

    #[test]
    fn facing_follows_minecraft() {
        assert_eq!(facing(0.0), "South (+Z)");
        assert_eq!(facing(90.0), "West (-X)");
        assert_eq!(facing(-90.0), "East (+X)");
        assert_eq!(facing(179.0), "North (-Z)");
    }

    #[test]
    fn the_help_command_and_commands_are_found() {
        assert_eq!(command("appleskin"), Some(Action::Help));
        assert_eq!(command("appleskin extra words"), Some(Action::Help));
        for (name, action) in COMMANDS {
            assert_eq!(command(&name.to_uppercase()), Some(*action));
        }
        assert_eq!(command("not_a_command_of_this_mod"), None);
        assert!(help(|_, d| key_label(d)).len() >= 1);
    }

    #[test]
    fn every_key_has_an_action() {
        for [name, _, default] in KEYS {
            assert!(key_action(name).is_some(), "{name}");
            assert!(default.starts_with("key."), "{default}");
        }
        assert_eq!(key_label("key.keyboard.left.shift"), "Left Shift");
    }

    #[test]
    fn options_start_on_and_keep_their_value() {
        for &(key, _) in TOGGLES {
            assert!(flag(key, |_| None));
            set_flag(key, false);
            assert!(!flag(key, |_| Some("true".into())));
            set_flag(key, true);
        }
        assert!(!flag("stored_off", |_| Some("false".into())));
    }

    #[test]
    fn zoom_goes_in_and_out() {
        assert_eq!(zoom_now(), None);
        set_zoom(Some(true));
        assert_eq!(zoom_now(), Some(ZOOM_FACTOR));
        assert_eq!(zoom_wheel(1.0), ZOOM_SCROLL);
        set_zoom(None);
        assert_eq!(zoom_now(), None);
        assert!(zoom_turn(4.0) < 1.0);
    }

    #[test]
    fn welcome_once_per_join_and_timers_on_time() {
        assert!(tick(false, true, true).is_empty());
        assert_eq!(tick(true, true, false), WELCOME.to_vec());
        assert!(tick(true, true, false).is_empty());
        tick(false, true, true);
        let mut said = 0;
        for _ in 0..20 * 60 * 60 {
            said += tick(true, false, true).len();
        }
        let want: usize = TIMERS.iter().map(|(e, l)| (3600 / *e as usize) * l.len()).sum();
        assert_eq!(said, want);
    }
}
