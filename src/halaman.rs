use eframe::egui::{self, Button, Color32, Key, PointerButton, RichText, TextEdit, Ui};

const SIAN: Color32 = Color32::from_rgb(34, 211, 238);
const AKSI: [&str; 6] = ["Serang", "Pakai / taruh", "Slot obsidian", "Slot crystal", "Slot totem", "Tukar offhand"];

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Data {
    #[serde(skip)]
    toko: crate::modrinth::Toko,
    pub instans: Vec<(String, String)>,
    pub pilih: usize,
    #[serde(skip)]
    baru: String,
    tab_instans: usize,
    mods_aktif: [bool; 3],
    #[serde(skip)]
    offline: String,
    akun: Vec<(String, bool)>,
    aktif: usize,
    slim: bool,
    tombol: [String; 6],
    #[serde(skip)]
    menunggu: Option<usize>,
    bahasa: usize,
}

impl Default for Data {
    fn default() -> Self {
        Self {
            toko: Default::default(),
            instans: vec![("Survival Utama".into(), "1.21.4".into()), ("Lab Redstone".into(), "1.21.1".into())],
            pilih: 0,
            baru: String::new(),
            tab_instans: 0,
            mods_aktif: [true; 3],
            offline: String::new(),
            akun: Vec::new(),
            aktif: 0,
            slim: false,
            tombol: ["Klik kiri", "Klik kanan", "1", "2", "Mouse 4", "F"].map(String::from),
            menunggu: None,
            bahasa: 0,
        }
    }
}

impl Data {
    pub fn nama_akun(&self) -> Option<&str> {
        self.akun.get(self.aktif).map(|a| a.0.as_str())
    }
}

fn tab(ui: &mut Ui, pilih: &mut usize, nama: &[&str]) {
    ui.horizontal_wrapped(|ui| {
        for (i, n) in nama.iter().enumerate() {
            ui.selectable_value(pilih, i, *n);
        }
    });
    ui.separator();
}

fn nanti(ui: &mut Ui, label: &str) {
    ui.add_enabled(false, Button::new(label)).on_disabled_hover_text("Belum tersambung");
}

pub fn instans(ui: &mut Ui, d: &mut Data) {
    crate::tema::kartu(ui, "", |ui| instans_isi(ui, d));
}

fn instans_isi(ui: &mut Ui, d: &mut Data) {
    ui.horizontal_wrapped(|ui| {
        ui.add(TextEdit::singleline(&mut d.baru).hint_text("Nama instans").desired_width(180.0));
        if ui.button("Buat").clicked() && !d.baru.trim().is_empty() {
            d.instans.push((d.baru.trim().to_owned(), "1.21.4".into()));
            d.baru.clear();
        }
        nanti(ui, "Impor .mrpack");
        nanti(ui, "Impor world .zip");
    });
    for (i, (nama, versi)) in d.instans.iter().enumerate() {
        ui.selectable_value(&mut d.pilih, i, format!("{nama}  ({versi})"));
    }
    ui.separator();
    tab(ui, &mut d.tab_instans, &["Mod", "World", "Resource pack"]);
    if d.tab_instans == 0 {
        for (aktif, nama) in d.mods_aktif.iter_mut().zip(["Sodium", "Lithium", "FerriteCore"]) {
            ui.checkbox(aktif, nama);
        }
    } else {
        ui.label("Belum ada isi. Impor file untuk menambahkan.");
    }
}

pub fn modrinth(ui: &mut Ui, d: &mut Data) {
    crate::tema::kartu(ui, "", |ui| modrinth_isi(ui, d));
}

fn modrinth_isi(ui: &mut Ui, d: &mut Data) {
    let versi = d.instans[d.pilih].1.clone();
    let folder = crate::folder_data().join("instans").join(d.pilih.to_string());
    d.toko.tampil(ui, &versi, folder);
}

pub fn akun(ui: &mut Ui, d: &mut Data) {
    crate::tema::kartu(ui, "", |ui| akun_isi(ui, d));
}

