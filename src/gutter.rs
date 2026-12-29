//! Overlay visible native fold targets. Hit testing and folding stay in the editor.
use super::*;

pub fn paint(ed: &EditorState, dark: bool, w: &mut Window) {
    let (Some(rows), Some(lh)) = (ed.visible_row_range(), ed.line_height()) else {
        return;
    };
    let folds = ed.fold_candidates();
    if folds.is_empty() || lh <= px(0.) {
        return;
    }
    let area = ed.input_bounds();
    // GutterStyle's 6 px gap, then the 18 px fold column on the left.
    let x = area.left() + ed.line_number_width() - px(15.);
    let map = ed.display_map();
    let stroke = px(1. / w.scale_factor());
    let edge = if dark {
        rgba(0xb4c3cd68)
    } else {
        rgba(0x52637371)
    };
    let guide = if dark {
        rgba(0xb4c3cd31)
    } else {
        rgba(0x52637330)
    };
    let start = folds.partition_point(|f| f.start_line < rows.start);
    let mut markers = Vec::new();
    // The editor paints its own chevrons on the caret row and when
    // hovering the gutter. Cover them only where they can show through.
    let caret = ed.cursor_position().line as usize;
    let mouse = w.mouse_position();
    let in_gutter = area.contains(&mouse) && mouse.x <= x + px(15.);
    let mut guide_end = area.top();
    let mut row = rows.start;
    let mut i = start;
    while row < rows.end && i < folds.len() {
        let f = &folds[i];
        if f.start_line >= rows.end {
            break;
        }
        let line = f.start_line;
        let folded = map.is_folded_at(line);
        if let Some(b) = ed.row_bounds(line) {
            let y = b.top() + lh * 0.5;
            markers.push((y, folded, in_gutter || line == caret));
            if !folded {
                // A section can end at the next section's visible heading.
                let last = if folds
                    .get(i + 1)
                    .is_some_and(|next| next.start_line == f.end_line)
                {
                    f.end_line.saturating_sub(1)
                } else {
                    f.end_line
                };
                let end = ed.row_bounds(last).map(|b| b.bottom() - lh * 0.5);
                let bottom = end.unwrap_or(area.bottom()).min(area.bottom());
                if bottom > y {
                    // Overlapping scopes share one rail. Avoid accumulating
                    // alpha for every level of nesting.
                    let from = y.max(guide_end);
                    if bottom > from {
                        w.paint_quad(gpui::fill(
                            Bounds::new(point(x, from), size(stroke, bottom - from)),
                            guide,
                        ));
                        guide_end = bottom;
                    }
                    if end.is_some() {
                        w.paint_quad(gpui::fill(
                            Bounds::new(point(x, bottom), size(px(3.5), stroke)),
                            guide,
                        ));
                    }
                }
            }
        }
        row = if folded { f.end_line } else { line + 1 };
        i += 1;
        if folded {
            i += folds[i..].partition_point(|f| f.start_line < row);
        }
    }
    let d = (lh - px(1.)).clamp(px(8.), px(10.));
    for (y, folded, cover) in markers {
        let center = point(x, y);
        let bounds = Bounds::new(center - point(d, d) * 0.5, size(d, d));
        let hover = bounds.dilate(px(3.)).contains(&mouse);
        let (mut bg, ink) = match (dark, folded || hover) {
            (true, false) => (rgba(0x26282b70), rgb(0xabb6ba)),
            (true, true) => (rgba(0x24554cff), rgb(0xb0f8dc)),
            (false, false) => (rgba(0xf4f6f77a), rgb(0x768189)),
            (false, true) => (rgba(0xd5f4eaff), rgb(0x095e4c)),
        };
        if cover {
            bg.a = 1.;
        }
        w.paint_quad(
            gpui::fill(bounds, bg)
                .corner_radii(px(2.4))
                .border_widths(stroke)
                .border_color(edge),
        );
        let bar = d * 0.59;
        let pen = px(if folded || hover { 1.2 } else { 1. });
        for size in [size(bar, pen), size(pen, bar)]
            .into_iter()
            .take(if folded { 2 } else { 1 })
        {
            w.paint_quad(gpui::fill(
                Bounds::new(center - point(size.width, size.height) * 0.5, size),
                ink,
            ));
        }
    }
}
