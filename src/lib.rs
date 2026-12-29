mod halaman;
mod modrinth;
mod simpan;

static FOLDER: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

pub(crate) fn folder_data() -> std::path::PathBuf {
    FOLDER.get().cloned().unwrap_or_else(|| "data".into())
}

use eframe::egui::{self, pos2, vec2, Color32, Rect, RichText};

const BG: Color32 = Color32::from_rgb(13, 15, 20);
const PANEL: Color32 = Color32::from_rgb(23, 26, 34);
const UNGU: Color32 = Color32::from_rgb(139, 92, 246);
const SIAN: Color32 = Color32::from_rgb(34, 211, 238);

const MENU: [&str; 8] = ["Beranda", "Instans", "Mod", "Pengoptimal", "Skin", "Akun", "Kontrol", "Pengaturan"];
const MODS: [&str; 5] = ["Sodium", "Lithium", "FerriteCore", "ImmediatelyFast", "EntityCulling"];

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Opsi {
    #[serde(default)]
    lain: Lain,
    render: u32,
    simulasi: u32,
    fps: u32,
    ram: u32,
    vsync: bool,
    bayangan: bool,
    partikel: usize,
    mods: [bool; 5],
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct Lain {
    jarak_entity: u32, // 0 = bawaan (100%)
    skala: u32,
    mipmap: u32,
    blend: u32,
    awan: bool,
    cahaya_halus: bool,
    fancy: bool,
    layar_penuh: bool,
    refresh_tinggi: bool,
    renderer: usize,
    argumen: String,
}

const LAIN: Lain = Lain { jarak_entity: 100, skala: 100, mipmap: 0, blend: 0, awan: false, cahaya_halus: false, fancy: false, layar_penuh: true, refresh_tinggi: true, renderer: 0, argumen: String::new() };

const CPVP: Opsi = Opsi { lain: LAIN, render: 8, simulasi: 5, fps: 260, ram: 3072, vsync: false, bayangan: false, partikel: 2, mods: [true; 5] };
const SEIMBANG: Opsi = Opsi { lain: LAIN, render: 12, simulasi: 8, fps: 120, ram: 4096, vsync: false, bayangan: true, partikel: 1, mods: [true; 5] };

struct Launcher {
    halaman: usize,
    menu: bool,
    latar: Option<egui::TextureHandle>,
    gerak: bool,
    status: &'static str,
    opsi: Opsi,
    data: halaman::Data,
    tersimpan: String,
}

impl Launcher {
    fn baru(cc: &eframe::CreationContext) -> Self {
        let mut v = egui::Visuals::dark();
        v.panel_fill = BG;
        v.selection.bg_fill = UNGU;
        cc.egui_ctx.set_visuals(v);
        cc.egui_ctx.style_mut(|s| {
            s.spacing.interact_size.y = 40.0;
            s.spacing.button_padding = vec2(14.0, 8.0);
            s.spacing.item_spacing = vec2(10.0, 10.0);
        });
        let latar = image::load_from_memory(include_bytes!("../assets/latar.jpg")).ok().map(|g| {
            let g = g.to_rgba8();
            let ukuran = [g.width() as usize, g.height() as usize];
            let warna = egui::ColorImage::from_rgba_unmultiplied(ukuran, g.as_raw());
            cc.egui_ctx.load_texture("latar", warna, egui::TextureOptions::LINEAR)
        });
        let s = simpan::muat().unwrap_or_else(|| simpan::Simpanan { opsi: CPVP, gerak: true, data: Default::default() });
        Self { halaman: 0, menu: false, latar, gerak: s.gerak, status: "Siap", opsi: s.opsi, data: s.data, tersimpan: String::new() }
    }

    fn beranda(&mut self, ui: &mut egui::Ui) {
        let (kotak, _) = ui.allocate_exact_size(vec2(ui.available_width(), 180.0), egui::Sense::hover());
        if let Some(t) = &self.latar {
            let mut geser = 0.0;
            if self.gerak {
                let waktu = ui.input(|i| i.time);
                geser = 0.15 * (0.5 - 0.5 * (waktu * std::f64::consts::TAU / 60.0).cos()) as f32;
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
            }
            // potong gambar supaya rasionya tidak gepeng
            let [w, h] = t.size();
            let tinggi = (0.85 * w as f32 / h as f32 * kotak.height() / kotak.width()).min(1.0);
            let uv = Rect::from_min_size(pos2(geser, (1.0 - tinggi) / 2.0), vec2(0.85, tinggi));
            ui.painter().image(t.id(), kotak, uv, Color32::from_gray(150));
        }
        ui.painter().text(kotak.left_bottom() + vec2(16.0, -16.0), egui::Align2::LEFT_BOTTOM,
            "Survival Utama 1.21.4", egui::FontId::proportional(24.0), Color32::WHITE);

        ui.horizontal(|ui| {
            let main = egui::Button::new(RichText::new("▶  MAIN").size(20.0).strong()).fill(UNGU);
            if ui.add_sized([180.0, 52.0], main).clicked() {
                self.status = "Mesin game belum tersambung"; // TODO: JNI ke Java
            }
            ui.label(self.status);
        });
        ui.label(RichText::new(format!("RAM {} MB, maks {} FPS", self.opsi.ram, self.opsi.fps)).color(SIAN));
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            for (nama, info) in [("Survival Utama", "1.21.4, 24 mod"), ("Skyblock Klasik", "1.20.4, 12 mod"),
                                 ("Lab Redstone", "1.21.1, 6 mod"), ("Arsitek Kreatif", "1.21.4, 18 mod")] {
                let _ = ui.add_sized([170.0, 60.0], egui::Button::new(format!("{nama}\n{info}")).fill(PANEL));
            }
        });
        ui.label("Data instans masih contoh.");
    }

    fn pengoptimal(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            if ui.button("CPvP FPS Maksimal").clicked() { self.opsi = CPVP; }
            if ui.button("Seimbang").clicked() { self.opsi = SEIMBANG; }
        });
        let o = &mut self.opsi;
        ui.heading("Tampilan");
        ui.add(egui::Slider::new(&mut o.render, 2..=32).text("Render distance"));
        ui.add(egui::Slider::new(&mut o.simulasi, 5..=32).text("Simulation distance"));
        ui.checkbox(&mut o.bayangan, "Bayangan entity");
        egui::ComboBox::from_label("Partikel").show_index(ui, &mut o.partikel, 3, |i| ["Semua", "Dikurangi", "Minimal"][i]);
        let l = &mut o.lain;
        if l.skala == 0 { *l = LAIN; }
        ui.add(egui::Slider::new(&mut l.jarak_entity, 50..=500).step_by(25.0).suffix("%").text("Jarak entity"));
        ui.add(egui::Slider::new(&mut l.skala, 50..=100).suffix("%").text("Skala resolusi"));
        ui.add(egui::Slider::new(&mut l.mipmap, 0..=4).text("Mipmap"));
        ui.add(egui::Slider::new(&mut l.blend, 0..=7).text("Biome blend"));
        ui.checkbox(&mut l.fancy, "Grafis fancy");
        ui.checkbox(&mut l.awan, "Awan");
        ui.checkbox(&mut l.cahaya_halus, "Smooth lighting");
        ui.heading("Performa");
        ui.checkbox(&mut l.layar_penuh, "Layar penuh");
        ui.checkbox(&mut l.refresh_tinggi, "Refresh rate tinggi");
        egui::ComboBox::from_label("Renderer").show_index(ui, &mut l.renderer, 3, |i| ["MobileGlues", "GL4ES", "Zink"][i]);
        ui.add(egui::TextEdit::singleline(&mut l.argumen).hint_text("Argumen Java"));
        ui.add(egui::Slider::new(&mut o.fps, 30..=260).text("Maks FPS"));
        ui.checkbox(&mut o.vsync, "VSync (menambah delay)");
        ui.add(egui::Slider::new(&mut o.ram, 1024..=8192).step_by(256.0).text("RAM (MB)"));
        ui.heading("Mod optimasi");
        for (aktif, nama) in o.mods.iter_mut().zip(MODS) {
            ui.checkbox(aktif, nama);
        }
        ui.label("Pengaturan ini belum diterapkan ke game.");
    }
}

