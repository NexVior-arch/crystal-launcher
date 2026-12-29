use std::path::Path;

/// Core dengan frekuensi tertinggi. Kosong kalau semua core setara atau tidak terbaca.
pub fn big_core() -> Vec<usize> {
    let f: Vec<(usize, u64)> = (0..16).filter_map(|i| {
        let p = format!("/sys/devices/system/cpu/cpu{i}/cpufreq/cpuinfo_max_freq");
        Some((i, std::fs::read_to_string(p).ok()?.trim().parse().ok()?))
    }).collect();
    let kecil = f.iter().map(|c| c.1).min().unwrap_or(0);
    f.iter().filter(|c| c.1 > kecil).map(|c| c.0).collect()
}

pub fn kode_tombol(nama: &str) -> String {
    match nama {
        "Klik kiri" => "key.mouse.left".into(),
        "Klik kanan" => "key.mouse.right".into(),
        "Klik tengah" => "key.mouse.middle".into(),
        "Mouse 4" => "key.mouse.4".into(),
        "Mouse 5" => "key.mouse.5".into(),
        n => format!("key.keyboard.{}", n.to_lowercase()),
    }
}

/// Ubah baris yang dikelola launcher, baris lain dibiarkan.
pub fn tulis_options(folder: &Path, nilai: &[(&str, String)]) -> std::io::Result<()> {
    let jalur = folder.join("options.txt");
    let lama = match std::fs::read_to_string(&jalur) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    let mut baris: Vec<String> = lama.lines()
        .filter(|l| !nilai.iter().any(|(k, _)| l.split_once(':').is_some_and(|x| x.0 == *k)))
        .map(str::to_owned).collect();
    baris.extend(nilai.iter().map(|(k, v)| format!("{k}:{v}")));
    std::fs::create_dir_all(folder)?;
    std::fs::write(jalur, baris.join("\n") + "\n")
}
