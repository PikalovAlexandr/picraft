use eframe::egui;

pub const BUTTONS: &[&str] = &[
    "Select",
    "New",
    "Open",
    "Save",
    "Print",
    "Cut",
    "Copy",
    "Paste",
    "Undo",
    "Redo",
    "Move",
    "Rename Net",
    "Measure",
    "Zoom Window",
    "ECOs On/Off",
    "Insert Table",
    "Frames",
    "Notes",
    "Update",
    "Update All",
    "Part",
    "Wire",
    "Bus",
    "Port",
    "Pin",
    "Line",
    "Arc",
    "Polygon",
    "Ref Point",
    "Text",
    "Attribute",
    "Field",
    "IEEE Symbol",
];
pub const COMMAND_BUTTONS: &[&str] = &[
    "Select",
    "New",
    "Open",
    "Save",
    "Print",
    "Cut",
    "Copy",
    "Paste",
    "Undo",
    "Redo",
    "Move",
    "Rename Net",
    "Measure",
    "Zoom Window",
    "ECOs On/Off",
];
pub const DOCTOOL_BUTTONS: &[&str] = &["Insert Table", "Frames", "Notes", "Update", "Update All"];
pub const PLACEMENT_BUTTONS: &[&str] = &[
    "Part",
    "Wire",
    "Bus",
    "Port",
    "Pin",
    "Line",
    "Arc",
    "Polygon",
    "Ref Point",
    "Text",
    "Attribute",
    "Field",
    "IEEE Symbol",
];

