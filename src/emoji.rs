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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_fills_its_rows() {
        for k in KINDS {
            assert_eq!(k.chars().count(), 3 * WIDE, "{k}");
        }
    }
}
