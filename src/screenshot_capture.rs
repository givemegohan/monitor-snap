/// Screenshot capture module.
/// Captures a screenshot of a specified area using Windows API.
use std::mem;

#[link(name = "user32")]
extern "system" {
    fn GetDC(hwnd: *const u8) -> *const u8;
    fn ReleaseDC(hwnd: *const u8, hdc: *const u8) -> i32;
    fn CreateCompatibleDC(hdc: *const u8) -> *const u8;
    fn DeleteDC(hdc: *const u8) -> i32;
    fn CreateCompatibleBitmap(hdc: *const u8, cx: i32, cy: i32) -> *const u8;
    fn SelectObject(hdc: *const u8, hgdiobj: *const u8) -> *const u8;
    fn DeleteObject(hgdiobj: *const u8) -> i32;
    fn BitBlt(
        hdc: *const u8,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        hdcsrc: *const u8,
        x1: i32,
        y1: i32,
        rop: u32,
    ) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn GetDIBits(
        hdc: *const u8,
        hbm: *const u8,
        start: u32,
        clines: u32,
        lpvbits: *mut u8,
        lpbmi: *mut BitmapInfo,
        usage: u32,
    ) -> i32;
}

#[repr(C)]
struct BitmapInfoHeader {
    bi_size: u32,
    bi_width: i32,
    bi_height: i32,
    bi_planes: u16,
    bi_bit_count: u16,
    bi_compression: u32,
    bi_size_image: u32,
    bi_xpels_per_meter: i32,
    bi_ypels_per_meter: i32,
    bi_clr_used: u32,
    bi_clr_important: u32,
}

#[repr(C)]
struct BitmapInfo {
    bmi_header: BitmapInfoHeader,
    bmi_colors: [u32; 1],
}

const SRCCOPY: u32 = 0x00CC0020;
const DIB_RGB_COLORS: u32 = 0;

/// Captures a screenshot of the specified area.
///
/// # Arguments
/// * `left` - Left coordinate of capture area
/// * `top` - Top coordinate of capture area
/// * `right` - Right coordinate of capture area
/// * `bottom` - Bottom coordinate of capture area
///
/// # Returns
/// * `Ok(Vec<u8>)` - Captured image data (BMP format)
/// * `Err(String)` - Error message
pub fn capture_monitor(left: i32, top: i32, right: i32, bottom: i32) -> Result<Vec<u8>, String> {
    let width = (right - left) as usize;
    let height = (bottom - top) as usize;

    if width == 0 || height == 0 {
        return Err("Invalid area size".to_string());
    }

    unsafe {
        // Get screen device context
        let screen_dc = GetDC(std::ptr::null());
        if screen_dc.is_null() {
            return Err("Failed to get screen DC".to_string());
        }

        // Create memory device context
        let mem_dc = CreateCompatibleDC(screen_dc);
        if mem_dc.is_null() {
            ReleaseDC(std::ptr::null(), screen_dc);
            return Err("Failed to create memory DC".to_string());
        }

        // Create compatible bitmap
        let hbitmap = CreateCompatibleBitmap(screen_dc, width as i32, height as i32);
        if hbitmap.is_null() {
            DeleteDC(mem_dc);
            ReleaseDC(std::ptr::null(), screen_dc);
            return Err("Failed to create bitmap".to_string());
        }

        // Select bitmap
        let old_bitmap = SelectObject(mem_dc, hbitmap);

        // Copy screen to memory DC
        let result = BitBlt(
            mem_dc,
            0,
            0,
            width as i32,
            height as i32,
            screen_dc,
            left,
            top,
            SRCCOPY,
        );

        if result == 0 {
            DeleteObject(old_bitmap);
            DeleteObject(hbitmap);
            DeleteDC(mem_dc);
            ReleaseDC(std::ptr::null(), screen_dc);
            return Err("BitBlt failed".to_string());
        }

        // Initialize bitmap info
        let mut bmp_info: BitmapInfo = mem::zeroed();
        bmp_info.bmi_header.bi_size = mem::size_of::<BitmapInfoHeader>() as u32;
        bmp_info.bmi_header.bi_width = width as i32;
        bmp_info.bmi_header.bi_height = height as i32; // Use positive value for GetDIBits
        bmp_info.bmi_header.bi_planes = 1;
        bmp_info.bmi_header.bi_bit_count = 24;
        bmp_info.bmi_header.bi_compression = 0; // BI_RGB

        let row_bytes = (width * 3).div_ceil(4) * 4; // Align to 4-byte boundary
        let buffer_size = row_bytes * height;
        let mut bitmap_data = vec![0u8; buffer_size];

        // Get bitmap data (returned in bottom-up format)
        let lines_read = GetDIBits(
            mem_dc,
            hbitmap,
            0,
            height as u32,
            bitmap_data.as_mut_ptr(),
            &mut bmp_info,
            DIB_RGB_COLORS,
        );

        // Clean up
        DeleteObject(old_bitmap);
        DeleteObject(hbitmap);
        DeleteDC(mem_dc);
        ReleaseDC(std::ptr::null(), screen_dc);

        if lines_read == 0 {
            return Err("Failed to get bitmap data".to_string());
        }

        // Output in BMP format
        let bmp_data = create_bmp_data(&bitmap_data, width, height, row_bytes)?;

        Ok(bmp_data)
    }
}

/// Creates BMP format data from bitmap data.
/// Uses DIB format (Info Header + Pixel Data) for clipboard
fn create_bmp_data(
    pixels: &[u8],
    width: usize,
    height: usize,
    _row_bytes: usize,
) -> Result<Vec<u8>, String> {
    // DIB format for clipboard:
    // - BMP Info Header (40 bytes)
    // - Pixel data (bottom-up format)

    let file_size = 40 + pixels.len();
    let mut bmp_data = Vec::with_capacity(file_size);

    // BMP Info Header
    bmp_data.extend_from_slice(&(40u32).to_le_bytes()); // Info Header size
    bmp_data.extend_from_slice(&(width as u32).to_le_bytes()); // Width
    bmp_data.extend_from_slice(&(height as i32).to_le_bytes()); // Height (positive = bottom-up)
    bmp_data.extend_from_slice(&(1u16).to_le_bytes()); // Planes
    bmp_data.extend_from_slice(&(24u16).to_le_bytes()); // Bits
    bmp_data.extend_from_slice(&[0u8; 4]); // Compression (0 = uncompressed)
    bmp_data.extend_from_slice(&[0u8; 4]); // Image size
    bmp_data.extend_from_slice(&[0u8; 4]); // X resolution
    bmp_data.extend_from_slice(&[0u8; 4]); // Y resolution
    bmp_data.extend_from_slice(&[0u8; 4]); // Colors used
    bmp_data.extend_from_slice(&[0u8; 4]); // Important colors

    // Add pixel data
    bmp_data.extend_from_slice(pixels);

    Ok(bmp_data)
}
