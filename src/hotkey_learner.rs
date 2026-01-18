/// Hotkey learning module.
/// Records the combination of keys pressed by the user over 3 seconds and sets it as a hotkey.
use std::collections::HashSet;
use std::thread;
use std::time::{Duration, Instant};

#[link(name = "user32")]
extern "system" {
    fn GetAsyncKeyState(vkey: i32) -> i16;
}

/// Mapping of virtual key codes to key names
const KEY_NAMES: &[(i32, &str)] = &[
    (0x01, "LButton"),
    (0x02, "RButton"),
    (0x03, "Cancel"),
    (0x04, "MButton"),
    (0x05, "XButton1"),
    (0x06, "XButton2"),
    (0x08, "BackSpace"),
    (0x09, "Tab"),
    (0x0C, "Clear"),
    // (0x0D, "Return"), - Avoid false detections
    (0x10, "Shift"),
    (0x11, "Control"),
    (0x12, "Menu"), // Alt
    (0x13, "Pause"),
    (0x14, "Capital"),
    (0x1B, "Escape"),
    (0x20, "Space"),
    (0x21, "PageUp"),
    (0x22, "PageDown"),
    (0x23, "End"),
    (0x24, "Home"),
    (0x25, "Left"),
    (0x26, "Up"),
    (0x27, "Right"),
    (0x28, "Down"),
    (0x29, "Select"),
    (0x2A, "Print"),
    (0x2B, "Execute"),
    (0x2C, "PrintScreen"),
    (0x2D, "Insert"),
    (0x2E, "Delete"),
    (0x2F, "Help"),
    (0x30, "0"),
    (0x31, "1"),
    (0x32, "2"),
    (0x33, "3"),
    (0x34, "4"),
    (0x35, "5"),
    (0x36, "6"),
    (0x37, "7"),
    (0x38, "8"),
    (0x39, "9"),
    (0x41, "A"),
    (0x42, "B"),
    (0x43, "C"),
    (0x44, "D"),
    (0x45, "E"),
    (0x46, "F"),
    (0x47, "G"),
    (0x48, "H"),
    (0x49, "I"),
    (0x4A, "J"),
    (0x4B, "K"),
    (0x4C, "L"),
    (0x4D, "M"),
    (0x4E, "N"),
    (0x4F, "O"),
    (0x50, "P"),
    (0x51, "Q"),
    (0x52, "R"),
    (0x53, "S"),
    (0x54, "T"),
    (0x55, "U"),
    (0x56, "V"),
    (0x57, "W"),
    (0x58, "X"),
    (0x59, "Y"),
    (0x5A, "Z"),
    (0x5B, "LWin"),
    (0x5C, "RWin"),
    (0x5D, "Apps"),
    (0x60, "Numpad0"),
    (0x61, "Numpad1"),
    (0x62, "Numpad2"),
    (0x63, "Numpad3"),
    (0x64, "Numpad4"),
    (0x65, "Numpad5"),
    (0x66, "Numpad6"),
    (0x67, "Numpad7"),
    (0x68, "Numpad8"),
    (0x69, "Numpad9"),
    (0x6A, "Multiply"),
    (0x6B, "Add"),
    (0x6C, "Separator"),
    (0x6D, "Subtract"),
    (0x6E, "Decimal"),
    (0x6F, "Divide"),
    (0x70, "F1"),
    (0x71, "F2"),
    (0x72, "F3"),
    (0x73, "F4"),
    (0x74, "F5"),
    (0x75, "F6"),
    (0x76, "F7"),
    (0x77, "F8"),
    (0x78, "F9"),
    (0x79, "F10"),
    (0x7A, "F11"),
    (0x7B, "F12"),
    // (0xA0, "LShift"), - Don't distinguish L/R
    // (0xA1, "RShift"), - Don't distinguish L/R
    // (0xA2, "LControl"), - Don't distinguish L/R
    // (0xA3, "RControl"), - Don't distinguish L/R
    // (0xA4, "LAlt"), - Don't distinguish L/R
    // (0xA5, "RAlt"), - Don't distinguish L/R
];

/// Check if a virtual key code is currently pressed
fn is_key_pressed(vkey: i32) -> bool {
    unsafe { (GetAsyncKeyState(vkey) as u16) & 0x8000 != 0 }
}