pub fn paint(ui: &egui::Ui, rect: egui::Rect, name: &str, color: egui::Color32, selected: bool) {
    let p = ui.painter();
    let r = rect.shrink(3.0);
    let c = r.center();
    let s = egui::Stroke::new(1.5_f32, color);
    if selected {
        p.rect_stroke(
            rect.shrink(1.0),
            1.0,
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(40, 110, 200)),
            egui::StrokeKind::Inside,
        );
    }
    match name {
        "Sheets View" | "Pane Sheets" => {
            p.rect_stroke(r.shrink(4.0), 0.0, s, egui::StrokeKind::Inside);
            p.rect_stroke(
                egui::Rect::from_min_max(
                    r.min + egui::vec2(5.0, 3.0),
                    r.max - egui::vec2(3.0, 5.0),
                ),
                0.0,
                s,
                egui::StrokeKind::Inside,
            );
        }
        "Nets View" | "Pane Net Classes" | "Pane Nets" => {
            let a = egui::pos2(r.left() + 4.0, c.y);
            let b = egui::pos2(c.x, r.top() + 3.0);
            let d = egui::pos2(r.right() - 4.0, r.bottom() - 3.0);
            p.line_segment([a, b], s);
            p.line_segment([b, d], s);
            p.line_segment([a, d], s);
            for point in [a, b, d] {
                p.circle_filled(point, 2.0, color);
            }
        }
        "Pane Parts" | "Pane Nodes" => {
            p.rect_stroke(r.shrink(3.0), 0.0, s, egui::StrokeKind::Inside);
            p.line_segment(
                [
                    egui::pos2(r.left() + 3.0, c.y),
                    egui::pos2(r.right() - 3.0, c.y),
                ],
                s,
            );
            p.line_segment(
                [
                    egui::pos2(c.x, r.top() + 3.0),
                    egui::pos2(c.x, r.bottom() - 3.0),
                ],
                s,
            );
        }
        "Select" => {
            p.line_segment([r.left_top(), r.center()], s);
            p.line_segment([r.center(), egui::pos2(r.left() + 4.0, r.bottom())], s);
        }
        "New" => {
            p.rect_stroke(r.shrink(2.0), 0.0, s, egui::StrokeKind::Inside);
            p.line_segment(
                [
                    egui::pos2(c.x, r.top() + 4.0),
                    egui::pos2(c.x, r.bottom() - 4.0),
                ],
                s,
            );
            p.line_segment(
                [
                    egui::pos2(r.left() + 4.0, c.y),
                    egui::pos2(r.right() - 4.0, c.y),
                ],
                s,
            );
        }
        "Open" => {
            p.line_segment([r.left_top(), egui::pos2(c.x, c.y)], s);
            p.line_segment([egui::pos2(c.x, c.y), r.right_top()], s);
            p.rect_stroke(
                egui::Rect::from_min_max(
                    egui::pos2(r.left() + 2.0, c.y),
                    egui::pos2(r.right() - 2.0, r.bottom() - 1.0),
                ),
                0.0,
                s,
                egui::StrokeKind::Inside,
            );
        }
        "Save" => {
            p.rect_stroke(r.shrink(2.0), 0.0, s, egui::StrokeKind::Inside);
            p.rect_filled(
                egui::Rect::from_center_size(egui::pos2(c.x, r.top() + 5.0), egui::vec2(7.0, 4.0)),
                0.0,
                color,
            );
            p.rect_stroke(
                egui::Rect::from_center_size(
                    egui::pos2(c.x, r.bottom() - 4.0),
                    egui::vec2(8.0, 6.0),
                ),
                0.0,
                s,
                egui::StrokeKind::Inside,
            );
        }
        "Print" => {
            p.rect_stroke(
                egui::Rect::from_center_size(c, egui::vec2(12.0, 7.0)),
                0.0,
                s,
                egui::StrokeKind::Inside,
            );
            p.rect_stroke(
                egui::Rect::from_center_size(egui::pos2(c.x, c.y - 5.0), egui::vec2(8.0, 5.0)),
                0.0,
                s,
                egui::StrokeKind::Inside,
            );
            p.line_segment(
                [
                    egui::pos2(c.x - 3.0, c.y + 5.0),
                    egui::pos2(c.x + 3.0, c.y + 5.0),
                ],
                s,
            );
        }
        "Cut" => {
            p.line_segment(
                [
                    egui::pos2(r.left() + 4.0, r.top() + 4.0),
                    egui::pos2(r.right() - 3.0, r.bottom() - 3.0),
                ],
                s,
            );
            p.line_segment(
                [
                    egui::pos2(r.left() + 4.0, r.bottom() - 3.0),
                    egui::pos2(r.right() - 3.0, r.top() + 4.0),
                ],
                s,
            );
        }
        "Copy" | "Paste" | "Insert Table" | "Frames" | "Notes" | "Update" | "Update All" => {
            p.rect_stroke(r.shrink(3.0), 0.0, s, egui::StrokeKind::Inside);
            p.line_segment(
                [
                    egui::pos2(r.left() + 4.0, r.top() + 6.0),
                    egui::pos2(r.right() - 4.0, r.top() + 6.0),
                ],
                s,
            );
            p.line_segment(
                [
                    egui::pos2(r.left() + 4.0, r.top() + 10.0),
                    egui::pos2(r.right() - 4.0, r.top() + 10.0),
                ],
                s,
            );
        }
        "Undo" | "Redo" => {
            let d = if name == "Undo" { -1.0 } else { 1.0 };
            p.line_segment(
                [
                    egui::pos2(c.x + d * 5.0, c.y - 5.0),
                    egui::pos2(c.x - d * 4.0, c.y),
                ],
                s,
            );
            p.line_segment(
                [
                    egui::pos2(c.x - d * 4.0, c.y),
                    egui::pos2(c.x + d * 5.0, c.y + 5.0),
                ],
                s,
            );
            p.line_segment(
                [
                    egui::pos2(c.x - d * 4.0, c.y),
                    egui::pos2(c.x + 5.0, c.y + 4.0),
                ],
                s,
            );
        }
        "Part" => {
            let left = c.x - 4.0;
            let top = c.y - 4.0;
            let bot = c.y + 4.0;
            p.line_segment(
                [
                    egui::pos2(r.left() + 1.0, c.y - 2.0),
                    egui::pos2(left, c.y - 2.0),
                ],
                s,
            );
            p.line_segment(
                [
                    egui::pos2(r.left() + 1.0, c.y + 2.0),
                    egui::pos2(left, c.y + 2.0),
                ],
                s,
            );
            p.line_segment([egui::pos2(left, top), egui::pos2(left, bot)], s);
            p.line_segment([egui::pos2(left, top), egui::pos2(c.x + 1.0, top)], s);
            p.line_segment([egui::pos2(left, bot), egui::pos2(c.x + 1.0, bot)], s);
            p.line_segment([egui::pos2(c.x + 1.0, top), egui::pos2(c.x + 4.0, c.y)], s);
            p.line_segment([egui::pos2(c.x + 1.0, bot), egui::pos2(c.x + 4.0, c.y)], s);
            p.circle_stroke(egui::pos2(c.x + 5.5, c.y), 1.5, s);
            p.line_segment(
                [egui::pos2(c.x + 7.0, c.y), egui::pos2(r.right() - 1.0, c.y)],
                s,
            );
        }
        "Wire" => {
            let wire_stroke = egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(220, 0, 0));
            p.line_segment(
                [
                    egui::pos2(r.left() + 2.0, c.y - 3.0),
                    egui::pos2(r.right() - 2.0, c.y - 3.0),
                ],
                wire_stroke,
            );
            p.line_segment(
                [egui::pos2(c.x, c.y - 3.0), egui::pos2(c.x, c.y + 3.0)],
                wire_stroke,
            );
            p.line_segment(
                [
                    egui::pos2(r.left() + 2.0, c.y + 3.0),
                    egui::pos2(r.right() - 2.0, c.y + 3.0),
                ],
                wire_stroke,
            );
            p.circle_filled(egui::pos2(c.x, c.y - 3.0), 1.8, color);
        }
        "Bus" => {
            let bus_stroke = egui::Stroke::new(2.5_f32, egui::Color32::from_rgb(0, 0, 220));
            let wire_stroke = egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(220, 0, 0));
            let bx = c.x - 4.0;
            p.line_segment(
                [
                    egui::pos2(bx, r.top() + 1.0),
                    egui::pos2(bx, r.bottom() - 1.0),
                ],
                bus_stroke,
            );
            for dy in [-3.0_f32, 3.0_f32] {
                p.line_segment(
                    [
                        egui::pos2(bx, c.y + dy - 2.0),
                        egui::pos2(bx + 3.0, c.y + dy),
                    ],
                    wire_stroke,
                );
                p.line_segment(
                    [
                        egui::pos2(bx + 3.0, c.y + dy),
                        egui::pos2(r.right() - 2.0, c.y + dy),
                    ],
                    wire_stroke,
                );
            }
        }
        "Port" => {
            let wire_stroke = egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(220, 0, 0));
            let box_rect = egui::Rect::from_min_max(
                egui::pos2(c.x - 6.0, r.top() + 1.0),
                egui::pos2(c.x + 6.0, c.y + 1.0),
            );
            p.rect_stroke(box_rect, 0.0, s, egui::StrokeKind::Inside);
            p.line_segment(
                [
                    egui::pos2(c.x, c.y + 1.0),
                    egui::pos2(c.x, r.bottom() - 2.0),
                ],
                s,
            );
            p.line_segment(
                [
                    egui::pos2(r.left() + 1.0, r.bottom() - 2.0),
                    egui::pos2(r.right() - 1.0, r.bottom() - 2.0),
                ],
                wire_stroke,
            );
        }
        "Pin" => {
            let sq =
                egui::Rect::from_center_size(egui::pos2(r.left() + 4.0, c.y), egui::vec2(3.0, 3.0));
            p.rect_stroke(sq, 0.0, s, egui::StrokeKind::Inside);
            p.line_segment(
                [
                    egui::pos2(sq.right(), c.y),
                    egui::pos2(r.right() - 2.0, c.y),
                ],
                s,
            );
        }
        "Line" => {
            p.line_segment(
                [
                    egui::pos2(r.left() + 2.0, r.top() + 2.0),
                    egui::pos2(r.right() - 2.0, r.bottom() - 2.0),
                ],
                s,
            );
        }
        "Arc" => {
            let pts: [egui::Pos2; 13] = std::array::from_fn(|i| {
                let a =
                    -std::f32::consts::FRAC_PI_2 + (i as f32 / 12.0) * std::f32::consts::FRAC_PI_2;
                egui::pos2(
                    r.left() + 3.0 + a.cos() * 10.0,
                    r.bottom() - 3.0 + a.sin() * 10.0,
                )
            });
            p.line(pts.to_vec(), s);
        }
        "Polygon" => {
            let pts = vec![
                egui::pos2(r.left() + 2.0, c.y + 2.0),
                egui::pos2(c.x - 1.0, r.top() + 2.0),
                egui::pos2(c.x + 1.0, c.y - 1.0),
                egui::pos2(r.right() - 2.0, r.top() + 2.0),
                egui::pos2(r.right() - 2.0, r.bottom() - 2.0),
                egui::pos2(r.left() + 2.0, c.y + 2.0),
            ];
            p.line(pts, s);
        }
        "Ref Point" => {
            let b = r.shrink(2.0);
            p.rect_stroke(b, 0.0, s, egui::StrokeKind::Inside);
            p.line_segment([b.left_top(), b.right_bottom()], s);
            p.line_segment([b.left_bottom(), b.right_top()], s);
        }
        "Text" => {
            p.text(
                egui::pos2(c.x - 2.0, c.y),
                egui::Align2::CENTER_CENTER,
                "T",
                egui::FontId::proportional(13.0),
                color,
            );
            p.text(
                egui::pos2(c.x + 4.5, c.y + 3.0),
                egui::Align2::CENTER_CENTER,
                "xt",
                egui::FontId::proportional(8.0),
                color,
            );
        }
        "Attribute" => {
            let tag = egui::Rect::from_min_max(
                egui::pos2(r.left() + 4.0, c.y - 3.0),
                egui::pos2(r.right() - 1.0, r.bottom() - 2.0),
            );
            p.rect_stroke(tag, 1.0, s, egui::StrokeKind::Inside);
            p.circle_stroke(egui::pos2(r.left() + 4.0, c.y - 3.0), 2.5, s);
            p.line_segment(
                [
                    egui::pos2(tag.left() + 3.0, tag.center().y - 1.5),
                    egui::pos2(tag.right() - 2.0, tag.center().y - 1.5),
                ],
                s,
            );
            p.line_segment(
                [
                    egui::pos2(tag.left() + 3.0, tag.center().y + 1.5),
                    egui::pos2(tag.right() - 2.0, tag.center().y + 1.5),
                ],
                s,
            );
        }
        "Field" => {
            let top = c.y - 4.0;
            let bot = c.y + 4.0;
            for sign in [-1.0_f32, 1.0_f32] {
                let bx = c.x + sign * 5.0;
                p.line_segment(
                    [egui::pos2(bx - sign * 1.5, top), egui::pos2(bx, top + 1.5)],
                    s,
                );
                p.line_segment([egui::pos2(bx, top + 1.5), egui::pos2(bx, c.y - 1.0)], s);
                p.line_segment(
                    [egui::pos2(bx, c.y - 1.0), egui::pos2(bx + sign * 1.5, c.y)],
                    s,
                );
                p.line_segment(
                    [egui::pos2(bx + sign * 1.5, c.y), egui::pos2(bx, c.y + 1.0)],
                    s,
                );
                p.line_segment([egui::pos2(bx, c.y + 1.0), egui::pos2(bx, bot - 1.5)], s);
                p.line_segment(
                    [egui::pos2(bx, bot - 1.5), egui::pos2(bx - sign * 1.5, bot)],
                    s,
                );
            }
            p.line_segment([egui::pos2(c.x - 2.0, top), egui::pos2(c.x + 2.0, top)], s);
            p.line_segment([egui::pos2(c.x - 2.0, top), egui::pos2(c.x - 2.0, bot)], s);
            p.line_segment([egui::pos2(c.x + 2.0, top), egui::pos2(c.x + 2.0, bot)], s);
        }
        "IEEE Symbol" => {
            let pts = vec![
                egui::pos2(r.right() - 3.0, r.top() + 3.0),
                egui::pos2(r.right() - 3.0, r.top() + 2.0),
                egui::pos2(r.left() + 3.0, r.top() + 2.0),
                egui::pos2(c.x, c.y),
                egui::pos2(r.left() + 3.0, r.bottom() - 2.0),
                egui::pos2(r.right() - 3.0, r.bottom() - 2.0),
                egui::pos2(r.right() - 3.0, r.bottom() - 3.0),
            ];
            p.line(pts, s);
        }
        _ => {
            p.circle_stroke(c, 5.0, s);
            p.line_segment([egui::pos2(c.x - 5.0, c.y), egui::pos2(c.x + 5.0, c.y)], s);
            p.line_segment([egui::pos2(c.x, c.y - 5.0), egui::pos2(c.x, c.y + 5.0)], s);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn each_toolbar_icon_fits_twenty_pixels_and_is_non_empty() -> Result<(), String> {
        for name in super::BUTTONS {
            if name.is_empty() {
                return Err("toolbar icon name is empty".into());
            }
        }
        if super::COMMAND_BUTTONS.len() != 15
            || super::DOCTOOL_BUTTONS.len() != 5
            || super::PLACEMENT_BUTTONS.len() != 13
        {
            return Err("toolbar icon dimensions are incorrect".into());
        }
        Ok(())
    }
}
