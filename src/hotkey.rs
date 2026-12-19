use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyManager,
};

/// Registra el hotkey global `spec` (ej. `"cmd+shift+k"`).
///
/// Devuelve el manager (que hay que mantener vivo) y el id del hotkey, o `None`
/// si no se pudo registrar (no es fatal: la app sigue andando sin hotkey global).
pub fn register_hotkey(spec: &str) -> (Option<GlobalHotKeyManager>, Option<u32>) {
    let manager = match GlobalHotKeyManager::new() {
        Ok(m) => m,
        Err(e) => {
            eprintln!("[goto] no se pudo crear el manager de hotkeys: {e:?}");
            return (None, None);
        }
    };
    let Some((mods, code)) = parse_hotkey(spec) else {
        eprintln!("[goto] hotkey no reconocido: '{spec}'");
        return (Some(manager), None);
    };
    let hotkey = HotKey::new(Some(mods), code);
    let id = hotkey.id();
    match manager.register(hotkey) {
        Ok(()) => {
            eprintln!("[goto] hotkey global registrado: {spec}");
            (Some(manager), Some(id))
        }
        Err(e) => {
            eprintln!("[goto] no se pudo registrar el hotkey '{spec}': {e:?}");
            (Some(manager), None)
        }
    }
}

fn parse_hotkey(spec: &str) -> Option<(Modifiers, Code)> {
    let mut mods = Modifiers::empty();
    let mut code = None;
    for part in spec.split('+').map(|s| s.trim().to_ascii_lowercase()) {
        match part.as_str() {
            "cmd" | "command" | "super" | "win" => mods |= Modifiers::SUPER,
            "alt" | "option" => mods |= Modifiers::ALT,
            "shift" => mods |= Modifiers::SHIFT,
            "ctrl" | "control" => mods |= Modifiers::CONTROL,
            "space" => code = Some(Code::Space),
            "enter" | "return" => code = Some(Code::Enter),
            "esc" | "escape" => code = Some(Code::Escape),
            "tab" => code = Some(Code::Tab),
            "backspace" => code = Some(Code::Backspace),
            _ => {
                let mut chars = part.chars();
                if let Some(c) = chars.next() {
                    if chars.next().is_none() {
                        code = letter_to_code(c);
                    }
                }
            }
        }
    }
    Some((mods, code?))
}

fn letter_to_code(c: char) -> Option<Code> {
    match c.to_ascii_lowercase() {
        'a' => Some(Code::KeyA),
        'b' => Some(Code::KeyB),
        'c' => Some(Code::KeyC),
        'd' => Some(Code::KeyD),
        'e' => Some(Code::KeyE),
        'f' => Some(Code::KeyF),
        'g' => Some(Code::KeyG),
        'h' => Some(Code::KeyH),
        'i' => Some(Code::KeyI),
        'j' => Some(Code::KeyJ),
        'k' => Some(Code::KeyK),
        'l' => Some(Code::KeyL),
        'm' => Some(Code::KeyM),
        'n' => Some(Code::KeyN),
        'o' => Some(Code::KeyO),
        'p' => Some(Code::KeyP),
        'q' => Some(Code::KeyQ),
        'r' => Some(Code::KeyR),
        's' => Some(Code::KeyS),
        't' => Some(Code::KeyT),
        'u' => Some(Code::KeyU),
        'v' => Some(Code::KeyV),
        'w' => Some(Code::KeyW),
        'x' => Some(Code::KeyX),
        'y' => Some(Code::KeyY),
        'z' => Some(Code::KeyZ),
        '0' => Some(Code::Digit0),
        '1' => Some(Code::Digit1),
        '2' => Some(Code::Digit2),
        '3' => Some(Code::Digit3),
        '4' => Some(Code::Digit4),
        '5' => Some(Code::Digit5),
        '6' => Some(Code::Digit6),
        '7' => Some(Code::Digit7),
        '8' => Some(Code::Digit8),
        '9' => Some(Code::Digit9),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use global_hotkey::hotkey::{Code, Modifiers};

    #[test]
    fn parses_cmd_shift_k() {
        let (mods, code) = parse_hotkey("cmd+shift+k").unwrap();
        assert_eq!(mods, Modifiers::SUPER | Modifiers::SHIFT);
        assert_eq!(code, Code::KeyK);
    }

    #[test]
    fn parses_ctrl_alt_space() {
        let (mods, code) = parse_hotkey("ctrl+alt+space").unwrap();
        assert_eq!(mods, Modifiers::CONTROL | Modifiers::ALT);
        assert_eq!(code, Code::Space);
    }

    #[test]
    fn aliases_work() {
        let (mods, code) = parse_hotkey("command+option+enter").unwrap();
        assert_eq!(mods, Modifiers::SUPER | Modifiers::ALT);
        assert_eq!(code, Code::Enter);
    }

    #[test]
    fn rejects_missing_key() {
        assert!(parse_hotkey("cmd+shift").is_none());
    }

    #[test]
    fn maps_letters_and_digits() {
        assert_eq!(letter_to_code('k'), Some(Code::KeyK));
        assert_eq!(letter_to_code('Z'), Some(Code::KeyZ));
        assert_eq!(letter_to_code('9'), Some(Code::Digit9));
        assert_eq!(letter_to_code('!'), None);
    }
}
