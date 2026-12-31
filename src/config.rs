// SPDX-License-Identifier: AGPL-3.0-or-later
//! What the user chose, and the colours that come of it.
//!
//! `~/.config/pkeys/config` has lines like `theme = system`. A line that isn't there means the first of each.

use std::path::PathBuf;

/// `system` takes the colours of the theme of Omarchy.
pub const THEMES: [&str; 3] = ["dark", "light", "system"];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Config {
    pub theme: String,
    /// What the microphone runs, in the words of a shell.
    pub dictation: String,
    /// Whether it is heard when dictation starts and stops.
    pub sounds: bool,
    /// Whether words are offered above the keys, whether a finger can write one in one go, and whether the words that
    /// the person writes are learned.
    pub suggestions: bool,
    pub swipe: bool,
    pub learn: bool,
    /// Whether a sentence starts with a capital by itself.
    pub capitals: bool,
    /// The codes of the languages, the first one first; none means English.
    pub languages: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colors {
    pub panel: u32,
    pub key: u32,
    pub pressed: u32,
    /// The strip over a held key.
    pub strip: u32,
    pub text: u32,
    pub dim: u32,
    /// What is chosen, or stays on.
    pub accent: u32,
    pub on_accent: u32,
    /// Around the microphone while it listens: the accent of a theme, or the keys' colours the other way round.
    pub live: u32,
    pub on_live: u32,
}

const DARK: Colors = Colors {
    panel: 0x212121,
    key: 0x454545,
    pressed: 0x757575,
    strip: 0x5a5a5c,
    text: 0xffffff,
    dim: 0x8e8e93,
    accent: 0x0a84ff,
    on_accent: 0xffffff,
    live: 0xffffff,
    on_live: 0x212121,
};
const LIGHT: Colors = Colors {
    panel: 0xd1d3d9,
    key: 0xffffff,
    pressed: 0xaeb2bb,
    strip: 0xffffff,
    text: 0x000000,
    dim: 0x7c7c80,
    accent: 0x007aff,
    on_accent: 0xffffff,
    live: 0x000000,
    on_live: 0xffffff,
};

fn folder(variable: &str, usual: &str) -> PathBuf {
    let home = || PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(usual);
    std::env::var_os(variable).filter(|v| !v.is_empty()).map(PathBuf::from).unwrap_or_else(home)
}
fn file() -> PathBuf {
    folder("XDG_CONFIG_HOME", ".config").join("pkeys/config")
}
/// The language itself, whatever its keys: `nl-be` writes the words of `nl`.
fn spoken(language: &str) -> &str {
    language.split('-').next().unwrap_or(language)
}
/// The person's own words of a language.
pub fn own(language: &str) -> PathBuf {
    folder("XDG_DATA_HOME", ".local/share").join("pkeys").join(format!("{}.own", spoken(language)))
}
/// Takes a word out of those files, or all of them.
pub fn forget(word: Option<&str>) -> std::io::Result<()> {
    let small = word.map(str::to_lowercase);
    for l in crate::board::LANGUAGES {
        let file = own(l.code);
        let Ok(text) = std::fs::read_to_string(&file) else { continue };
        let other =
            |l: &&str| small.as_ref().is_some_and(|w| l.split('\t').next().map(str::to_lowercase).as_ref() != Some(w));
        let rest: String = text.lines().filter(other).map(|l| l.to_string() + "\n").collect();
        if rest.is_empty() {
            std::fs::remove_file(file)?;
        } else if rest != text {
            std::fs::write(file, rest)?;
        }
    }
    Ok(())
}
/// The word list of a language: beside the program, as in a copy of the source, or where a package puts it.
pub fn list(language: &str) -> Option<PathBuf> {
    let name = format!("{}.words", spoken(language));
    let me = std::env::current_exe().ok();
    let near = me.as_ref().and_then(|m| m.parent()).map(|d| d.join("words").join(&name));
    let set = std::env::var_os("PKEYS_WORDS").map(|d| PathBuf::from(d).join(&name));
    let all = [set, near, Some(PathBuf::from("/usr/share/pkeys").join(&name))];
    all.into_iter().flatten().find(|p| p.exists())
}
/// Where Omarchy puts the theme that is on. The theme itself is a folder in it, and replaced as a whole.
pub fn themes() -> PathBuf {
    folder("XDG_STATE_HOME", ".local/state").join("omarchy/current")
}

/// The value of a line `name = value`, with or without quotes.
fn value<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let v = text.lines().find_map(|l| l.trim_start().strip_prefix(name)?.trim_start().strip_prefix('='))?.trim();
    match v.strip_prefix('"') {
        Some(quoted) => quoted.split('"').next(),
        None => Some(v),
    }
    .filter(|v| !v.is_empty())
}

