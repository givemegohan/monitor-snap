/// Monitor information module.
/// Retrieves information about connected monitors using Windows API.
use std::mem;
use std::sync::{Arc, Mutex};

#[repr(C)]
struct MonitorInfoEx {
    cbsize: u32,
    // rcMonitor (RECT)
    monitor_left: i32,
    monitor_top: i32,
    monitor_right: i32,
    monitor_bottom: i32,
    // rcWork (RECT) - Work area
    work_left: i32,
    work_top: i32,
    work_right: i32,
    work_bottom: i32,
    // Flags and name
    flags: u32,
    device_name: [u16; 32],
}

#[link(name = "user32")]
extern "system" {
    fn EnumDisplayMonitors(
        hdc: *const u8,
        clip_rect: *const u8,
        callback: extern "system" fn(*const u8, *const u8, *const u8, i64) -> i32,
        data: i64,
    ) -> i32;

    fn GetMonitorInfoW(monitor: *const u8, info: *mut MonitorInfoEx) -> i32;

    fn GetSystemMetrics(index: i32) -> i32;
}

// GetSystemMetrics index
const SM_CMONITORS: i32 = 80; // Monitor count

/// Structure to hold monitor information
#[derive(Debug, Clone)]
pub struct MonitorInfo {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    pub name: String,
}

impl MonitorInfo {
    /// Get monitor width
    pub fn width(&self) -> i32 {
        self.right - self.left
    }

    /// Get monitor height
    pub fn height(&self) -> i32 {
        self.bottom - self.top
    }
}

/// Retrieves all connected monitor information.
pub fn get_all_monitors() -> Vec<MonitorInfo> {
    unsafe {
        // Check monitor count with GetSystemMetrics (kept for compatibility)
        let _monitor_count = GetSystemMetrics(SM_CMONITORS);
    }

    let monitors: Arc<Mutex<Vec<MonitorInfo>>> = Arc::new(Mutex::new(Vec::new()));
    let monitors_clone = Arc::clone(&monitors);

    unsafe {
        extern "system" fn enum_callback(
            monitor: *const u8,
            _hdc: *const u8,
            _rect: *const u8,
            data: i64,
        ) -> i32 {
            let monitors_ptr = data as *mut Arc<Mutex<Vec<MonitorInfo>>>;
            if monitors_ptr.is_null() {
                return 0;
            }

            let monitors = unsafe { &*monitors_ptr };
            let mut info: MonitorInfoEx = unsafe { mem::zeroed() };
            info.cbsize = mem::size_of::<MonitorInfoEx>() as u32;

            let info_result = unsafe { GetMonitorInfoW(monitor, &mut info) };

            if info_result == 0 {
                return 1;
            }

            // Convert monitor name from utf16 to string
            let name_end = info.device_name.iter().position(|&c| c == 0).unwrap_or(32);
            let name = String::from_utf16_lossy(&info.device_name[..name_end]).to_string();

            let monitor_info = MonitorInfo {
                left: info.monitor_left,
                top: info.monitor_top,
                right: info.monitor_right,
                bottom: info.monitor_bottom,
                name,
            };

            if let Ok(mut mons) = monitors.lock() {
                mons.push(monitor_info);
            }

            1
        }

        let monitors_ptr = &monitors_clone as *const Arc<Mutex<Vec<MonitorInfo>>>
            as *mut Arc<Mutex<Vec<MonitorInfo>>> as i64;
        let _enum_result = EnumDisplayMonitors(
            std::ptr::null(),
            std::ptr::null(),
            enum_callback,
            monitors_ptr,
        );
    }

    // Unwrap and take ownership
    match Arc::try_unwrap(monitors_clone) {
        Ok(mutex) => mutex.into_inner().unwrap_or_default(),
        Err(arc) => arc.lock().unwrap().clone(),
    }
}

/// Logs all monitor information.
pub fn print_monitors() {
    let monitors = get_all_monitors();
    println!("======================================");
    println!("Connected monitor information:");
    println!("======================================");

    for (index, monitor) in monitors.iter().enumerate() {
        let label = if index == 0 { "Primary" } else { "Secondary" };
        println!("{} monitor #{}", label, index);
        println!("  Name: {}", monitor.name);
        println!(
            "  Coordinates: ({}, {}) - ({}, {})",
            monitor.left, monitor.top, monitor.right, monitor.bottom
        );
        println!("  Size: {}x{}", monitor.width(), monitor.height());
        println!();
    }

    if monitors.is_empty() {
        println!("No monitors detected");
    }
}
