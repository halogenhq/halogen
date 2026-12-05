use std::fmt;
use std::str::FromStr;

use serde::de::{self, Deserializer};
use serde::ser::Serializer;
use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

/// A key that a [`KeyBinding`] presses: a letter, a digit, or one of the few other keys whose press
/// means the same on every keyboard layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[allow(missing_docs)]
pub enum Key {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
    K,
    L,
    M,
    N,
    O,
    P,
    Q,
    R,
    S,
    T,
    U,
    V,
    W,
    X,
    Y,
    Z,
    Digit0,
    Digit1,
    Digit2,
    Digit3,
    Digit4,
    Digit5,
    Digit6,
    Digit7,
    Digit8,
    Digit9,
    Enter,
    Backspace,
    Delete,
    Comma,
    Period,
    Slash,
}

impl Key {
    const ALL: [Self; 42] = [
        Self::A,
        Self::B,
        Self::C,
        Self::D,
        Self::E,
        Self::F,
        Self::G,
        Self::H,
        Self::I,
        Self::J,
        Self::K,
        Self::L,
        Self::M,
        Self::N,
        Self::O,
        Self::P,
        Self::Q,
        Self::R,
        Self::S,
        Self::T,
        Self::U,
        Self::V,
        Self::W,
        Self::X,
        Self::Y,
        Self::Z,
        Self::Digit0,
        Self::Digit1,
        Self::Digit2,
        Self::Digit3,
        Self::Digit4,
        Self::Digit5,
        Self::Digit6,
        Self::Digit7,
        Self::Digit8,
        Self::Digit9,
        Self::Enter,
        Self::Backspace,
        Self::Delete,
        Self::Comma,
        Self::Period,
        Self::Slash,
    ];

    /// The key's name in a binding, as Mousetrap and Filament's key bindings name it: `s`, `1`,
    /// `enter`, `backspace`, `del`, `,`, `.` or `/`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::A => "a",
            Self::B => "b",
            Self::C => "c",
            Self::D => "d",
            Self::E => "e",
            Self::F => "f",
            Self::G => "g",
            Self::H => "h",
            Self::I => "i",
            Self::J => "j",
            Self::K => "k",
            Self::L => "l",
            Self::M => "m",
            Self::N => "n",
            Self::O => "o",
            Self::P => "p",
            Self::Q => "q",
            Self::R => "r",
            Self::S => "s",
            Self::T => "t",
            Self::U => "u",
            Self::V => "v",
            Self::W => "w",
            Self::X => "x",
            Self::Y => "y",
            Self::Z => "z",
            Self::Digit0 => "0",
            Self::Digit1 => "1",
            Self::Digit2 => "2",
            Self::Digit3 => "3",
            Self::Digit4 => "4",
            Self::Digit5 => "5",
            Self::Digit6 => "6",
            Self::Digit7 => "7",
            Self::Digit8 => "8",
            Self::Digit9 => "9",
            Self::Enter => "enter",
            Self::Backspace => "backspace",
            Self::Delete => "del",
            Self::Comma => ",",
            Self::Period => ".",
            Self::Slash => "/",
        }
    }

    /// Whether the key types a character: a letter, a digit or a punctuation mark.
    pub const fn is_character(self) -> bool {
        !matches!(self, Self::Enter | Self::Backspace | Self::Delete)
    }
}

/// A keyboard shortcut: a [`Key`] with the modifiers held while it is pressed. In the schema it is
/// the string Filament's key bindings use, with Mousetrap's names: the modifiers in the order `mod`,
/// `alt`, `shift`, then the key, joined by `+`, as `mod+shift+p`. `mod` is ⌘ on Apple devices and
/// Ctrl elsewhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(test, derive(TS), ts(type = "string"))]
pub struct KeyBinding {
    primary: bool,
    alt: bool,
    shift: bool,
    key: Key,
}

/// ```
/// use halogen_schema::{Key, KeyBinding};
///
/// assert_eq!(KeyBinding::primary(Key::S).to_string(), "mod+s");
/// assert_eq!(KeyBinding::primary(Key::P).shift().to_string(), "mod+shift+p");
/// assert_eq!(KeyBinding::new(Key::A).to_string(), "a");
/// ```
impl KeyBinding {
    /// `key` alone, such as `a`. A shortcut of a character key alone is a single-key shortcut,
    /// which each user can turn off (WCAG 2.1.4), and which doesn't run while the focus is in a field.
    pub const fn new(key: Key) -> Self {
        Self {
            primary: false,
            alt: false,
            shift: false,
            key,
        }
    }

