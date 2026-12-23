//! Persistent keyboard rebinding for `cube-app` (`cube_controls.txt`).

use minifb::Key;
use std::fs;
use std::path::Path;

pub const CONTROLS_FILE: &str = "cube_controls.txt";

#[derive(Debug, Clone, Copy)]
pub struct KeyBindings {
    pub jump: Key,
    pub dash: Key,
    pub spikes: Key,
    pub map: Key,
}

impl Default for KeyBindings {
    fn default() -> Self {
        Self {
            jump: Key::Z,
            dash: Key::X,
            spikes: Key::C,
            map: Key::Tab,
        }
    }
}

impl KeyBindings {
    pub fn labels(&self) -> [String; 4] {
        [
            key_label(self.jump).to_string(),
            key_label(self.dash).to_string(),
            key_label(self.spikes).to_string(),
            key_label(self.map).to_string(),
        ]
    }

    pub fn set_action(&mut self, action: u8, key: Key) {
        match action {
            0 => self.jump = key,
            1 => self.dash = key,
            2 => self.spikes = key,
            3 => self.map = key,
            _ => {}
        }
    }

    pub fn load(path: &Path) -> Self {
        let mut b = Self::default();
        let Ok(raw) = fs::read_to_string(path) else {
            return b;
        };
        for line in raw.lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let Some(key) = key_from_name(v.trim()) else {
                continue;
            };
            match k.trim() {
                "jump" => b.jump = key,
                "dash" => b.dash = key,
                "spikes" => b.spikes = key,
                "map" => b.map = key,
                _ => {}
            }
        }
        b
    }

    pub fn save(&self, path: &Path) {
        let text = format!(
            "jump={}\ndash={}\nspikes={}\nmap={}\n",
            key_label(self.jump),
            key_label(self.dash),
            key_label(self.spikes),
            key_label(self.map),
        );
        let _ = fs::write(path, text);
    }
}

pub fn key_label(k: Key) -> &'static str {
    match k {
        Key::A => "A",
        Key::B => "B",
        Key::C => "C",
        Key::D => "D",
        Key::E => "E",
        Key::F => "F",
        Key::G => "G",
        Key::H => "H",
        Key::I => "I",
        Key::J => "J",
        Key::K => "K",
        Key::L => "L",
        Key::M => "M",
        Key::N => "N",
        Key::O => "O",
        Key::P => "P",
        Key::Q => "Q",
        Key::R => "R",
        Key::S => "S",
        Key::T => "T",
        Key::U => "U",
        Key::V => "V",
        Key::W => "W",
        Key::X => "X",
        Key::Y => "Y",
        Key::Z => "Z",
        Key::Key0 => "0",
        Key::Key1 => "1",
        Key::Key2 => "2",
        Key::Key3 => "3",
        Key::Key4 => "4",
        Key::Key5 => "5",
        Key::Key6 => "6",
        Key::Key7 => "7",
        Key::Key8 => "8",
        Key::Key9 => "9",
        Key::Space => "Space",
        Key::Tab => "Tab",
        Key::LeftShift => "LShift",
        Key::RightShift => "RShift",
        Key::LeftCtrl => "LCtrl",
        Key::RightCtrl => "RCtrl",
        Key::LeftAlt => "LAlt",
        Key::RightAlt => "RAlt",
        Key::Up => "Up",
        Key::Down => "Down",
        Key::Left => "Left",
        Key::Right => "Right",
        Key::Comma => ",",
        Key::Period => ".",
        Key::Slash => "/",
        Key::Semicolon => ";",
        Key::Apostrophe => "'",
        Key::LeftBracket => "[",
        Key::RightBracket => "]",
        Key::Backspace => "Bksp",
        _ => "Key",
    }
}

pub fn key_from_name(s: &str) -> Option<Key> {
    Some(match s {
        "A" => Key::A,
        "B" => Key::B,
        "C" => Key::C,
        "D" => Key::D,
        "E" => Key::E,
        "F" => Key::F,
        "G" => Key::G,
        "H" => Key::H,
        "I" => Key::I,
        "J" => Key::J,
        "K" => Key::K,
        "L" => Key::L,
        "M" => Key::M,
        "N" => Key::N,
        "O" => Key::O,
        "P" => Key::P,
        "Q" => Key::Q,
        "R" => Key::R,
        "S" => Key::S,
        "T" => Key::T,
        "U" => Key::U,
        "V" => Key::V,
        "W" => Key::W,
        "X" => Key::X,
        "Y" => Key::Y,
        "Z" => Key::Z,
        "0" => Key::Key0,
        "1" => Key::Key1,
        "2" => Key::Key2,
        "3" => Key::Key3,
        "4" => Key::Key4,
        "5" => Key::Key5,
        "6" => Key::Key6,
        "7" => Key::Key7,
        "8" => Key::Key8,
        "9" => Key::Key9,
        "Space" => Key::Space,
        "Tab" => Key::Tab,
        "LShift" => Key::LeftShift,
        "RShift" => Key::RightShift,
        "LCtrl" => Key::LeftCtrl,
        "RCtrl" => Key::RightCtrl,
        "LAlt" => Key::LeftAlt,
        "RAlt" => Key::RightAlt,
        "Up" => Key::Up,
        "Down" => Key::Down,
        "Left" => Key::Left,
        "Right" => Key::Right,
        "," => Key::Comma,
        "." => Key::Period,
        "/" => Key::Slash,
        ";" => Key::Semicolon,
        "'" => Key::Apostrophe,
        "[" => Key::LeftBracket,
        "]" => Key::RightBracket,
        "Bksp" => Key::Backspace,
        _ => return None,
    })
}

pub fn is_rebindable_key(k: Key) -> bool {
    key_label(k) != "Key" && !matches!(k, Key::Enter | Key::Escape)
}
