/// Clipboard management module.
/// Copies image data to the Windows clipboard.
use std::ptr;

#[link(name = "user32")]
extern "system" {
    fn OpenClipboard(hwnd: *const u8) -> i32;
    fn CloseClipboard() -> i32;
    fn EmptyClipboard() -> i32;
    fn SetClipboardData(format: u32, hmem: *const u8) -> *const u8;
    fn GetLastError() -> u32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GlobalAlloc(flags: u32, size: usize) -> *const u8;
    fn GlobalLock(hmem: *const u8) -> *mut u8;
    fn GlobalUnlock(hmem: *const u8) -> i32;
}

// Clipboard format constants
// Why CF_DIB (and not a BMP file header):
// - The Windows clipboard expects image data in CF_DIB when pasting into common apps.
// - CF_DIB consists of the DIB Info Header (40 bytes) followed by pixel data only.
// - The BMP file header is for on-disk files and must NOT be included in CF_DIB.
// - Including a BMP file header in CF_DIB can lead to paste failures or misinterpretation.
const CF_DIB: u32 = 8; // Device Independent Bitmap

// GlobalAlloc flags
const GMEM_MOVEABLE: u32 = 0x0002;

/// Copies image data to the clipboard.
///
/// # Arguments
/// * `image_data` - Image data in BMP format
///
/// # Returns
/// * `Ok(())` - Success
/// * `Err(String)` - Error message
pub fn copy_image_to_clipboard(image_data: &[u8]) -> Result<(), String> {
    unsafe {
        // Open clipboard
        let open_result = OpenClipboard(ptr::null());
        if open_result == 0 {
            let err = GetLastError();
            return Err(format!("Failed to open clipboard (error code: {})", err));
        }

        // Clear clipboard
        let empty_result = EmptyClipboard();
        if empty_result == 0 {
            let err = GetLastError();
            CloseClipboard();
            return Err(format!("Failed to clear clipboard (error code: {})", err));
        }

        // Allocate global memory
        let global_handle = GlobalAlloc(GMEM_MOVEABLE, image_data.len());
        if global_handle.is_null() {
            let err = GetLastError();
            CloseClipboard();
            return Err(format!(
                "Failed to allocate global memory (error code: {})",
                err
            ));
        }

        // Lock memory
        let locked_ptr = GlobalLock(global_handle);
        if locked_ptr.is_null() {
            let err = GetLastError();
            CloseClipboard();
            return Err(format!("Failed to lock memory (error code: {})", err));
        }

        // Copy data
        ptr::copy_nonoverlapping(image_data.as_ptr(), locked_ptr, image_data.len());

        // Unlock memory
        GlobalUnlock(global_handle);

        // Set data to clipboard
        let result = SetClipboardData(CF_DIB, global_handle);
        if result.is_null() {
            let err = GetLastError();
            CloseClipboard();
            return Err(format!(
                "Failed to set data to clipboard (error code: {})",
                err
            ));
        }

        // Close clipboard
        if CloseClipboard() == 0 {
            let err = GetLastError();
            return Err(format!("Failed to close clipboard (error code: {})", err));
        }

        Ok(())
    }
}
