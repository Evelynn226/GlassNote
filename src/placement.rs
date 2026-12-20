use serde_json::{Value, json};
use tao::{
    dpi::{LogicalSize, PhysicalPosition, PhysicalSize},
    monitor::MonitorHandle,
    platform::windows::MonitorHandleExtWindows,
    window::{Window, WindowBuilder},
};
use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITORINFO};

// Limit the restored size as a pair to preserve its aspect ratio after a change
// in display resolution or DPI. Minimum usable dimensions take precedence.
fn fit(w: f64, h: f64, aw: f64, ah: f64) -> (f64, f64) {
    let scale = (aw / w).min(ah / h).min(1.);
    (
        (w * scale).clamp(680_f64.min(aw), aw),
        (h * scale).clamp(450_f64.min(ah), ah),
    )
}

pub fn restore(
    builder: WindowBuilder,
    display: Option<MonitorHandle>,
    saved: &Value,
) -> WindowBuilder {
    let Some(m) = display else {
        return builder.with_inner_size(LogicalSize::new(1120., 756.));
    };
    let mut origin = m.position();
    let mut area = m.size();
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // The work area excludes taskbars, including ones docked at the top or left.
    if unsafe { GetMonitorInfoW(m.hmonitor() as _, &mut info) } != 0 {
        let r = info.rcWork;
        origin = PhysicalPosition::new(r.left, r.top);
        area = PhysicalSize::new((r.right - r.left) as u32, (r.bottom - r.top) as u32);
    }
    let dpi = m.scale_factor();
    let avail = area.to_logical::<f64>(dpi);
    let (w, h) = fit(
        saved["width"].as_f64().unwrap_or(1120.).max(1.),
        saved["height"].as_f64().unwrap_or(756.).max(1.),
        avail.width,
        avail.height,
    );
    let size = LogicalSize::new(w, h).to_physical::<u32>(dpi);
    let offset = |key: &str, space: u32| {
        let delta = if m.name().as_deref() == saved["monitor"].as_str() {
            saved[key].as_f64()
        } else {
            None
        };
        delta
            .map(|v| (v * dpi).round() as i32)
            .unwrap_or((space / 2) as i32)
            .clamp(0, space as i32)
    };
    let x = origin.x + offset("left", area.width.saturating_sub(size.width));
    let y = origin.y + offset("top", area.height.saturating_sub(size.height));
    builder
        .with_min_inner_size(LogicalSize::new(
            680_f64.min(avail.width),
            450_f64.min(avail.height),
        ))
        .with_position(PhysicalPosition::new(x, y))
        .with_inner_size(size)
}
pub fn capture(win: &Window, saved: &mut Value) {
    if win.is_minimized() {
        return;
    }
    if win.is_maximized() {
        saved["maximized"] = json!(true);
        return;
    }
    let size = win.inner_size().to_logical::<f64>(win.scale_factor());
    if size.width < 1. || size.height < 1. {
        return;
    }
    *saved = json!({"width":size.width,"height":size.height,"maximized":false});
    if let (Some(m), Ok(p)) = (win.current_monitor(), win.outer_position()) {
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if unsafe { GetMonitorInfoW(m.hmonitor() as _, &mut info) } != 0 {
            saved["monitor"] = json!(m.name());
            saved["left"] = json!(f64::from(p.x - info.rcWork.left) / m.scale_factor());
            saved["top"] = json!(f64::from(p.y - info.rcWork.top) / m.scale_factor());
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fits_without_stretching() {
        assert_eq!(fit(1011., 654., 1440., 900.), (1011., 654.));
        assert_eq!(fit(2000., 1500., 1200., 750.), (1000., 750.));
        assert_eq!(fit(320., 200., 1600., 900.), (680., 450.));
    }
}
