use eframe::egui::{self, vec2, Color32, CornerRadius, Margin, RichText, Stroke, Ui};

pub const BG: Color32 = Color32::from_rgb(13, 15, 20);
pub const PANEL: Color32 = Color32::from_rgb(23, 26, 34);
pub const GARIS: Color32 = Color32::from_rgb(42, 46, 58);
pub const UNGU: Color32 = Color32::from_rgb(139, 92, 246);
pub const SIAN: Color32 = Color32::from_rgb(34, 211, 238);
pub const REDUP: Color32 = Color32::from_rgb(156, 163, 175);

pub fn pasang(ctx: &egui::Context) {
    let mut v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.extreme_bg_color = BG;
    v.selection.bg_fill = UNGU.gamma_multiply(0.45);
    v.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = CornerRadius::same(8);
    }
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(31, 35, 45);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, GARIS);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, UNGU);
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.interact_size.y = 30.0;
        s.spacing.button_padding = vec2(12.0, 6.0);
        s.spacing.item_spacing = vec2(8.0, 8.0);
    });
}

pub fn kartu<R>(ui: &mut Ui, judul: &str, isi: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(PANEL)
        .stroke(Stroke::new(1.0, GARIS))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if !judul.is_empty() {
                ui.label(RichText::new(judul).strong().size(15.0));
            }
            isi(ui)
        })
        .inner
}
