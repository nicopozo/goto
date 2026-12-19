use eframe::egui;

/// Color de acento de la UI.
pub const ACCENT: egui::Color32 = egui::Color32::from_rgb(0x7c, 0x9c, 0xff);

/// Arma un `LayoutJob` resaltando los caracteres matcheados con el acento.
fn highlighted_job(
    name: &str,
    matched: &[usize],
    accent: egui::Color32,
    base: egui::Color32,
) -> egui::text::LayoutJob {
    let chars: Vec<char> = name.chars().collect();
    let mut job = egui::text::LayoutJob::default();
    let mut i = 0;
    while i < chars.len() {
        let is_match = matched.contains(&i);
        let start = i;
        while i < chars.len() && matched.contains(&i) == is_match {
            i += 1;
        }
        let section: String = chars[start..i].iter().collect();
        job.append(
            &section,
            0.0,
            egui::TextFormat {
                font_id: egui::FontId::proportional(16.0),
                color: if is_match { accent } else { base },
                ..Default::default()
            },
        );
    }
    job
}

/// Ícono de carpeta chiquito, dibujado a mano.
fn folder_icon(ui: &egui::Ui, center: egui::Pos2, color: egui::Color32) {
    let (x, y) = (center.x, center.y);
    ui.painter().rect_filled(
        egui::Rect::from_min_max(egui::pos2(x - 6.0, y - 5.0), egui::pos2(x - 1.0, y - 2.0)),
        egui::CornerRadius::same(1),
        color,
    );
    ui.painter().rect_filled(
        egui::Rect::from_min_max(egui::pos2(x - 7.0, y - 2.0), egui::pos2(x + 7.0, y + 5.0)),
        egui::CornerRadius::same(2),
        color,
    );
}

/// Fila de proyecto: clickeable pero SIN foco (para que Tab no la "seleccione").
pub fn project_row(ui: &mut egui::Ui, name: &str, matched: &[usize], selected: bool) -> egui::Response {
    let height = 30.0;
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), height),
        egui::Sense::CLICK,
    );

    if ui.is_rect_visible(rect) {
        let bg = if selected {
            ACCENT.gamma_multiply(0.18)
        } else if response.hovered() {
            ACCENT.gamma_multiply(0.08)
        } else {
            egui::Color32::TRANSPARENT
        };
        if bg != egui::Color32::TRANSPARENT {
            ui.painter().rect(
                rect.shrink(2.0),
                egui::CornerRadius::same(6),
                bg,
                egui::Stroke::NONE,
                egui::StrokeKind::Inside,
            );
        }

        if selected {
            let bar = egui::Rect::from_min_max(
                egui::pos2(rect.left() + 2.0, rect.top() + 6.0),
                egui::pos2(rect.left() + 5.0, rect.bottom() - 6.0),
            );
            ui.painter()
                .rect_filled(bar, egui::CornerRadius::same(1), ACCENT);
        }

        let icon_color = if selected {
            ACCENT
        } else {
            egui::Color32::from_gray(120)
        };
        folder_icon(ui, egui::pos2(rect.left() + 14.0, rect.center().y), icon_color);

        let base = ui.visuals().text_color();
        let job = highlighted_job(name, matched, ACCENT, base);
        let galley = ui.fonts_mut(|f| f.layout_job(job));
        let pos = egui::pos2(rect.left() + 28.0, rect.center().y - galley.size().y / 2.0);
        ui.painter().galley(pos, galley, egui::Color32::PLACEHOLDER);
    }

    response
}

