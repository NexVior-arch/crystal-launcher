use crate::{halaman::Data, Opsi};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Simpanan {
    pub opsi: Opsi,
    pub gerak: bool,
    pub data: Data,
}

fn jalur() -> std::path::PathBuf {
    crate::folder_data().join("pengaturan.json")
}

pub fn muat() -> Option<Simpanan> {
    let teks = std::fs::read_to_string(jalur()).ok()?;
    match serde_json::from_str::<Simpanan>(&teks) {
        Ok(mut s) if !s.data.instans.is_empty() => {
            if s.data.ids.len() != s.data.instans.len() {
                s.data.ids = (0..s.data.instans.len() as u32).collect();
            }
            s.data.pilih = s.data.pilih.min(s.data.instans.len() - 1);
            Some(s)
        }
        _ => {
            // simpan salinan supaya data lama tidak langsung tertimpa
            let _ = std::fs::rename(jalur(), jalur().with_extension("rusak"));
            None
        }
    }
}

pub fn tulis(teks: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(crate::folder_data())?;
    let sementara = jalur().with_extension("tmp");
    std::fs::write(&sementara, teks)?;
    std::fs::rename(sementara, jalur())
}