impl Launcher {
    fn simpan_jika_berubah(&mut self) {
        let s = simpan::Simpanan { opsi: self.opsi.clone(), gerak: self.gerak, data: std::mem::take(&mut self.data) };
        let teks = serde_json::to_string(&s);
        self.data = s.data;
        if let Ok(teks) = teks {
            if teks != self.tersimpan && simpan::tulis(&teks).is_ok() {
                self.tersimpan = teks;
            }
        }
    }
}

impl eframe::App for Launcher {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.menu = false;
        }
        // tulis setelah klik atau geser slider selesai
        if !ctx.input(|i| i.pointer.any_down()) {
            self.simpan_jika_berubah();
        }
        if ctx.input(|i| !i.events.is_empty()) {
            ctx.request_repaint();
        }
        egui::TopBottomPanel::top("atas").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("☰").clicked() { self.menu = !self.menu; }
                ui.heading(MENU[self.halaman]);
            });
        });
        egui::SidePanel::left("laci").resizable(false).exact_width(200.0).show_animated(ctx, self.menu, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (i, nama) in MENU.iter().enumerate() {
                    if ui.add_sized([ui.available_width(), 42.0], egui::SelectableLabel::new(self.halaman == i, *nama)).clicked() {
                        self.halaman = i;
                        self.menu = false;
                    }
                }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| match self.halaman {
                0 => self.beranda(ui),
                1 => halaman::instans(ui, &mut self.data),
                2 => halaman::modrinth(ui, &mut self.data),
                3 => self.pengoptimal(ui),
                4 => halaman::skin(ui, &mut self.data),
                5 => halaman::akun(ui, &mut self.data),
                6 => halaman::kontrol(ui, &mut self.data),
                _ => halaman::pengaturan(ui, &mut self.data, &mut self.gerak),
            });
        });
    }
}

pub fn jalankan(opsi: eframe::NativeOptions) -> eframe::Result {
    eframe::run_native("CrystalLauncher", opsi, Box::new(|cc| Ok(Box::new(Launcher::baru(cc)))))
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    if let Some(f) = app.internal_data_path() {
        let _ = FOLDER.set(f);
    }
    let opsi = eframe::NativeOptions { android_app: Some(app), ..Default::default() };
    jalankan(opsi).unwrap();
}
