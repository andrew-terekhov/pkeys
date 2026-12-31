// SPDX-License-Identifier: AGPL-3.0-or-later
//! The emoji there are, by kind. Each is one character: a key of the virtual keyboard can't write more.

/// How many are in a row, of three rows.
pub const WIDE: usize = 8;
/// What a kind starts with is also what its own key shows.
pub const KINDS: [&str; 8] = [
    "😀😃😄😁😆😅😂🤣😊😇🙂🙃😉😍🥰😘😋😜🤪🤔😐🙄😴😎",
    "😢😭😤😡🤬😱😨😰😓🤗🤭🤫😬🥱🤒🤮🥳🤯🥺😏🤓💩👻🤡",
    "👋👍👎👌🤞🤟🤘🤙👈👉👆👇👊✊👏🙌🙏🤝💪👀🤷🤦🙋🏃",
    "❤🧡💛💚💙💜🖤🤍💔💕💖💘🔥✨⭐🌟💯✅❌❓❗💤💥🎉",
    "🐶🐱🐭🐰🦊🐻🐼🐯🦁🐷🐸🐵🐔🐧🦄🐝🦋🐟🌸🌹🌲🌈🌙⚡",
    "🍎🍌🍓🍉🍇🍑🥑🍅🥕🍞🧀🥚🍔🍟🍕🌭🍣🍜🍩🍰🍫☕🍺🍷",
    "⚽🏀🏆🎮🎸🎧🎬🎨🎁🎂🎄🚗🚕🚌🚲🚂🛫🚀⛵🏠🏢🌍⛺🌞",
    "💡📱💻📷📺⏰⌛🔋🔑🔒🔨🔧💰💳📦📎📌📅📚📝📞🔔🔍💊",
];

/// Said after a character that would else be a plain sign, to have it in colour.
pub const COLOUR: char = '\u{fe0f}';

pub fn needs_colour(c: char) -> bool {
    c == '❤'
}

pub fn has(c: char) -> bool {
    KINDS.iter().any(|k| k.contains(c))
}

/// The UTF-8 text of an emoji as it should be committed, including the colour selector where needed.
pub fn utf8(c: char) -> String {
    let mut s = String::with_capacity(8);
    s.push(c);
    if needs_colour(c) {
        s.push(COLOUR);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_fills_its_rows() {
        for k in KINDS {
            assert_eq!(k.chars().count(), 3 * WIDE, "{k}");
        }
    }

    #[test]
    fn utf8_includes_colour_selector_where_needed() {
        assert!(has('😀'));
        assert!(has('❤'));
        assert!(!has('a'));
        assert_eq!(utf8('😀'), "😀");
        assert_eq!(utf8('❤'), "❤\u{fe0f}");
    }
}
