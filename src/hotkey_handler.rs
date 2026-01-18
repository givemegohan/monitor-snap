/// Hotkey handler module.
/// Listens for global hotkeys and executes callbacks.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::Duration;

#[link(name = "user32")]
extern "system" {
    fn GetAsyncKeyState(vkey: i32) -> i16;
}

/// Checks if a key is currently pressed.
///
/// # Arguments
/// * `vkey` - Virtual key code to check
///
/// # Returns
/// * `true` - Key is pressed
/// * `false` - Key is not pressed
fn is_key_pressed(vkey: i32) -> bool {
    unsafe {
        let state = GetAsyncKeyState(vkey);
        // If the high bit is set, the key is pressed
        (state as u16) & 0x8000 != 0
    }
}

/// Sets up a listener for the default hotkey (F9).
/// Executes the specified callback when F9 is pressed.
///
/// # Arguments
/// * `callback` - Callback function to execute when hotkey is pressed
pub fn setup_hotkey_listener<F>(callback: F) -> mpsc::Receiver<()>
where
    F: Fn() + Send + 'static,
{
    let hotkey_keys = vec![0x78]; // F9
    setup_hotkey_listener_custom(hotkey_keys, callback)
}

/// Sets up a listener for custom hotkeys.
/// Executes the callback when all specified keys are pressed together.
///
/// # Arguments
/// * `hotkey_keys` - Vector of virtual key codes for the hotkey combination
/// * `callback` - Callback function to execute when hotkey is pressed
pub fn setup_hotkey_listener_custom<F>(hotkey_keys: Vec<i32>, callback: F) -> mpsc::Receiver<()>
where
    F: Fn() + Send + 'static,
{
    let running = Arc::new(AtomicBool::new(true));
    let running_clone = running.clone();
    let (tx, rx) = mpsc::channel();

    // Run hotkey listener in a separate thread
    let _listener_thread = thread::spawn(move || {
        println!("Hotkey listener started...");

        let mut prev_state = false;

        while running_clone.load(Ordering::Relaxed) {
            // Check if all hotkey keys are pressed
            let all_pressed = hotkey_keys.iter().all(|&key| is_key_pressed(key));

            // Check if key state changed
            if all_pressed && !prev_state {
                println!("Hotkey pressed");
                callback();
            }

            prev_state = all_pressed;

            // Sleep to reduce CPU usage
            thread::sleep(Duration::from_millis(50));
        }

        println!("Hotkey listener stopped");
    });

    // Thread to wait for Esc key to be pressed
    let running_clone2 = running.clone();
    let exit_tx = tx.clone();
    let _exit_thread = thread::spawn(move || {
        loop {
            if is_key_pressed(0x1B) {
                // Esc key
                println!("Esc key pressed. Exiting...");
                running_clone2.store(false, Ordering::Relaxed);
                thread::sleep(Duration::from_millis(300)); // Prevent duplicate key input
                let _ = exit_tx.send(());
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }
    });

    rx
}