/// "Pill" para cada app: clickeable sin foco, con el activo resaltado.
pub fn app_pill(ui: &mut egui::Ui, active: bool, label: &str) -> egui::Response {
    let galley = ui.fonts_mut(|f| {
        f.layout_no_wrap(
            label.to_string(),
            egui::FontId::proportional(14.0),
            egui::Color32::WHITE,
        )
    });
    let size = egui::vec2(galley.size().x + 24.0, 28.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::CLICK);

    if ui.is_rect_visible(rect) {
        let (bg, stroke, fg) = if active {
            (
                ACCENT.gamma_multiply(0.28),
                egui::Stroke::new(1.0_f32, ACCENT),
                ACCENT,
            )
        } else if response.hovered() {
            (
                ACCENT.gamma_multiply(0.10),
                egui::Stroke::new(1.0_f32, ACCENT.gamma_multiply(0.5)),
                ui.visuals().text_color(),
            )
        } else {
            (
                egui::Color32::TRANSPARENT,
                egui::Stroke::new(1.0_f32, egui::Color32::from_gray(70)),
                ui.visuals().text_color(),
            )
        };
        ui.painter().rect(
            rect,
            egui::CornerRadius::same(14),
            bg,
            stroke,
            egui::StrokeKind::Inside,
        );
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(14.0),
            fg,
        );
    }

    response
}

/// Fila clickeable que muestra la carpeta actual y abre el selector al hacer click.
pub fn folder_chooser(ui: &mut egui::Ui, path: &str) -> egui::Response {
    let galley = ui.fonts_mut(|f| {
        f.layout_no_wrap(
            path.to_string(),
            egui::FontId::proportional(12.0),
            egui::Color32::WHITE,
        )
    });
    let size = egui::vec2(30.0 + galley.size().x, 22.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::CLICK);

    if ui.is_rect_visible(rect) {
        let fg = if response.hovered() {
            ACCENT
        } else {
            egui::Color32::from_gray(140)
        };
        folder_icon(ui, egui::pos2(rect.left() + 8.0, rect.center().y), fg);
        ui.painter().text(
            egui::pos2(rect.left() + 24.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            path,
            egui::FontId::proportional(12.0),
            fg,
        );
    }

    response
}

/// Ícono de engranaje chiquito, dibujado a mano.
fn gear_icon(ui: &egui::Ui, center: egui::Pos2, color: egui::Color32) {
    let painter = ui.painter();
    let teeth = 8;
    for i in 0..teeth {
        let angle = (i as f32) * std::f32::consts::TAU / (teeth as f32);
        let dir = egui::vec2(angle.cos(), angle.sin());
        let p1 = center + dir * 4.2;
        let p2 = center + dir * 6.4;
        painter.line_segment([p1, p2], egui::Stroke::new(2.0_f32, color));
    }
    painter.circle_stroke(center, 4.4, egui::Stroke::new(1.8_f32, color));
}

/// Botón clickeable (sin foco) para abrir `config.toml`.
pub fn config_button(ui: &mut egui::Ui) -> egui::Response {
    let size = egui::vec2(22.0, 22.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::CLICK);

    if ui.is_rect_visible(rect) {
        let fg = if response.hovered() {
            ACCENT
        } else {
            egui::Color32::from_gray(140)
        };
        gear_icon(ui, rect.center(), fg);
    }

    response
}

pub fn setup_style(ctx: &egui::Context) {
    ctx.set_visuals(egui::Visuals::dark());

    ctx.style_mut_of(egui::Theme::Dark, |style| {
        style.spacing.item_spacing = egui::vec2(8.0, 3.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        style.spacing.interact_size.y = 26.0;

        let bg = egui::Color32::from_rgb(0x17, 0x18, 0x1c);
        style.visuals.panel_fill = bg;
        style.visuals.window_fill = bg;
        style.visuals.selection.bg_fill = ACCENT.gamma_multiply(0.25);
        style.visuals.selection.stroke = egui::Stroke::new(1.0_f32, ACCENT);
        style.visuals.widgets.hovered.weak_bg_fill = ACCENT.gamma_multiply(0.12);
        style.visuals.widgets.active.weak_bg_fill = ACCENT.gamma_multiply(0.20);
    });
}
