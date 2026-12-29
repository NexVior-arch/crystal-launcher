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
    pub ids: Vec<u32>,
    client_id: String,
    fabric: bool,
    #[serde(skip)]
    versi: Vec<String>,
    #[serde(skip)]
    yakin_hapus: Option<usize>,
    #[serde(skip)]
    token: Option<String>,
    #[serde(skip)]
    info: String,
    #[serde(skip)]
    rx: Option<std::sync::mpsc::Receiver<crate::akun::Pesan>>,
    #[serde(skip)]
    baru: String,
    #[serde(skip)]
    offline: String,
    akun: Vec<(String, bool)>,
    aktif: usize,
    slim: bool,
    pub tombol: [String; 6],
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
            ids: vec![0, 1],
            client_id: String::new(),
            fabric: true,
            versi: Vec::new(),
            yakin_hapus: None,
            token: None,
            info: String::new(),
            rx: None,
            baru: String::new(),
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
    pub fn folder_instans(&self) -> std::path::PathBuf {
        crate::folder_data().join("instans").join(self.ids[self.pilih].to_string())
    }

    fn latar_kerja(&mut self, ctx: &egui::Context, tugas: impl FnOnce(&std::sync::mpsc::Sender<crate::akun::Pesan>) -> Result<crate::akun::Pesan, String> + Send + 'static) {
        let (tx, rx) = std::sync::mpsc::channel();
        self.rx = Some(rx);
        self.info = "Memproses...".into();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let hasil = tugas(&tx).unwrap_or_else(|e| crate::akun::Pesan::Info(format!("Gagal: {e}")));
            let _ = tx.send(hasil);
            ctx.request_repaint();
        });
    }

    fn cek_pesan(&mut self, ctx: &egui::Context) {
        use crate::akun::Pesan;
        let Some(rx) = &self.rx else { return };
        ctx.request_repaint_after(std::time::Duration::from_millis(300));
        let Ok(pesan) = rx.try_recv() else { return };
        match pesan {
            Pesan::Versi(v) => { self.info = format!("{} versi", v.len()); self.versi = v; self.rx = None; }
            Pesan::Kode(k) => self.info = k,
            Pesan::Info(s) => { self.info = s; self.rx = None; }
            Pesan::Masuk { nama, token } => {
                self.akun.retain(|a| !(a.1 && a.0 == nama));
                self.akun.push((nama, true));
                self.aktif = self.akun.len() - 1;
                self.token = Some(token);
                self.info = "Login berhasil".into();
                self.rx = None;
            }
        }
    }

    pub fn optimasi(&mut self, ui: &mut Ui, pilihan: [bool; 5]) {
        let (status, bebas) = self.toko.status_kini();
        ui.label(status);
        if ui.add_enabled(bebas, Button::new("Pasang mod yang dicentang")).clicked() {
            let slug = ["sodium", "lithium", "ferrite-core", "immediatelyfast", "entityculling"];
            let daftar = slug.iter().zip(pilihan).filter(|p| p.1).map(|p| p.0.to_string()).collect();
            let folder = self.folder_instans().join("mods");
            self.toko.pasang_banyak(ui.ctx(), daftar, self.instans[self.pilih].1.clone(), folder);
        }
    }

    pub fn nama_akun(&self) -> Option<&str> {
        self.akun.get(self.aktif).map(|a| a.0.as_str())
    }
}

fn nanti(ui: &mut Ui, label: &str) {
    ui.add_enabled(false, Button::new(label)).on_disabled_hover_text("Belum tersambung");
}

pub fn instans(ui: &mut Ui, d: &mut Data) {
    ui.columns(2, |k| {
        crate::tema::kartu(&mut k[0], "Daftar instans", |ui| {
            ui.horizontal(|ui| {
                ui.add(TextEdit::singleline(&mut d.baru).hint_text("Nama instans").desired_width(150.0));
                if ui.button("Buat").clicked() && !d.baru.trim().is_empty() {
                    d.ids.push(d.ids.iter().max().map_or(0, |m| m + 1));
                    d.instans.push((d.baru.trim().to_owned(), "1.21.4".into()));
                    d.pilih = d.instans.len() - 1;
                    d.baru.clear();
                }
            });
            for (i, (nama, versi)) in d.instans.iter().enumerate() {
                ui.selectable_value(&mut d.pilih, i, format!("{nama}  ({versi})"));
            }
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("Versi");
                ui.add(TextEdit::singleline(&mut d.instans[d.pilih].1).desired_width(80.0));
            });
            let yakin = d.yakin_hapus == Some(d.pilih);
            let teks = if yakin { "Ketuk lagi untuk hapus beserta isinya" } else { "Hapus instans" };
            if ui.add_enabled(d.instans.len() > 1, Button::new(teks)).clicked() {
                if yakin {
                    let folder = d.folder_instans();
                    if !folder.exists() || std::fs::remove_dir_all(folder).is_ok() {
                        d.instans.remove(d.pilih);
                        d.ids.remove(d.pilih);
                        d.pilih = 0;
                    }
                    d.yakin_hapus = None;
                } else {
                    d.yakin_hapus = Some(d.pilih);
                }
            }
        });
        crate::tema::kartu(&mut k[0], "Minecraft", |ui| minecraft(ui, d));
        let folder = d.folder_instans().join("mods");
        crate::tema::kartu(&mut k[1], "Mod terpasang", |ui| daftar_mod(ui, &folder));
    });
}

