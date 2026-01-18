use clap::Parser;
use std::sync::{Arc, Mutex};

mod clipboard_manager;
mod hotkey_handler;
mod hotkey_learner;
mod image_saver;
mod monitor_info;
mod screenshot_capture;

use clipboard_manager::copy_image_to_clipboard;
use hotkey_handler::{setup_hotkey_listener, setup_hotkey_listener_custom};
use hotkey_learner::{learn_hotkey, parse_hotkey_combo};
use image_saver::{parse_save_path, save_screenshot_as_png};
use monitor_info::{get_all_monitors, print_monitors};
use screenshot_capture::capture_monitor;

/// Screenshot capture tool for Windows
#[derive(Parser, Debug)]
#[command(
    name = "monitor-snap",
    version,
    about = "Capture monitor screenshots and copy to clipboard with hotkey",
    long_about = "Monitor-focused screenshot tool for Windows\n\nNote: monitor indices — #0 = Primary, #1 = Secondary.\n\nExamples:\n  monitor-snap              # Capture secondary monitor (#1)\n  monitor-snap --monitor 0  # Capture primary monitor (#0)\n  monitor-snap --monitor 1  # Capture secondary monitor (#1)\n  monitor-snap --learn-hotkey  # Learn hotkey mode\n  monitor-snap --hotkey \"Shift + F10\"  # Specify hotkey directly"
)]
struct Args {
    /// Monitor index to capture (0 = Primary, 1 = Secondary, etc.)
    #[arg(short, long, value_name = "NUMBER", default_value = "1")]
    monitor: usize,

    /// Enable hotkey learning mode
    #[arg(long)]
    learn_hotkey: bool,

    /// Specify hotkey directly (e.g., "Shift + F10")
    #[arg(long, value_name = "COMBO")]
    hotkey: Option<String>,

    /// Directory and prefix for saving PNG files (e.g., "screenshots/cap")
    #[arg(long, value_name = "PATH")]
    save: Option<String>,
}

/// Captures a monitor by index and copies it to the clipboard.
/// If the monitor is available, the screenshot is copied to the clipboard in DIB format.
/// If save_path is specified, the image is also saved as PNG.
fn capture_monitor_by_index(monitor_index: usize, save_path: Option<&str>) {
    let monitors = get_all_monitors();

    if monitor_index >= monitors.len() {
        eprintln!("Monitor #{} not found!", monitor_index);
        println!("Connected monitors:");
        print_monitors();
        return;
    }

    let monitor = &monitors[monitor_index];
    println!(
        "Capturing: Monitor #{} - {} ({} x {})",
        monitor_index,
        monitor.name,
        monitor.width(),
        monitor.height()
    );
    println!(
        "Capture area: ({}, {}) - ({}, {})",
        monitor.left, monitor.top, monitor.right, monitor.bottom
    );

    // Capture screenshot
    match capture_monitor(monitor.left, monitor.top, monitor.right, monitor.bottom) {
        Ok(image_data) => {
            // Save as PNG if path is provided
            if let Some(path) = save_path {
                // Parse and save PNG
                match parse_save_path(path) {
                    Ok((directory, prefix)) => {
                        match save_screenshot_as_png(
                            &image_data,
                            monitor.width() as u32,
                            monitor.height() as u32,
                            &directory,
                            &prefix,
                        ) {
                            Ok(file_path) => {
                                println!("Screenshot saved as PNG: {}", file_path);
                            }
                            Err(e) => eprintln!("Failed to save PNG: {}", e),
                        }
                    }
                    Err(e) => eprintln!("Failed to parse save path: {}", e),
                }
            }

            // Copy to clipboard
            match copy_image_to_clipboard(&image_data) {
                Ok(_) => println!("Screenshot copied to clipboard!"),
                Err(e) => eprintln!("Failed to copy to clipboard: {}", e),
            }
        }
        Err(e) => eprintln!("Failed to capture screenshot: {}", e),
    }
}

