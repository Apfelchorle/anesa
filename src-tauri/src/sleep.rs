//! Native half of sleep mode: slower torrents, moon-badged icons and a window out of the way.
//! The slower limit is applied to the running session only, so it is never written to settings.

#[cfg(desktop)]
use tauri::Manager;
use tauri::{image::Image, AppHandle, State};

use crate::settings::SettingsState;
use crate::torrent::TorrentState;
#[cfg(desktop)]
use crate::tray::TRAY_ID;

const SPEED_FACTOR: f64 = 0.01;
/// Used when the user has no limit, as 1% of unlimited would still be unlimited.
const UNLIMITED_BASE: f64 = 40.0;

fn sleeping_speed(configured: f64) -> f64 {
    let base = if configured > 0.0 && configured.is_finite() {
        configured
    } else {
        UNLIMITED_BASE
    };
    base * SPEED_FACTOR
}

#[cfg_attr(mobile, allow(dead_code))]
/// Draws a crescent moon on a dark disc into an RGBA buffer.
fn draw_moon(rgba: &mut [u8], width: u32, height: u32, cx: f32, cy: f32, radius: f32) {
    let inside = |x: f32, y: f32, ox: f32, oy: f32, r: f32| {
        (x - ox) * (x - ox) + (y - oy) * (y - oy) <= r * r
    };
    for y in 0..height {
        for x in 0..width {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            if !inside(px, py, cx, cy, radius) {
                continue;
            }
            let moon = radius * 0.72;
            let lit = inside(px, py, cx, cy, moon)
                && !inside(px, py, cx + moon * 0.5, cy - moon * 0.3, moon * 0.85);
            let colour: [u8; 4] = if lit {
                [255, 204, 64, 255]
            } else {
                [24, 24, 32, 255]
            };
            let start = ((y * width + x) * 4) as usize;
            if let Some(pixel) = rgba.get_mut(start..start + 4) {
                pixel.copy_from_slice(&colour);
            }
        }
    }
}

#[cfg_attr(mobile, allow(dead_code))]
/// The app icon with the moon in its bottom right corner.
fn badged(icon: &Image<'_>) -> Image<'static> {
    let (width, height) = (icon.width(), icon.height());
    let mut rgba = icon.rgba().to_vec();
    let radius = width.min(height) as f32 * 0.3;
    draw_moon(
        &mut rgba,
        width,
        height,
        width as f32 - radius,
        height as f32 - radius,
        radius,
    );
    Image::new_owned(rgba, width, height)
}

#[cfg(target_os = "windows")]
fn overlay() -> Image<'static> {
    let mut rgba = vec![0; 32 * 32 * 4];
    draw_moon(&mut rgba, 32, 32, 16.0, 16.0, 16.0);
    Image::new_owned(rgba, 32, 32)
}

#[tauri::command]
pub async fn set_sleep_mode(
    app: AppHandle,
    settings: State<'_, SettingsState>,
    torrent: State<'_, TorrentState>,
    asleep: bool,
) -> Result<(), String> {
    let current = settings.get();
    let mut limits = current.torrent_settings.clone();
    if asleep {
        limits.torrent_speed = sleeping_speed(limits.torrent_speed);
    }
    torrent.backend().update_settings(&limits).await?;

    #[cfg(desktop)]
    {
        if let (Some(tray), Some(icon)) = (app.tray_by_id(TRAY_ID), app.default_window_icon()) {
            let (icon, tooltip) = if asleep {
                (badged(icon), "Anesa (asleep)")
            } else {
                (icon.clone(), "Anesa")
            };
            tray.set_icon(Some(icon)).map_err(|e| e.to_string())?;
            tray.set_tooltip(Some(tooltip)).map_err(|e| e.to_string())?;
        }

        if let Some(window) = app.get_webview_window("main") {
            #[cfg(target_os = "windows")]
            window
                .set_overlay_icon(asleep.then(overlay))
                .map_err(|e| e.to_string())?;
            if asleep {
                if current.hide_to_tray {
                    window.hide().map_err(|e| e.to_string())?;
                } else {
                    window.minimize().map_err(|e| e.to_string())?;
                }
            }
        }
    }
    #[cfg(mobile)]
    let _ = app;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slows_to_one_percent() {
        assert!((sleeping_speed(40.0) - 0.4).abs() < 1e-9);
        assert!((sleeping_speed(0.0) - 0.4).abs() < 1e-9);
    }

    #[test]
    fn moon_stays_inside_its_corner() {
        let mut rgba = vec![0; 16 * 16 * 4];
        draw_moon(&mut rgba, 16, 16, 11.0, 11.0, 5.0);
        assert_eq!(&rgba[0..4], &[0, 0, 0, 0]);
        assert!(rgba.chunks(4).any(|p| p == [255, 204, 64, 255]));
    }
}