fn minecraft(ui: &mut Ui, d: &mut Data) {
    d.cek_pesan(ui.ctx());
    let bebas = d.rx.is_none();
    if ui.add_enabled(bebas, Button::new("Muat daftar versi")).clicked() {
        d.latar_kerja(ui.ctx(), |_| crate::pasang::daftar_versi());
    }
    let p = d.pilih;
    egui::ComboBox::from_label("Versi").selected_text(d.instans[p].1.clone()).show_ui(ui, |ui| {
        for v in &d.versi {
            ui.selectable_value(&mut d.instans[p].1, v.clone(), v);
        }
    });
    ui.checkbox(&mut d.fabric, "Pakai Fabric");
    let punya = d.akun.iter().any(|a| a.1);
    if ui.add_enabled(bebas && punya, Button::new("Instal").fill(crate::tema::UNGU)).clicked() {
        let (v, fabric) = (d.instans[p].1.clone(), d.fabric);
        d.latar_kerja(ui.ctx(), move |tx| crate::pasang::pasang(&v, fabric, tx));
    }
    if !punya {
        ui.label("Login Microsoft dulu untuk mengunduh game.");
    }
    ui.label(&d.info);
}

// Mod dimatikan dengan menambah akhiran .disabled, jadi file tidak dihapus.
fn daftar_mod(ui: &mut Ui, folder: &std::path::Path) {
    let mut file: Vec<String> = std::fs::read_dir(folder).into_iter().flatten().flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.ends_with(".jar") || n.ends_with(".jar.disabled"))
        .collect();
    file.sort();
    if file.is_empty() {
        ui.label("Belum ada mod. Pasang dari menu Mod.");
    }
    for n in file {
        let dasar = n.trim_end_matches(".disabled");
        let mut aktif = dasar.len() == n.len();
        if ui.checkbox(&mut aktif, dasar).changed() {
            let tujuan = if aktif { dasar.to_owned() } else { format!("{dasar}.disabled") };
            let _ = std::fs::rename(folder.join(&n), folder.join(tujuan));
        }
    }
}

pub fn modrinth(ui: &mut Ui, d: &mut Data) {
    crate::tema::kartu(ui, "", |ui| modrinth_isi(ui, d));
}

fn modrinth_isi(ui: &mut Ui, d: &mut Data) {
    let versi = d.instans[d.pilih].1.clone();
    let folder = d.folder_instans();
    d.toko.tampil(ui, &versi, folder);
}

pub fn akun(ui: &mut Ui, d: &mut Data) {
    crate::tema::kartu(ui, "", |ui| akun_isi(ui, d));
}

fn akun_isi(ui: &mut Ui, d: &mut Data) {
    d.cek_pesan(ui.ctx());
    ui.add(TextEdit::singleline(&mut d.client_id).hint_text("Client ID Azure").desired_width(320.0));
    let bisa = d.rx.is_none() && !d.client_id.trim().is_empty();
    if ui.add_enabled(bisa, Button::new("Login Microsoft")).clicked() {
        let id = d.client_id.trim().to_owned();
        d.latar_kerja(ui.ctx(), move |tx| crate::akun::login(&id, tx));
    }
    ui.add(egui::Label::new(&d.info).selectable(true));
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
    d.cek_pesan(ui.ctx());
    ui.label(format!("Taruh skin.png di: {}", crate::folder_impor().display()));
    if ui.add_enabled(d.token.is_some() && d.rx.is_none(), Button::new("Unggah dan pakai")).clicked() {
        if let Some(t) = d.token.clone() {
            let slim = d.slim;
            d.latar_kerja(ui.ctx(), move |_| crate::akun::unggah_skin(&t, slim));
        }
    }
    ui.label(&d.info);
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
