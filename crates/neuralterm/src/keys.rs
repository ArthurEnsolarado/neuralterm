//! Turns key presses into the bytes a terminal program expects.

use winit::keyboard::{Key, ModifiersState, NamedKey};

/// Bytes for one key press, or `None` when the key sends nothing.
pub fn encode(
    key: &Key,
    text: Option<&str>,
    mods: ModifiersState,
    app_cursor: bool,
) -> Option<Vec<u8>> {
    let (shift, ctrl, alt) = (mods.shift_key(), mods.control_key(), mods.alt_key());
    // xterm's modifier parameter.
    let param = 1 + u8::from(shift) + 2 * u8::from(alt) + 4 * u8::from(ctrl);

    // Arrows, Home and End.
    let cursor = |letter: char| {
        if param > 1 {
            format!("\x1b[1;{param}{letter}")
        } else if app_cursor {
            format!("\x1bO{letter}")
        } else {
            format!("\x1b[{letter}")
        }
    };
    // Insert, Delete, PageUp, PageDown, F5 and up.
    let tilde = |code: u8| {
        if param > 1 {
            format!("\x1b[{code};{param}~")
        } else {
            format!("\x1b[{code}~")
        }
    };
    // F1 to F4.
    let function = |letter: char| {
        if param > 1 {
            format!("\x1b[1;{param}{letter}")
        } else {
            format!("\x1bO{letter}")
        }
    };

    if let Key::Named(named) = key {
        let sequence = match named {
            NamedKey::Enter => "\r".to_owned(),
            NamedKey::Backspace if ctrl => "\x08".to_owned(),
            NamedKey::Backspace => "\x7f".to_owned(),
            NamedKey::Tab if shift => "\x1b[Z".to_owned(),
            NamedKey::Tab => "\t".to_owned(),
            NamedKey::Escape => "\x1b".to_owned(),
            NamedKey::Space if ctrl && !alt => "\0".to_owned(),
            NamedKey::ArrowUp => cursor('A'),
            NamedKey::ArrowDown => cursor('B'),
            NamedKey::ArrowRight => cursor('C'),
            NamedKey::ArrowLeft => cursor('D'),
            NamedKey::Home => cursor('H'),
            NamedKey::End => cursor('F'),
            NamedKey::Insert => tilde(2),
            NamedKey::Delete => tilde(3),
            NamedKey::PageUp => tilde(5),
            NamedKey::PageDown => tilde(6),
            NamedKey::F1 => function('P'),
            NamedKey::F2 => function('Q'),
            NamedKey::F3 => function('R'),
            NamedKey::F4 => function('S'),
            NamedKey::F5 => tilde(15),
            NamedKey::F6 => tilde(17),
            NamedKey::F7 => tilde(18),
            NamedKey::F8 => tilde(19),
            NamedKey::F9 => tilde(20),
            NamedKey::F10 => tilde(21),
            NamedKey::F11 => tilde(23),
            NamedKey::F12 => tilde(24),
            _ => return text.map(|text| text.as_bytes().to_vec()),
        };
        return Some(sequence.into_bytes());
    }

    // Ctrl + letter. Ctrl together with Alt is AltGr on many layouts, so it types text.
    if ctrl
        && !alt
        && let Key::Character(c) = key
        && let Some(byte) = c.chars().next().and_then(control_byte)
    {
        return Some(vec![byte]);
    }

    let text = text.filter(|text| !text.is_empty())?;
    let mut bytes = Vec::with_capacity(text.len() + 1);
    if alt && !ctrl {
        bytes.push(0x1b);
    }
    bytes.extend_from_slice(text.as_bytes());
    Some(bytes)
}

fn control_byte(c: char) -> Option<u8> {
    match c.to_ascii_lowercase() {
        c @ 'a'..='z' => Some(c as u8 - b'a' + 1),
        '[' => Some(0x1b),
        '\\' => Some(0x1c),
        ']' => Some(0x1d),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: ModifiersState = ModifiersState::empty();

    fn character(c: &str) -> Key {
        Key::Character(c.into())
    }

    #[test]
    fn plain_and_accented_text() {
        assert_eq!(
            encode(&character("a"), Some("a"), NONE, false),
            Some(b"a".to_vec())
        );
        assert_eq!(
            encode(&character("ã"), Some("ã"), NONE, false),
            Some("ã".as_bytes().to_vec())
        );
    }

    #[test]
    fn control_and_alt() {
        let ctrl = ModifiersState::CONTROL;
        assert_eq!(
            encode(&character("c"), Some("\u{3}"), ctrl, false),
            Some(vec![3])
        );
        assert_eq!(
            encode(&character("b"), Some("b"), ModifiersState::ALT, false),
            Some(b"\x1bb".to_vec())
        );
        // AltGr produces the character itself.
        assert_eq!(
            encode(
                &character("@"),
                Some("@"),
                ctrl | ModifiersState::ALT,
                false
            ),
            Some(b"@".to_vec())
        );
    }

    #[test]
    fn arrows_follow_the_cursor_mode() {
        let up = Key::Named(NamedKey::ArrowUp);
        assert_eq!(encode(&up, None, NONE, false), Some(b"\x1b[A".to_vec()));
        assert_eq!(encode(&up, None, NONE, true), Some(b"\x1bOA".to_vec()));
        assert_eq!(
            encode(&up, None, ModifiersState::CONTROL, true),
            Some(b"\x1b[1;5A".to_vec())
        );
    }

    #[test]
    fn modifier_keys_alone_send_nothing() {
        let shift = Key::Named(NamedKey::Shift);
        assert_eq!(encode(&shift, None, ModifiersState::SHIFT, false), None);
    }
}