fn akun_isi(ui: &mut Ui, d: &mut Data) {
    nanti(ui, "Login Microsoft");
    let punya_java = d.akun.iter().any(|a| a.1);
    ui.add_enabled_ui(punya_java, |ui| {
        ui.horizontal(|ui| {
            ui.add(TextEdit::singleline(&mut d.offline).hint_text("Nama offline").char_limit(16));
            if ui.button("Tambah offline").clicked() && d.offline.len() >= 3 {
                d.akun.push((std::mem::take(&mut d.offline), false));
            }
        });
    });
    if !punya_java {
        ui.label("Akun offline terbuka setelah login Microsoft yang punya Java Edition.");
    }
    for (i, (nama, online)) in d.akun.iter().enumerate() {
        let jenis = if *online { "Online" } else { "Offline" };
        ui.selectable_value(&mut d.aktif, i, format!("{nama}  ({jenis})"));
    }
}

pub fn skin(ui: &mut Ui, d: &mut Data) {
    crate::tema::kartu(ui, "", |ui| skin_isi(ui, d));
}

fn skin_isi(ui: &mut Ui, d: &mut Data) {
    ui.group(|ui| {
        ui.set_min_size(egui::vec2(200.0, 220.0));
        ui.centered_and_justified(|ui| ui.label("Pratinjau skin"));
    });
    ui.horizontal(|ui| {
        ui.selectable_value(&mut d.slim, false, "Classic");
        ui.selectable_value(&mut d.slim, true, "Slim");
    });
    nanti(ui, "Unggah PNG");
    nanti(ui, "Pakai");
    ui.label("Skin offline hanya terlihat di perangkat sendiri.");
}

pub fn kontrol(ui: &mut Ui, d: &mut Data) {
    crate::tema::kartu(ui, "", |ui| kontrol_isi(ui, d));
}

fn kontrol_isi(ui: &mut Ui, d: &mut Data) {
    ui.label("Satu tombol untuk satu aksi.");
    if let Some(i) = d.menunggu {
        let masukan = ui.input(|input| {
            input.events.iter().find_map(|e| match e {
                egui::Event::Key { key, pressed: true, .. } => Some((*key != Key::Escape).then(|| key.name().to_owned())),
                egui::Event::PointerButton { button, pressed: true, .. } => Some(Some(match button {
                    PointerButton::Primary => "Klik kiri",
                    PointerButton::Secondary => "Klik kanan",
                    PointerButton::Middle => "Klik tengah",
                    PointerButton::Extra1 => "Mouse 4",
                    PointerButton::Extra2 => "Mouse 5",
                }.to_owned())),
                _ => None,
            })
        });
        if let Some(hasil) = masukan {
            if let Some(nama) = hasil {
                d.tombol[i] = nama;
            }
            d.menunggu = None;
        }
    }
    egui::Grid::new("tombol").striped(true).num_columns(2).show(ui, |ui| {
        for (i, aksi) in AKSI.iter().enumerate() {
            ui.label(*aksi);
            let teks = if d.menunggu == Some(i) { "Tekan tombol..." } else { &d.tombol[i] };
            if ui.button(teks).clicked() {
                d.menunggu = Some(i);
            }
            ui.end_row();
        }
    });
    let ganda = (0..6).any(|a| (a + 1..6).any(|b| d.tombol[a] == d.tombol[b]));
    if ganda {
        ui.label(RichText::new("Ada tombol yang dipakai dua aksi.").color(SIAN));
    }
}

pub fn pengaturan(ui: &mut Ui, d: &mut Data, gerak: &mut bool) {
    crate::tema::kartu(ui, "", |ui| pengaturan_isi(ui, d, gerak));
}

fn pengaturan_isi(ui: &mut Ui, d: &mut Data, gerak: &mut bool) {
    ui.heading("Tampilan");
    ui.checkbox(gerak, "Latar bergerak");
    egui::ComboBox::from_label("Bahasa").show_index(ui, &mut d.bahasa, 2, |i| ["Indonesia", "English"][i]);
    ui.heading("Penyimpanan dan Java");
    nanti(ui, "Bersihkan cache");
    nanti(ui, "Kelola Java runtime");
    ui.heading("Log");
    ui.label("Belum ada log. Jalankan game dulu.");
}
