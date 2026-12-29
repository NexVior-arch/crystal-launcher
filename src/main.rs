fn main() -> eframe::Result {
    let mut opsi = eframe::NativeOptions::default();
    opsi.viewport = opsi.viewport.with_inner_size([873.0, 393.0]); // ukuran HP landscape
    crystal_launcher::jalankan(opsi)
}