impl Config {
    fn from(text: &str) -> Config {
        let theme = value(text, "theme").filter(|t| THEMES.contains(t)).unwrap_or(THEMES[0]);
        let dictation = value(text, "dictation").unwrap_or("omarchy-dictation toggle");
        let on = |name| value(text, name) != Some("off");
        let words = value(text, "languages").unwrap_or_default().split([',', ' ']);
        let languages = words.filter(|w| !w.is_empty()).map(str::to_lowercase).collect();
        Config {
            theme: theme.into(),
            dictation: dictation.into(),
            sounds: on("sounds"),
            suggestions: on("suggestions"),
            swipe: on("swipe"),
            learn: on("learn"),
            capitals: on("capitals"),
            languages,
        }
    }

    pub fn read() -> Config {
        Config::from(&std::fs::read_to_string(file()).unwrap_or_default())
    }

    pub fn colors(&self) -> Colors {
        let system = || std::fs::read_to_string(themes().join("theme/colors.toml")).ok().and_then(|t| of(&t));
        match self.theme.as_str() {
            "light" => LIGHT,
            "system" => system().unwrap_or(DARK),
            _ => DARK,
        }
    }
}

/// The same file with another theme, and all else as it was.
fn with_theme(text: &str, theme: &str) -> String {
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    let new = format!("theme = {theme}");
    match lines.iter().position(|l| value(l, "theme").is_some()) {
        Some(i) => lines[i] = new,
        None => lines.push(new),
    }
    lines.join("\n") + "\n"
}

pub fn choose(theme: &str) -> Result<(), String> {
    if !THEMES.contains(&theme) {
        return Err(format!("themes: {}", THEMES.join(", ")));
    }
    let path = file();
    let old = match std::fs::read_to_string(&path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(format!("{}: {e}", path.display())),
        r => r.unwrap_or_default(),
    };
    let write = || {
        std::fs::create_dir_all(path.parent().unwrap_or(&path))?;
        std::fs::write(&path, with_theme(&old, theme))
    };
    write().map_err(|e| format!("{}: {e}", path.display()))
}

fn mix(a: u32, b: u32, part: f32) -> u32 {
    [16, 8, 0].iter().fold(0, |c, s| {
        let of = |v: u32| (v >> s & 255) as f32;
        c << 8 | (of(a) + (of(b) - of(a)) * part).round() as u32
    })
}

/// Colours from `colors.toml` of a theme. The steps between them are those of the dark and the light one above.
fn of(text: &str) -> Option<Colors> {
    let color = |name| u32::from_str_radix(value(text, name)?.strip_prefix('#')?.get(..6)?, 16).ok();
    let (back, front) = (color("background")?, color("foreground")?);
    let light = |c: u32| (c >> 16 & 255) * 3 + (c >> 8 & 255) * 6 + (c & 255);
    let accent = color("accent").unwrap_or(front);
    let step = |part| mix(back, front, part);
    let dark = light(back) < light(front);
    let (panel, key, pressed, strip) =
        if dark { (back, step(0.17), step(0.38), step(0.27)) } else { (step(0.15), back, step(0.32), back) };
    let on_accent = if light(accent) > 1400 { 0x000000 } else { 0xffffff };
    let (dim, live, on_live) = (step(0.55), accent, on_accent);
    Some(Colors { panel, key, pressed, strip, text: front, dim, accent, on_accent, live, on_live })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written_is_read() {
        assert_eq!(Config::from("").theme, "dark");
        assert_eq!(Config::from("theme = pink").theme, "dark");
        assert!(Config::from("").sounds && Config::from("sounds = on").sounds && !Config::from("sounds = off").sounds);
        let c = Config::from("swipe = off\nlearn = off");
        assert!(c.suggestions && c.capitals && !c.swipe && !c.learn);
        assert_eq!(Config::from("languages = RU, en\n").languages, ["ru", "en"]);
        assert_eq!(Config::from("languages = nl-BE, fr\n").languages, ["nl-be", "fr"]);
        assert_eq!((spoken("nl-be"), spoken("nl"), spoken("en")), ("nl", "nl", "en"));
        assert_eq!(own("nl-be"), own("nl"));
        let c = Config::from("# mine\ntheme=\"system\"\ndictation = my tool --now\n");
        assert_eq!((c.theme.as_str(), c.dictation.as_str()), ("system", "my tool --now"));
        assert_eq!(
            with_theme("# mine\ntheme = dark\ndictation = x\n", "light"),
            "# mine\ntheme = light\ndictation = x\n"
        );
        assert_eq!(with_theme("", "system"), "theme = system\n");
    }

    #[test]
    fn themes_of_the_system() {
        let night = "mode = \"dark\"\naccent = \"#7aa2f7\"\n\nbackground = \"#1a1b26\"\ndark_background = \"#000000\"\nforeground = \"#a9b1d6\" # text\n";
        let c = of(night).unwrap();
        assert_eq!((c.panel, c.text, c.accent, c.on_accent), (0x1a1b26, 0xa9b1d6, 0x7aa2f7, 0));
        let day = of("background = \"#ffffff\"\nforeground = \"#000000\"").unwrap();
        assert_eq!((day.key, day.panel), (0xffffff, 0xd9d9d9));
        assert_eq!(of("background = \"blue\""), None);
    }
}