    /// `key` with the platform's primary modifier, ⌘ on Apple devices and Ctrl elsewhere, such as
    /// `mod+s`.
    pub const fn primary(key: Key) -> Self {
        Self {
            primary: true,
            ..Self::new(key)
        }
    }

    /// The shortcut with Alt, ⌥ on Apple devices, held too.
    pub const fn alt(self) -> Self {
        Self { alt: true, ..self }
    }

    /// The shortcut with Shift held too.
    pub const fn shift(self) -> Self {
        Self { shift: true, ..self }
    }

    /// The key that the shortcut presses.
    pub const fn key(self) -> Key {
        self.key
    }

    /// Whether the shortcut presses one character key without ⌘, Ctrl or Alt, which WCAG 2.1.4
    /// lets each user turn off. Shift still types a character, so `shift+a` is one too.
    pub const fn is_single_key(self) -> bool {
        !self.primary && !self.alt && self.key.is_character()
    }

    /// Whether the shortcut has a modifier other than Shift.
    pub const fn has_modifier(self) -> bool {
        self.primary || self.alt
    }
}

impl fmt::Display for KeyBinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (held, name) in [(self.primary, "mod+"), (self.alt, "alt+"), (self.shift, "shift+")] {
            if held {
                f.write_str(name)?;
            }
        }
        f.write_str(self.key.name())
    }
}

/// Why a string isn't a [`KeyBinding`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyBindingError(String);

impl fmt::Display for KeyBindingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}` isn't a key binding, such as `mod+shift+p`", self.0)
    }
}

impl std::error::Error for KeyBindingError {}

impl FromStr for KeyBinding {
    type Err = KeyBindingError;

    fn from_str(binding: &str) -> Result<Self, Self::Err> {
        let error = || KeyBindingError(binding.to_owned());
        let mut parts = binding.split('+');
        let name = parts.next_back().ok_or_else(error)?;
        let key = Key::ALL.into_iter().find(|key| key.name() == name).ok_or_else(error)?;
        let mut modifiers = parts.peekable();
        let parsed = Self {
            primary: modifiers.next_if_eq(&"mod").is_some(),
            alt: modifiers.next_if_eq(&"alt").is_some(),
            shift: modifiers.next_if_eq(&"shift").is_some(),
            key,
        };
        match modifiers.next() {
            Some(_) => Err(error()),
            None => Ok(parsed),
        }
    }
}

impl Serialize for KeyBinding {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for KeyBinding {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?.parse().map_err(de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::tests::round_trip;

    #[test]
    fn a_binding_is_its_mousetrap_string() {
        assert_eq!(round_trip(KeyBinding::primary(Key::S)), json!("mod+s"));
        assert_eq!(round_trip(KeyBinding::primary(Key::P).shift()), json!("mod+shift+p"));
        assert_eq!(
            round_trip(KeyBinding::new(Key::Digit1).shift().alt()),
            json!("alt+shift+1")
        );
        assert_eq!(round_trip(KeyBinding::new(Key::A)), json!("a"));
        assert_eq!(round_trip(KeyBinding::primary(Key::Enter)), json!("mod+enter"));
        assert_eq!(round_trip(KeyBinding::new(Key::Slash).shift()), json!("shift+/"));
    }

    #[test]
    fn every_key_parses_by_its_name() {
        for key in Key::ALL {
            let binding = KeyBinding::primary(key).alt().shift();
            assert_eq!(binding.to_string().parse(), Ok(binding));
        }
    }

    #[test]
    fn a_string_out_of_order_or_unknown_is_no_binding() {
        for binding in [
            "",
            "mod",
            "shift+mod+s",
            "mod+mod+s",
            "ctrl+s",
            "mod+F1",
            "S",
            "mod+",
            "+s",
        ] {
            assert_eq!(
                binding.parse::<KeyBinding>(),
                Err(KeyBindingError(binding.into())),
                "{binding}"
            );
        }
        assert!(serde_json::from_value::<KeyBinding>(json!("command+s")).is_err());
    }

    #[test]
    fn a_character_key_without_mod_or_alt_is_a_single_key_shortcut() {
        assert!(KeyBinding::new(Key::A).is_single_key());
        assert!(KeyBinding::new(Key::A).shift().is_single_key());
        assert!(!KeyBinding::primary(Key::A).is_single_key());
        assert!(!KeyBinding::new(Key::A).alt().is_single_key());
        assert!(!KeyBinding::new(Key::Enter).is_single_key());
    }
}
