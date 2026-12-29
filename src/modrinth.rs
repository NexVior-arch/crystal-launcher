use eframe::egui::{self, TextEdit, Ui};
use serde_json::Value;
use sha1::{Digest, Sha1};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};

const API: &str = "https://api.modrinth.com/v2";
const AGEN: &str = "CrystalLauncher/0.2";
const JENIS: [(&str, &str, &str); 3] = [("Mod", "mod", "mods"), ("Resource pack", "resourcepack", "resourcepacks"), ("Shader", "shader", "shaderpacks")];

enum Pesan {
    Hasil(Vec<(String, String)>),
    Info(String),
}

#[derive(Default)]
pub struct Toko {
    cari: String,
    jenis: usize,
    hasil: Vec<(String, String)>,
    status: String,
    rx: Option<Receiver<Pesan>>,
}

fn ambil(url: &str, query: &[(&str, &str)]) -> Result<Value, String> {
    let mut req = ureq::get(url).set("User-Agent", AGEN);
    for (k, v) in query {
        req = req.query(k, v);
    }
    req.call().map_err(|e| e.to_string())?.into_json().map_err(|e| e.to_string())
}

fn cari(kata: &str, jenis: &str, versi: &str) -> Result<Pesan, String> {
    let mut facets = format!(r#"[["project_type:{jenis}"],["versions:{versi}"]"#);
    if jenis == "mod" {
        facets.push_str(r#",["categories:fabric"]"#);
    }
    facets.push(']');
    let data = ambil(&format!("{API}/search"), &[("query", kata), ("facets", &facets)])?;
    let hasil = data["hits"].as_array().ok_or("Jawaban Modrinth tidak dikenal")?.iter()
        .filter_map(|h| Some((h["project_id"].as_str()?.to_owned(), h["title"].as_str()?.to_owned())))
        .collect();
    Ok(Pesan::Hasil(hasil))
}

fn pasang_semua(awal: Vec<String>, jenis: &str, versi: &str, folder: &Path) -> Result<Pesan, String> {
    let mut antre = awal;
    let mut sudah = std::collections::HashSet::new();
    let mut gagal = Vec::new();
    while let Some(id) = antre.pop() {
        if sudah.insert(id.clone()) {
            if let Err(e) = pasang(&id, jenis, versi, folder, &mut antre) {
                gagal.push(format!("{id}: {e}"));
            }
        }
    }
    let ok = sudah.len() - gagal.len();
    Ok(Pesan::Info(format!("{ok} terpasang. {}", gagal.join(", "))))
}

fn pasang(id: &str, jenis: &str, versi: &str, folder: &Path, antre: &mut Vec<String>) -> Result<(), String> {
    let gv = format!(r#"["{versi}"]"#);
    let mut query = vec![("game_versions", gv.as_str())];
    if jenis == "mod" {
        query.push(("loaders", r#"["fabric"]"#));
    }
    let data = ambil(&format!("{API}/project/{id}/version"), &query)?;
    let files = data[0]["files"].as_array().ok_or("Tidak ada versi yang cocok")?;
    let file = files.iter().find(|f| f["primary"] == true).or(files.first()).ok_or("File kosong")?;
    let url = file["url"].as_str().ok_or("URL tidak ada")?;
    let nama = file["filename"].as_str().and_then(|n| Path::new(n).file_name()).ok_or("Nama file tidak valid")?;

    let mut isi = Vec::new();
    ureq::get(url).set("User-Agent", AGEN).call().map_err(|e| e.to_string())?
        .into_reader().read_to_end(&mut isi).map_err(|e| e.to_string())?;
    let sha: String = Sha1::digest(&isi).iter().map(|b| format!("{b:02x}")).collect();
    if file["hashes"]["sha1"].as_str() != Some(sha.as_str()) {
        return Err("File rusak (hash tidak cocok), coba lagi".into());
    }
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    std::fs::write(folder.join(nama), isi).map_err(|e| e.to_string())?;
    for d in data[0]["dependencies"].as_array().into_iter().flatten() {
        if d["dependency_type"] == "required" {
            antre.extend(d["project_id"].as_str().map(str::to_owned));
        }
    }
    Ok(())
}

impl Toko {
    fn jalankan(&mut self, ctx: &egui::Context, tugas: impl FnOnce() -> Result<Pesan, String> + Send + 'static) {
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        self.rx = Some(rx);
        self.status = "Memproses...".into();
        std::thread::spawn(move || {
            let _ = tx.send(tugas().unwrap_or_else(|e| Pesan::Info(format!("Gagal: {e}"))));
            ctx.request_repaint();
        });
    }

    pub fn pasang_banyak(&mut self, ctx: &egui::Context, daftar: Vec<String>, versi: String, folder: PathBuf) {
        self.jalankan(ctx, move || pasang_semua(daftar, "mod", &versi, &folder));
    }

    pub fn status_kini(&mut self) -> (&str, bool) {
        if let Some(Pesan::Info(s)) = self.rx.as_ref().and_then(|r| r.try_recv().ok()) {
            self.status = s;
            self.rx = None;
        }
        (&self.status, self.rx.is_none())
    }

    pub fn tampil(&mut self, ui: &mut Ui, versi: &str, instans: PathBuf) {
        if let Some(pesan) = self.rx.as_ref().and_then(|r| r.try_recv().ok()) {
            self.rx = None;
            match pesan {
                Pesan::Hasil(h) => {
                    self.status = format!("{} hasil", h.len());
                    self.hasil = h;
                }
                Pesan::Info(s) => self.status = s,
            }
        }
        let bebas = self.rx.is_none();
        ui.add_enabled_ui(bebas, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (i, j) in JENIS.iter().enumerate() {
                    if ui.selectable_value(&mut self.jenis, i, j.0).changed() {
                        self.hasil.clear();
                    }
                }
            });
            ui.add(TextEdit::singleline(&mut self.cari).hint_text("Cari di Modrinth").desired_width(f32::INFINITY));
        });
        let (_, jenis, sub) = JENIS[self.jenis];
        if ui.add_enabled(bebas, egui::Button::new("Cari")).clicked() {
            let (kata, v) = (self.cari.clone(), versi.to_owned());
            self.jalankan(ui.ctx(), move || cari(&kata, jenis, &v));
        }
        ui.label(format!("Untuk Minecraft {versi}. {}", self.status));
        let mut dipilih = None;
        for (id, judul) in &self.hasil {
            crate::tema::kartu(ui, "", |ui| {
                ui.horizontal(|ui| {
                    if ui.add_enabled(bebas, egui::Button::new("Pasang").fill(crate::tema::UNGU)).clicked() {
                        dipilih = Some(id.clone());
                    }
                    ui.strong(judul);
                });
            });
        }
        if let Some(id) = dipilih {
            let (v, folder) = (versi.to_owned(), instans.join(sub));
            self.jalankan(ui.ctx(), move || pasang_semua(vec![id], jenis, &v, &folder));
        }
    }
}