/// Main entry point.
/// Listens for the default hotkey (F9) and captures a screenshot from the specified monitor,
/// then copies it to the clipboard.
fn main() {
    // Parse command-line arguments
    let args = Args::parse();

    // If hotkey is specified directly
    if let Some(combo) = &args.hotkey {
        let keys = match parse_hotkey_combo(combo) {
            Ok(k) => k,
            Err(e) => {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        };

        let monitor_index = args.monitor;
        let monitors = get_all_monitors();
        if monitor_index >= monitors.len() {
            eprintln!("Error: Monitor #{} not found!", monitor_index);
            eprintln!("\nConnected monitors:");
            print_monitors();
            std::process::exit(1);
        }

        println!("=======================================");
        println!("Monitor Screenshot Capture Tool");
        println!("=======================================");
        println!("Target monitor: #{}", monitor_index);
        println!("Note: #0 = Primary, #1 = Secondary");
        println!("Hotkey: {}", combo);
        if let Some(save_path_str) = &args.save {
            if let Ok((dir, prefix)) = parse_save_path(save_path_str) {
                println!("Save location: {} (prefix: {})", dir, prefix);
            }
        }
        println!("Press the hotkey to capture screenshot...");
        println!("Press Esc to exit the program...");
        println!("=======================================");

        let monitor_index = Arc::new(Mutex::new(monitor_index));
        let monitor_index_clone = Arc::clone(&monitor_index);
        let save_path = args.save.clone().map(Arc::new);
        let save_path_clone = save_path.clone();
        let rx = setup_hotkey_listener_custom(keys, move || {
            let index = *monitor_index_clone.lock().unwrap();
            let path = save_path_clone.as_ref().map(|s| s.as_str());
            capture_monitor_by_index(index, path);
        });
        let _ = rx.recv();
        return;
    }

    // Hotkey learning mode
    if args.learn_hotkey {
        let monitor_index = args.monitor;
        let monitors = get_all_monitors();

        if monitor_index >= monitors.len() {
            eprintln!("Error: Monitor #{} not found!", monitor_index);
            eprintln!("\nConnected monitors:");
            print_monitors();
            std::process::exit(1);
        }

        // Learn hotkey
        let hotkey_keys = learn_hotkey();
        if hotkey_keys.is_empty() {
            std::process::exit(1);
        }

        println!("Target monitor: #{}", monitor_index);
        println!("Note: #0 = Primary, #1 = Secondary");
        if let Some(save_path_str) = &args.save {
            if let Ok((dir, prefix)) = parse_save_path(save_path_str) {
                println!("Save location: {} (prefix: {})", dir, prefix);
            }
        }

        let monitor_index = Arc::new(Mutex::new(monitor_index));
        let monitor_index_clone = Arc::clone(&monitor_index);
        let save_path = args.save.clone().map(Arc::new);
        let save_path_clone = save_path.clone();

        // Setup listener with learned hotkey
        let rx = setup_hotkey_listener_custom(hotkey_keys, move || {
            let index = *monitor_index_clone.lock().unwrap();
            let path = save_path_clone.as_ref().map(|s| s.as_str());
            capture_monitor_by_index(index, path);
        });

        // Wait for exit signal
        let _ = rx.recv();
        return;
    }

    // Normal mode
    let monitor_index = args.monitor;

    let monitors = get_all_monitors();
    if monitor_index >= monitors.len() {
        eprintln!("Error: Monitor #{} not found!", monitor_index);
        eprintln!("\nConnected monitors:");
        print_monitors();
        std::process::exit(1);
    }

    println!("=======================================");
    println!("Monitor Screenshot Capture Tool");
    println!("=======================================");
    println!("Target monitor: #{}", monitor_index);
    println!("Note: #0 = Primary, #1 = Secondary");
    if let Some(save_path_str) = &args.save {
        if let Ok((dir, prefix)) = parse_save_path(save_path_str) {
            println!("Save location: {} (prefix: {})", dir, prefix);
        }
    }
    println!("Press F9 to capture screenshot...");
    println!("Press Esc to exit the program...");
    println!("=======================================");

    // Wrap monitor index in Arc for use in closure
    let monitor_index = Arc::new(Mutex::new(monitor_index));
    let monitor_index_clone = Arc::clone(&monitor_index);
    let save_path = args.save.map(Arc::new);
    let save_path_clone = save_path.clone();

    // Setup hotkey listener
    let rx = setup_hotkey_listener(move || {
        let index = *monitor_index_clone.lock().unwrap();
        let path = save_path_clone.as_ref().map(|s| s.as_str());
        capture_monitor_by_index(index, path);
    });

    // Wait for exit signal
    let _ = rx.recv();
}
