mod akun;
mod game;
mod halaman;
mod modrinth;
mod pasang;
mod simpan;
mod tema;

static FOLDER: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

static IMPOR: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

pub(crate) fn folder_impor() -> std::path::PathBuf {
    IMPOR.get().cloned().unwrap_or_else(|| folder_data().join("impor"))
}

pub(crate) fn folder_data() -> std::path::PathBuf {
    FOLDER.get().cloned().unwrap_or_else(|| "data".into())
}

use eframe::egui::{self, pos2, vec2, Color32, Rect, RichText};

use tema::*;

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
    big_core: bool,
}

const LAIN: Lain = Lain { jarak_entity: 100, skala: 100, mipmap: 0, blend: 0, awan: false, cahaya_halus: false, fancy: false, layar_penuh: true, refresh_tinggi: true, renderer: 0, argumen: String::new(), big_core: true };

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
        tema::pasang(&cc.egui_ctx);
        let latar = image::load_from_memory(include_bytes!("../assets/latar.jpg")).ok().map(|g| {
            let g = g.to_rgba8();
            let ukuran = [g.width() as usize, g.height() as usize];
            let warna = egui::ColorImage::from_rgba_unmultiplied(ukuran, g.as_raw());
            cc.egui_ctx.load_texture("latar", warna, egui::TextureOptions::LINEAR)
        });
        let s = simpan::muat().unwrap_or_else(|| simpan::Simpanan { opsi: CPVP, gerak: true, data: Default::default() });
        Self { halaman: 0, menu: true, latar, gerak: s.gerak, status: "Siap", opsi: s.opsi, data: s.data, tersimpan: String::new() }
    }

    fn hero(&mut self, ui: &mut egui::Ui) {
        let (k, _) = ui.allocate_exact_size(vec2(ui.available_width(), 196.0), egui::Sense::hover());
        if let Some(t) = &self.latar {
            let mut geser = 0.0;
            if self.gerak {
                let waktu = ui.input(|i| i.time);
                geser = 0.15 * (0.5 - 0.5 * (waktu * std::f64::consts::TAU / 60.0).cos()) as f32;
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
            }
            let [w, h] = t.size();
            let tinggi = (0.85 * w as f32 / h as f32 * k.height() / k.width()).min(1.0);
            let uv = Rect::from_min_size(pos2(geser, (1.0 - tinggi) / 2.0), vec2(0.85, tinggi));
            egui::Image::from_texture((t.id(), k.size())).uv(uv).tint(Color32::from_gray(130)).corner_radius(10).paint_at(ui, k);
        }
        let (nama, versi) = self.data.instans[self.data.pilih].clone();
        let p = ui.painter_at(k);
        p.text(k.left_top() + vec2(14.0, 12.0), egui::Align2::LEFT_TOP, format!("{versi}  Fabric"), egui::FontId::monospace(12.0), SIAN);
        p.text(k.left_bottom() + vec2(14.0, -66.0), egui::Align2::LEFT_BOTTOM, nama, egui::FontId::proportional(24.0), Color32::WHITE);
        let tombol = Rect::from_min_size(k.left_bottom() + vec2(14.0, -56.0), vec2(150.0, 42.0));
        let main = egui::Button::new(RichText::new("▶  MAIN").size(18.0).strong().color(Color32::WHITE)).fill(UNGU);
        if ui.put(tombol, main).clicked() {
            self.status = "Mesin game belum tersambung"; // TODO: JNI ke Java
        }
        ui.painter_at(k).text(tombol.right_center() + vec2(12.0, 0.0), egui::Align2::LEFT_CENTER, self.status, egui::FontId::proportional(12.0), REDUP);
    }

    fn beranda(&mut self, ui: &mut egui::Ui) {
        let penuh = ui.available_width();
        ui.horizontal_top(|ui| {
            ui.allocate_ui(vec2(penuh * 0.66, 196.0), |ui| self.hero(ui));
            ui.vertical(|ui| {
                kartu(ui, "Akun aktif", |ui| {
                    let nama = self.data.nama_akun().unwrap_or("Belum masuk");
                    ui.label(nama);
                    if ui.button("Kelola akun").clicked() { self.halaman = 5; }
                });
                kartu(ui, "Performa", |ui| {
                    ui.label(RichText::new(format!("{} MB, {} FPS", self.opsi.ram, self.opsi.fps)).color(SIAN));
                    if ui.button("Atur").clicked() { self.halaman = 3; }
                });
            });
        });
        ui.label(RichText::new("Instans terbaru").strong());
        let lebar = ((ui.available_width() - 24.0) / 4.0).max(110.0);
        ui.horizontal_wrapped(|ui| {
            for (i, (nama, versi)) in self.data.instans.iter().enumerate() {
                let aktif = i == self.data.pilih;
                let b = egui::Button::new(format!("{nama}\n{versi}")).fill(PANEL)
                    .stroke(egui::Stroke::new(1.0, if aktif { UNGU } else { GARIS }));
                if ui.add_sized([lebar, 56.0], b).clicked() { self.data.pilih = i; }
            }
        });
    }

    fn terapkan(&mut self) {
        let o = &self.opsi;
        let l = &o.lain;
        let mut n: Vec<(&str, String)> = vec![
            ("renderDistance", o.render.to_string()),
            ("simulationDistance", o.simulasi.to_string()),
            ("maxFps", o.fps.to_string()),
            ("enableVsync", o.vsync.to_string()),
            ("entityShadows", o.bayangan.to_string()),
            ("particles", o.partikel.to_string()),
            ("entityDistanceScaling", (l.jarak_entity as f32 / 100.0).to_string()),
            ("mipmapLevels", l.mipmap.to_string()),
            ("biomeBlendRadius", l.blend.to_string()),
            ("renderClouds", format!("\"{}\"", l.awan)),
            ("ao", l.cahaya_halus.to_string()),
            ("graphicsMode", u8::from(l.fancy).to_string()),
            ("fullscreen", l.layar_penuh.to_string()),
        ];
        let kunci = ["key_key.attack", "key_key.use", "key_key.hotbar.1", "key_key.hotbar.2", "key_key.hotbar.3", "key_key.swapOffhand"];
        n.extend(kunci.into_iter().zip(self.data.tombol.iter().map(|t| game::kode_tombol(t))));
        self.status = match game::tulis_options(&self.data.folder_instans(), &n) {
            Ok(()) => "options.txt tersimpan",
            Err(_) => "Gagal menulis options.txt",
        };
    }

    fn pengoptimal(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            if ui.button("CPvP FPS Maksimal").clicked() { self.opsi = CPVP; }
            if ui.button("Seimbang").clicked() { self.opsi = SEIMBANG; }
        });
        let o = &mut self.opsi;
        if o.lain.skala == 0 { o.lain = LAIN; }
        ui.columns(2, |k| {
            kartu(&mut k[0], "Tampilan", |ui| {
        ui.add(egui::Slider::new(&mut o.render, 2..=32).text("Render distance"));
        ui.add(egui::Slider::new(&mut o.simulasi, 5..=32).text("Simulation distance"));
        ui.checkbox(&mut o.bayangan, "Bayangan entity");
        egui::ComboBox::from_label("Partikel").show_index(ui, &mut o.partikel, 3, |i| ["Semua", "Dikurangi", "Minimal"][i]);
        let l = &mut o.lain;
        ui.add(egui::Slider::new(&mut l.jarak_entity, 50..=500).step_by(25.0).suffix("%").text("Jarak entity"));
        ui.add(egui::Slider::new(&mut l.skala, 50..=100).suffix("%").text("Skala resolusi"));
        ui.add(egui::Slider::new(&mut l.mipmap, 0..=4).text("Mipmap"));
        ui.add(egui::Slider::new(&mut l.blend, 0..=7).text("Biome blend"));
        ui.checkbox(&mut l.fancy, "Grafis fancy");
        ui.checkbox(&mut l.awan, "Awan");
        ui.checkbox(&mut l.cahaya_halus, "Smooth lighting");
            });
            kartu(&mut k[1], "Performa", |ui| {
                let l = &mut o.lain;
        let inti = game::big_core();
        ui.checkbox(&mut l.big_core, "Paksa big core");
        ui.label(RichText::new(if inti.is_empty() { "Big core tidak terdeteksi".to_owned() } else { format!("Big core: CPU {inti:?}") }).color(REDUP).size(11.0));
        ui.label(RichText::new("Aktif setelah mesin game tersambung").color(REDUP).size(11.0));
        ui.checkbox(&mut l.layar_penuh, "Layar penuh");
        ui.checkbox(&mut l.refresh_tinggi, "Refresh rate tinggi");
        egui::ComboBox::from_label("Renderer").show_index(ui, &mut l.renderer, 3, |i| ["MobileGlues", "GL4ES", "Zink"][i]);
        ui.add(egui::TextEdit::singleline(&mut l.argumen).hint_text("Argumen Java"));
        ui.add(egui::Slider::new(&mut o.fps, 30..=260).custom_formatter(|v, _| if v >= 260.0 { "Tanpa batas".into() } else { format!("{v:.0}") }).text("Maks FPS"));
        ui.checkbox(&mut o.vsync, "VSync (menambah delay)");
        ui.add(egui::Slider::new(&mut o.ram, 1024..=8192).step_by(256.0).text("RAM (MB)"));
            });
            kartu(&mut k[1], "Mod optimasi", |ui| {
        for (aktif, nama) in o.mods.iter_mut().zip(MODS) {
            ui.checkbox(aktif, nama);
        }
                self.data.optimasi(ui, o.mods);
            });
        });
        ui.horizontal(|ui| {
            if ui.button("Terapkan ke instans").clicked() { self.terapkan(); }
            ui.label(self.status);
        });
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
        #[cfg(target_os = "android")]
        layar_penuh(ctx);
        let bingkai = egui::Frame::new().fill(PANEL).inner_margin(8);
        egui::SidePanel::left("laci").resizable(false).exact_width(150.0).frame(bingkai).show_animated(ctx, self.menu, |ui| {
            ui.label(RichText::new("CrystalLauncher").strong().color(SIAN));
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (i, nama) in MENU.iter().enumerate() {
                    let pilih = self.halaman == i;
                    let b = egui::Button::new(*nama).fill(if pilih { UNGU.gamma_multiply(0.3) } else { PANEL })
                        .stroke(egui::Stroke::new(1.0, if pilih { UNGU } else { PANEL }));
                    if ui.add_sized([ui.available_width(), 32.0], b).clicked() { self.halaman = i; }
                }
            });
        });
        egui::TopBottomPanel::top("atas").frame(egui::Frame::new().fill(BG).inner_margin(8)).show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("☰").clicked() { self.menu = !self.menu; }
                ui.heading(MENU[self.halaman]);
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
static APP: std::sync::OnceLock<winit::platform::android::activity::AndroidApp> = std::sync::OnceLock::new();

