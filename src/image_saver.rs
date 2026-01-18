/// Image saving module.
/// Saves DIB format images as PNG files.
use chrono::Local;
use image::{ImageBuffer, Rgb};
use std::fs;
use std::path::Path;

/// Saves a DIB format image as PNG.
///
/// # Arguments
/// * `image_data` - DIB format image data (header + BGR24-bit pixel data)
/// * `width` - Image width
/// * `height` - Image height
/// * `directory` - Save destination directory
/// * `prefix` - Filename prefix
///
/// # Returns
/// * `Ok(String)` - Path to the saved file
/// * `Err(String)` - Error message
pub fn save_screenshot_as_png(
    image_data: &[u8],
    width: u32,
    height: u32,
    directory: &str,
    prefix: &str,
) -> Result<String, String> {
    // Check if directory exists
    if !Path::new(directory).exists() {
        // Create directory
        fs::create_dir_all(directory).map_err(|e| format!("Failed to create directory: {}", e))?;
    }

    // DIB header size (BITMAPINFOHEADER: 40 bytes)
    const DIB_HEADER_SIZE: usize = 40;

    // Skip header and get pixel data
    if image_data.len() < DIB_HEADER_SIZE {
        return Err("Image data is invalid".to_string());
    }

    let pixel_data = &image_data[DIB_HEADER_SIZE..];

    // Bytes per row (4-byte boundary aligned)
    let row_bytes = (((width * 3).div_ceil(4)) * 4) as usize;
    let width_usize = width as usize;
    let height_usize = height as usize;

    // Create flat RGB array ignoring padding (top-down)
    let mut rgb = vec![0u8; width_usize * height_usize * 3];

    for y in 0..height_usize {
        // DIB is bottom-up, so reverse source Y
        let src_y = height_usize.saturating_sub(1).saturating_sub(y);
        let src_row = src_y * row_bytes;
        let dst_row = y * width_usize * 3;

        for x in 0..width_usize {
            let src = src_row + x * 3;
            let dst = dst_row + x * 3;
            if src + 3 <= pixel_data.len() && dst + 3 <= rgb.len() {
                // BGR -> RGB
                rgb[dst] = pixel_data[src + 2];
                rgb[dst + 1] = pixel_data[src + 1];
                rgb[dst + 2] = pixel_data[src];
            }
        }
    }

    // Build ImageBuffer and save as PNG
    let img_buffer: ImageBuffer<Rgb<u8>, Vec<u8>> = ImageBuffer::from_raw(width, height, rgb)
        .ok_or_else(|| "Failed to generate image buffer".to_string())?;

    // Generate timestamp (YYYYMMDD_hhmmss)
    let now = Local::now();
    let timestamp = now.format("%Y%m%d_%H%M%S").to_string();

    // Generate file path
    let file_path = format!("{}/{}{}.png", directory, prefix, timestamp);

    // Save as PNG
    img_buffer
        .save(&file_path)
        .map_err(|e| format!("Failed to save PNG: {}", e))?;

    Ok(file_path)
}

/// Validates filename prefix in the save path.
///
/// # Arguments
/// * `save_path` - Save path string (e.g., "screenshots/cap" or "C:\Users\name\Downloads\hoge")
///
/// # Returns
/// * `Ok((String, String))` - (directory, prefix)
/// * `Err(String)` - Error message
pub fn parse_save_path(save_path: &str) -> Result<(String, String), String> {
    use std::path::Path;

    // Normalize path: convert \ to /
    let normalized = save_path.replace('\\', "/");

    // Split by last /
    if let Some(last_slash_pos) = normalized.rfind('/') {
        let directory_part = normalized[..last_slash_pos].to_string();
        let last_component = normalized[last_slash_pos + 1..].to_string();

        // Check if directory + last component exists as a directory
        let full_path = format!("{}/{}", directory_part, last_component);
        if Path::new(&full_path).is_dir() {
            // Directory exists → use default prefix
            return Ok((full_path, "snapshot_".to_string()));
        }

        // Directory doesn't exist, or last component is the prefix
        if !directory_part.is_empty() && !last_component.is_empty() {
            Ok((directory_part, last_component))
        } else if directory_part.is_empty() && !last_component.is_empty() {
            Ok(("/".to_string(), last_component))
        } else {
            Err("Invalid save path format".to_string())
        }
    } else {
        // No /, check if it exists as a directory
        if Path::new(&normalized).is_dir() {
            // Directory exists
            Ok((normalized, "snapshot_".to_string()))
        } else {
            // Only prefix, use current directory
            Ok((".".to_string(), normalized))
        }
    }
}
