use serde_json::{json, Value};
use std::sync::mpsc::Sender;

pub enum Pesan {
    Kode(String),
    Masuk { nama: String, token: String },
    Info(String),
    Versi(Vec<String>),
}

fn baca(r: Result<ureq::Response, ureq::Error>, tahap: &str) -> Result<Value, String> {
    r.map_err(|e| format!("{tahap}: {e}"))?.into_json().map_err(|e| format!("{tahap}: {e}"))
}

fn teks(v: &Value) -> Result<String, String> {
    v.as_str().map(str::to_owned).ok_or_else(|| "Jawaban server tidak lengkap".into())
}

/// Login kode perangkat Microsoft, lalu Xbox Live, XSTS, dan Minecraft.
pub fn login(id: &str, tx: &Sender<Pesan>) -> Result<Pesan, String> {
    const O: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0";
    let d = baca(ureq::post(&format!("{O}/devicecode")).send_form(&[("client_id", id), ("scope", "XboxLive.signin")]), "Kode")?;
    let kode = format!("Buka {} lalu masukkan kode {}", teks(&d["verification_uri"])?, teks(&d["user_code"])?);
    let _ = tx.send(Pesan::Kode(kode));
    let perangkat = teks(&d["device_code"])?;
    let mut jeda = d["interval"].as_u64().unwrap_or(5);
    let batas = d["expires_in"].as_u64().unwrap_or(900);
    let mulai = std::time::Instant::now();
    let ms = loop {
        if mulai.elapsed().as_secs() > batas {
            return Err("Kode kedaluwarsa".into());
        }
        std::thread::sleep(std::time::Duration::from_secs(jeda));
        let r = ureq::post(&format!("{O}/token")).send_form(&[
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"), ("client_id", id), ("device_code", &perangkat)]);
        match r {
            Ok(r) => break teks(&r.into_json::<Value>().map_err(|e| e.to_string())?["access_token"])?,
            Err(ureq::Error::Status(_, r)) => match r.into_json::<Value>().unwrap_or_default()["error"].as_str() {
                Some("authorization_pending") => {}
                Some("slow_down") => jeda += 5,
                e => return Err(e.unwrap_or("Login ditolak").to_owned()),
            },
            Err(e) => return Err(e.to_string()),
        }
    };
    let xbl = baca(ureq::post("https://user.auth.xboxlive.com/user/authenticate").send_json(json!({
        "Properties": {"AuthMethod": "RPS", "SiteName": "user.auth.xboxlive.com", "RpsTicket": format!("d={ms}")},
        "RelyingParty": "http://auth.xboxlive.com", "TokenType": "JWT"})), "Xbox")?;
    let xsts = baca(ureq::post("https://xsts.auth.xboxlive.com/xsts/authorize").send_json(json!({
        "Properties": {"SandboxId": "RETAIL", "UserTokens": [teks(&xbl["Token"])?]},
        "RelyingParty": "rp://api.minecraftservices.com/", "TokenType": "JWT"})), "XSTS")?;
    let identitas = format!("XBL3.0 x={};{}", teks(&xsts["DisplayClaims"]["xui"][0]["uhs"])?, teks(&xsts["Token"])?);
    let mc = baca(ureq::post("https://api.minecraftservices.com/authentication/login_with_xbox")
        .send_json(json!({"identityToken": identitas})), "Minecraft")?;
    let token = teks(&mc["access_token"])?;
    let p = baca(ureq::get("https://api.minecraftservices.com/minecraft/profile")
        .set("Authorization", &format!("Bearer {token}")).call(), "Profil Java (akun harus punya Java Edition)")?;
    Ok(Pesan::Masuk { nama: teks(&p["name"])?, token })
}

pub fn unggah_skin(token: &str, slim: bool) -> Result<Pesan, String> {
    let png = std::fs::read(crate::folder_impor().join("skin.png")).map_err(|_| "skin.png tidak ditemukan di folder impor")?;
    let batas = "----crystal7f3a";
    let varian = if slim { "slim" } else { "classic" };
    let mut badan = format!("--{batas}\r\nContent-Disposition: form-data; name=\"variant\"\r\n\r\n{varian}\r\n--{batas}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"skin.png\"\r\nContent-Type: image/png\r\n\r\n").into_bytes();
    badan.extend(png);
    badan.extend(format!("\r\n--{batas}--\r\n").bytes());
    ureq::post("https://api.minecraftservices.com/minecraft/profile/skins")
        .set("Authorization", &format!("Bearer {token}"))
        .set("Content-Type", &format!("multipart/form-data; boundary={batas}"))
        .send_bytes(&badan).map_err(|e| e.to_string())?;
    Ok(Pesan::Info("Skin terpasang".into()))
}