/// Get the key name for a virtual key code
fn get_key_name(vkey: i32) -> String {
    KEY_NAMES
        .iter()
        .find(|(code, _)| *code == vkey)
        .map(|(_, name)| name.to_string())
        .unwrap_or_else(|| format!("0x{:02X}", vkey))
}

/// Parses a hotkey combo string and converts it to virtual key codes.
/// Example: "Shift + F10" -> vec![0x10, 0x79]
pub fn parse_hotkey_combo(combo: &str) -> Result<Vec<i32>, String> {
    if combo.trim().is_empty() {
        return Err("Hotkey string is empty".to_string());
    }

    // Normalize '+' separators to spaces and tokenize
    let normalized = combo.replace('+', " ");
    let mut tokens: Vec<String> = normalized
        .split_whitespace()
        .map(|s| s.trim().to_uppercase())
        .collect();

    if tokens.is_empty() {
        return Err("Hotkey is not recognized".to_string());
    }

    // Normalize synonyms (Ctrl/Alt/Win, etc.)
    for t in &mut tokens {
        match t.as_str() {
            "CTRL" | "CTL" => *t = "CONTROL".to_string(),
            "ALT" => *t = "MENU".to_string(),
            "WINDOWS" | "WIN" => *t = "LWIN".to_string(),
            "PRINTSCREEN" | "PRTSC" | "PRTSCR" => *t = "PRINTSCREEN".to_string(),
            _ => {}
        }
    }

    let mut result: Vec<i32> = Vec::new();
    let mut push_key = |vk: i32| {
        if !result.contains(&vk) {
            result.push(vk);
        }
    };

    for t in tokens {
        // Exclude Enter/Return
        if t == "RETURN" || t == "ENTER" {
            return Err("Return/Enter cannot be used as a hotkey".to_string());
        }

        // F1..F24
        if let Some(num_str) = t.strip_prefix('F') {
            if let Ok(n) = num_str.parse::<u8>() {
                if (1..=24).contains(&n) {
                    push_key(0x70 + (n as i32 - 1));
                    continue;
                }
            }
        }

        // A..Z
        if t.len() == 1 {
            let ch = t.chars().next().unwrap();
            if ch.is_ascii_uppercase() {
                push_key(0x41 + (ch as i32 - 'A' as i32));
                continue;
            }
            if ch.is_ascii_digit() {
                push_key(0x30 + (ch as i32 - '0' as i32));
                continue;
            }
        }

        // Search from known names (case-insensitive)
        let mut matched = false;
        for (vk, name) in KEY_NAMES.iter() {
            if name.to_uppercase() == t {
                push_key(*vk);
                matched = true;
                break;
            }
        }

        if !matched {
            return Err(format!("Unknown key name: {}", t));
        }
    }

    if result.is_empty() {
        return Err("Hotkey is empty".to_string());
    }

    Ok(result)
}

/// Hotkey learning mode.
/// Prompts the user to press keys for 3 seconds and learns the combination pressed.
pub fn learn_hotkey() -> Vec<i32> {
    println!("======================================");
    println!("Hotkey Learning Mode");
    println!("======================================");
    println!("Press the keys you want to set as a hotkey for 3 seconds...");
    println!("(Multiple simultaneous key presses are supported)");
    println!("======================================");

    let start = Instant::now();
    let learning_duration = Duration::from_secs(3);
    let mut pressed_keys: HashSet<i32> = HashSet::new();

    // Monitor key input for 3 seconds
    loop {
        let elapsed = start.elapsed();
        if elapsed >= learning_duration {
            break;
        }

        // Check all virtual keys
        for (vkey, _) in KEY_NAMES {
            if is_key_pressed(*vkey) {
                pressed_keys.insert(*vkey);
            }
        }

        thread::sleep(Duration::from_millis(50));
    }

    // Learning complete
    if pressed_keys.is_empty() {
        println!("\nError: No keys were detected");
        println!("Please try again");
        return Vec::new();
    }

    // Display results
    println!("\nLearning complete!");
    println!("======================================");
    println!("Detected hotkey:");

    let mut sorted_keys: Vec<i32> = pressed_keys.iter().copied().collect();
    sorted_keys.sort();

    let key_names: Vec<String> = sorted_keys.iter().map(|&k| get_key_name(k)).collect();
    println!("{}", key_names.join(" + "));

    println!("======================================");
    println!("This key combination will be used as a hotkey");
    println!("Press the learned hotkey to capture screenshot...");
    println!("Press Esc to exit the program...");
    println!("======================================");

    sorted_keys
}
