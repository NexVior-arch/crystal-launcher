use crate::akun::Pesan;
use serde_json::Value;
use sha1::{Digest, Sha1};
use std::io::Read;
use std::path::PathBuf;
use std::sync::{mpsc::Sender, Mutex};

const MANIFEST: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
const FABRIC: &str = "https://meta.fabricmc.net/v2/versions/loader";

struct File {
    url: String,
    tujuan: PathBuf,
    sha1: Option<String>,
}

fn unduh(a: &ureq::Agent, url: &str) -> Result<Vec<u8>, String> {
    let mut isi = Vec::new();
    a.get(url).call().map_err(|e| e.to_string())?.into_reader().read_to_end(&mut isi).map_err(|e| e.to_string())?;
    Ok(isi)
}

fn simpan(a: &ureq::Agent, f: &File) -> Result<(), String> {
    if f.tujuan.components().any(|c| c == std::path::Component::ParentDir) {
        return Err("Jalur file tidak aman".into());
    }
    let cocok = |isi: &[u8]| f.sha1.as_ref().is_none_or(|s| Sha1::digest(isi).iter().map(|b| format!("{b:02x}")).collect::<String>() == *s);
    if std::fs::read(&f.tujuan).is_ok_and(|isi| cocok(&isi)) {
        return Ok(());
    }
    let isi = unduh(a, &f.url)?;
    if !cocok(&isi) {
        return Err(format!("Hash tidak cocok: {}", f.url));
    }
    std::fs::create_dir_all(f.tujuan.parent().ok_or("Jalur kosong")?).map_err(|e| e.to_string())?;
    std::fs::write(&f.tujuan, isi).map_err(|e| e.to_string())
}

fn json(a: &ureq::Agent, url: &str) -> Result<Value, String> {
    serde_json::from_slice(&unduh(a, url)?).map_err(|e| e.to_string())
}

fn teks(v: &Value) -> Result<&str, String> {
    v.as_str().ok_or_else(|| "Data versi tidak lengkap".into())
}

pub fn daftar_versi() -> Result<Pesan, String> {
    let m = json(&ureq::agent(), MANIFEST)?;
    Ok(Pesan::Versi(m["versions"].as_array().into_iter().flatten()
        .filter(|v| v["type"] == "release").filter_map(|v| v["id"].as_str().map(str::to_owned)).collect()))
}

fn untuk_linux(lib: &Value) -> bool {
    let Some(aturan) = lib["rules"].as_array() else { return true };
    let mut boleh = false;
    for r in aturan {
        if r["os"]["name"].as_str().is_none_or(|n| n == "linux") {
            boleh = r["action"] == "allow";
        }
    }
    boleh
}

/// Unduh file game. LWJGL dilewati karena nanti disediakan mesin Android.
pub fn pasang(versi: &str, fabric: bool, tx: &Sender<Pesan>) -> Result<Pesan, String> {
    let a = ureq::agent();
    let akar = crate::folder_data().join("game");
    let m = json(&a, MANIFEST)?;
    let entri = m["versions"].as_array().and_then(|v| v.iter().find(|x| x["id"] == versi)).ok_or("Versi tidak ditemukan")?;
    let meta = json(&a, teks(&entri["url"])?)?;
    let vdir = akar.join("versions").join(versi);
    std::fs::create_dir_all(&vdir).map_err(|e| e.to_string())?;
    std::fs::write(vdir.join(format!("{versi}.json")), meta.to_string()).map_err(|e| e.to_string())?;

    let dari = |v: &Value, tujuan: PathBuf| -> Result<File, String> {
        Ok(File { url: teks(&v["url"])?.into(), tujuan, sha1: v["sha1"].as_str().map(str::to_owned) })
    };
    let mut antre = vec![dari(&meta["downloads"]["client"], vdir.join(format!("{versi}.jar")))?];
    for l in meta["libraries"].as_array().into_iter().flatten() {
        let nama = l["name"].as_str().unwrap_or("");
        let art = &l["downloads"]["artifact"];
        if untuk_linux(l) && !nama.starts_with("org.lwjgl") && art.is_object() {
            antre.push(dari(art, akar.join("libraries").join(teks(&art["path"])?))?);
        }
    }
    let idx = &meta["assetIndex"];
    let idx_file = akar.join("assets/indexes").join(format!("{}.json", teks(&idx["id"])?));
    simpan(&a, &dari(idx, idx_file.clone())?)?;
    let objek: Value = serde_json::from_slice(&std::fs::read(idx_file).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    for o in objek["objects"].as_object().into_iter().flat_map(|o| o.values()) {
        let h = teks(&o["hash"])?;
        let k = h.get(..2).ok_or("Hash aset salah")?;
        antre.push(File { url: format!("https://resources.download.minecraft.net/{k}/{h}"), tujuan: akar.join("assets/objects").join(k).join(h), sha1: Some(h.into()) });
    }
    if fabric {
        let l = json(&a, &format!("{FABRIC}/{versi}"))?;
        let loader = teks(&l[0]["loader"]["version"]).map_err(|_| "Fabric belum mendukung versi ini")?;
        let p = json(&a, &format!("{FABRIC}/{versi}/{loader}/profile/json"))?;
        std::fs::write(vdir.join("fabric.json"), p.to_string()).map_err(|e| e.to_string())?;
        for lib in p["libraries"].as_array().into_iter().flatten() {
            let bagian: Vec<&str> = teks(&lib["name"])?.split(':').collect();
            let [g, n, v] = bagian[..] else { return Err("Nama library Fabric salah".into()) };
            let jalur = format!("{}/{n}/{v}/{n}-{v}.jar", g.replace('.', "/"));
            antre.push(File { url: format!("{}{jalur}", teks(&lib["url"])?), tujuan: akar.join("libraries").join(&jalur), sha1: lib["sha1"].as_str().map(str::to_owned) });
        }
    }
    let total = antre.len();
    let antre = Mutex::new(antre);
    let galat = Mutex::new(None);
    std::thread::scope(|s| {
        for _ in 0..8 {
            let (a, antre, galat, tx) = (&a, &antre, &galat, tx.clone());
            s.spawn(move || loop {
                let (f, sisa) = {
                    let mut q = antre.lock().unwrap();
                    (q.pop(), q.len())
                };
                let Some(f) = f else { break };
                if let Err(e) = simpan(a, &f) {
                    *galat.lock().unwrap() = Some(e);
                    antre.lock().unwrap().clear();
                }
                if sisa % 25 == 0 {
                    let _ = tx.send(Pesan::Kode(format!("Mengunduh, sisa {sisa} dari {total}")));
                }
            });
        }
    });
    match galat.into_inner().unwrap() {
        Some(e) => Err(e),
        None => Ok(Pesan::Info(format!("Minecraft {versi} terunduh ({total} file)"))),
    }
}