// sembunyikan bar status dan navigasi setiap kali jendela mendapat fokus
#[cfg(target_os = "android")]
fn layar_penuh(ctx: &egui::Context) {
    use jni::objects::{JObject, JValue};
    let fokus = ctx.input(|i| i.focused);
    let id = egui::Id::new("fokus");
    let dulu = ctx.data_mut(|d| std::mem::replace(d.get_temp_mut_or(id, false), fokus));
    let Some(app) = APP.get().filter(|_| fokus && !dulu) else { return };
    let a = app.clone();
    app.run_on_java_main_thread(Box::new(move || {
        let atur = || -> jni::errors::Result<()> {
            let vm = unsafe { jni::JavaVM::from_raw(a.vm_as_ptr().cast()) }?;
            let mut env = vm.attach_current_thread()?;
            let act = unsafe { JObject::from_raw(a.activity_as_ptr().cast()) };
            let w = env.call_method(&act, "getWindow", "()Landroid/view/Window;", &[])?.l()?;
            let v = env.call_method(&w, "getDecorView", "()Landroid/view/View;", &[])?.l()?;
            env.call_method(&v, "setSystemUiVisibility", "(I)V", &[JValue::Int(5894)])?;
            Ok(())
        };
        let _ = atur();
    }));
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    if let Some(f) = app.internal_data_path() {
        let _ = FOLDER.set(f);
    }
    let _ = APP.set(app.clone());
    if let Some(f) = app.external_data_path() {
        let _ = std::fs::create_dir_all(&f);
        let _ = IMPOR.set(f);
    }
    let opsi = eframe::NativeOptions { android_app: Some(app), ..Default::default() };
    jalankan(opsi).unwrap();
}
