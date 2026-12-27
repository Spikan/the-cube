//! Persistent keyboard rebinding for `cube-app` (`cube_controls.txt`).

use std::fs;
use std::path::Path;
use winit::keyboard::KeyCode;

pub const CONTROLS_FILE: &str = "cube_controls.txt";

#[derive(Debug, Clone, Copy)]
pub struct KeyBindings {
    pub jump: KeyCode,
    pub dash: KeyCode,
    pub spikes: KeyCode,
    pub map: KeyCode,
}

impl Default for KeyBindings {
    fn default() -> Self {
        Self {
            jump: KeyCode::KeyZ,
            dash: KeyCode::KeyX,
            spikes: KeyCode::KeyC,
            map: KeyCode::Tab,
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

    pub fn set_action(&mut self, action: u8, key: KeyCode) {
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

pub fn key_label(k: KeyCode) -> &'static str {
    match k {
        KeyCode::KeyA => "A",
        KeyCode::KeyB => "B",
        KeyCode::KeyC => "C",
        KeyCode::KeyD => "D",
        KeyCode::KeyE => "E",
        KeyCode::KeyF => "F",
        KeyCode::KeyG => "G",
        KeyCode::KeyH => "H",
        KeyCode::KeyI => "I",
        KeyCode::KeyJ => "J",
        KeyCode::KeyK => "K",
        KeyCode::KeyL => "L",
        KeyCode::KeyM => "M",
        KeyCode::KeyN => "N",
        KeyCode::KeyO => "O",
        KeyCode::KeyP => "P",
        KeyCode::KeyQ => "Q",
        KeyCode::KeyR => "R",
        KeyCode::KeyS => "S",
        KeyCode::KeyT => "T",
        KeyCode::KeyU => "U",
        KeyCode::KeyV => "V",
        KeyCode::KeyW => "W",
        KeyCode::KeyX => "X",
        KeyCode::KeyY => "Y",
        KeyCode::KeyZ => "Z",
        KeyCode::Digit0 => "0",
        KeyCode::Digit1 => "1",
        KeyCode::Digit2 => "2",
        KeyCode::Digit3 => "3",
        KeyCode::Digit4 => "4",
        KeyCode::Digit5 => "5",
        KeyCode::Digit6 => "6",
        KeyCode::Digit7 => "7",
        KeyCode::Digit8 => "8",
        KeyCode::Digit9 => "9",
        KeyCode::Space => "Space",
        KeyCode::Tab => "Tab",
        KeyCode::ShiftLeft => "LShift",
        KeyCode::ShiftRight => "RShift",
        KeyCode::ControlLeft => "LCtrl",
        KeyCode::ControlRight => "RCtrl",
        KeyCode::AltLeft => "LAlt",
        KeyCode::AltRight => "RAlt",
        KeyCode::ArrowUp => "Up",
        KeyCode::ArrowDown => "Down",
        KeyCode::ArrowLeft => "Left",
        KeyCode::ArrowRight => "Right",
        KeyCode::Comma => ",",
        KeyCode::Period => ".",
        KeyCode::Slash => "/",
        KeyCode::Semicolon => ";",
        KeyCode::Quote => "'",
        KeyCode::BracketLeft => "[",
        KeyCode::BracketRight => "]",
        KeyCode::Backspace => "Bksp",
        _ => "Key",
    }
}

pub fn key_from_name(s: &str) -> Option<KeyCode> {
    Some(match s {
        "A" => KeyCode::KeyA,
        "B" => KeyCode::KeyB,
        "C" => KeyCode::KeyC,
        "D" => KeyCode::KeyD,
        "E" => KeyCode::KeyE,
        "F" => KeyCode::KeyF,
        "G" => KeyCode::KeyG,
        "H" => KeyCode::KeyH,
        "I" => KeyCode::KeyI,
        "J" => KeyCode::KeyJ,
        "K" => KeyCode::KeyK,
        "L" => KeyCode::KeyL,
        "M" => KeyCode::KeyM,
        "N" => KeyCode::KeyN,
        "O" => KeyCode::KeyO,
        "P" => KeyCode::KeyP,
        "Q" => KeyCode::KeyQ,
        "R" => KeyCode::KeyR,
        "S" => KeyCode::KeyS,
        "T" => KeyCode::KeyT,
        "U" => KeyCode::KeyU,
        "V" => KeyCode::KeyV,
        "W" => KeyCode::KeyW,
        "X" => KeyCode::KeyX,
        "Y" => KeyCode::KeyY,
        "Z" => KeyCode::KeyZ,
        "0" => KeyCode::Digit0,
        "1" => KeyCode::Digit1,
        "2" => KeyCode::Digit2,
        "3" => KeyCode::Digit3,
        "4" => KeyCode::Digit4,
        "5" => KeyCode::Digit5,
        "6" => KeyCode::Digit6,
        "7" => KeyCode::Digit7,
        "8" => KeyCode::Digit8,
        "9" => KeyCode::Digit9,
        "Space" => KeyCode::Space,
        "Tab" => KeyCode::Tab,
        "LShift" => KeyCode::ShiftLeft,
        "RShift" => KeyCode::ShiftRight,
        "LCtrl" => KeyCode::ControlLeft,
        "RCtrl" => KeyCode::ControlRight,
        "LAlt" => KeyCode::AltLeft,
        "RAlt" => KeyCode::AltRight,
        "Up" => KeyCode::ArrowUp,
        "Down" => KeyCode::ArrowDown,
        "Left" => KeyCode::ArrowLeft,
        "Right" => KeyCode::ArrowRight,
        "," => KeyCode::Comma,
        "." => KeyCode::Period,
        "/" => KeyCode::Slash,
        ";" => KeyCode::Semicolon,
        "'" => KeyCode::Quote,
        "[" => KeyCode::BracketLeft,
        "]" => KeyCode::BracketRight,
        "Bksp" => KeyCode::Backspace,
        _ => return None,
    })
}

pub fn is_rebindable_key(k: KeyCode) -> bool {
    key_label(k) != "Key" && !matches!(k, KeyCode::Enter | KeyCode::Escape)
}
