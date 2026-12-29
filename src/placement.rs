use super::*;
use gpui::WindowBounds;
// Limit the restored size as a pair to preserve its aspect ratio after a change
// in display resolution or DPI. Minimum usable dimensions take precedence.
fn fit(w: f64, h: f64, aw: f64, ah: f64) -> (f64, f64) {
    let scale = (aw / w).min(ah / h).min(1.);
    (
        (w * scale).clamp(680_f64.min(aw), aw),
        (h * scale).clamp(450_f64.min(ah), ah),
    )
}

pub fn restore(saved: &Value, cx: &App) -> WindowBounds {
    let display = cx
        .displays()
        .into_iter()
        .find(|d| {
            d.uuid()
                .is_ok_and(|v| v.to_string() == get(saved, "monitor"))
        })
        .or_else(|| cx.primary_display());
    let Some(d) = display else {
        return WindowBounds::centered(None, size(px(1120.), px(756.)), cx);
    };
    let r = d.visible_bounds();
    let (aw, ah) = (
        f32::from(r.size.width) as f64,
        f32::from(r.size.height) as f64,
    );
    let (w, h) = fit(
        saved["width"].as_f64().unwrap_or(1120.).max(1.),
        saved["height"].as_f64().unwrap_or(756.).max(1.),
        aw,
        ah,
    );
    let offset = |key: &str, max: f64| {
        px(saved[key]
            .as_f64()
            .unwrap_or(max / 2.)
            .clamp(0., max.max(0.)) as f32)
    };
    let bounds = Bounds::new(
        r.origin + point(offset("left", aw - w), offset("top", ah - h)),
        size(px(w as f32), px(h as f32)),
    );
    if saved["maximized"] == true {
        WindowBounds::Maximized(bounds)
    } else {
        WindowBounds::Windowed(bounds)
    }
}
pub fn capture(w: &Window, id: isize, geo: &mut Value, cx: &App) {
    if unsafe { IsIconic(id as _) } != 0 {
        return;
    }
    if w.is_maximized() {
        *geo = if geo.is_object() {
            geo.clone()
        } else {
            json!({})
        };
        geo["maximized"] = json!(true);
        return;
    }
    let b = w.bounds();
    if b.size.width < px(100.) || b.size.height < px(100.) {
        return;
    }
    if let Some(d) = w.display(cx) {
        let origin = b.origin - d.visible_bounds().origin;
        *geo = json!({"monitor":d.uuid().ok().map(|v|v.to_string()),"width":f32::from(b.size.width),"height":f32::from(b.size.height),
            "left":f32::from(origin.x),"top":f32::from(origin.y),"maximized":false});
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
