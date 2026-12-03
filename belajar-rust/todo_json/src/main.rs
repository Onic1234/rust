use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};

const FILE_DB: &str = "tasks.json";

// Trait Serialize & Deserialize otomatis membuat struct ini bisa jadi JSON
#[derive(Serialize, Deserialize, Debug)]
struct Task {
    id: u32,
    judul: String,
    selesai: bool,
}

fn main() {
    // Load data dari tasks.json saat aplikasi mulai (kalau belum ada, buat Vec kosong)
    let mut tasks = muat_data().unwrap_or_else(|_| Vec::new());

    loop {
        println!("\n=== TASK MANAGER (PERSISTENT JSON) ===");
        if tasks.is_empty() {
            println!("(Belum ada tugas tersimpan)");
        } else {
            for t in &tasks {
                let status = if t.selesai { "[x]" } else { "[ ]" };
                println!("{}. {} {}", t.id, status, t.judul);
            }
        }

        println!("\nMenu: [1] Tambah  [2] Tandai Selesai  [3] Hapus  [0] Keluar");
        let aksi = baca_input("Pilih aksi: ");

        match aksi.trim() {
            "1" => {
                let judul = baca_input("Judul tugas: ");
                let id_baru = tasks.last().map(|t| t.id + 1).unwrap_or(1);

                tasks.push(Task {
                    id: id_baru,
                    judul: judul.trim().to_string(),
                    selesai: false,
                });

                simpan_data(&tasks).expect("Gagal menyimpan ke file");
                println!("-> Tugas tersimpan ke {}!", FILE_DB);
            }
            "2" => {
                let id_target: u32 = baca_input("ID tugas yang selesai: ").trim().parse().unwrap_or(0);
                if let Some(task) = tasks.iter_mut().find(|t| t.id == id_target) {
                    task.selesai = true;
                    simpan_data(&tasks).expect("Gagal menyimpan perubahan");
                    println!("-> Status diperbarui!");
                } else {
                    println!("-> ID tidak ditemukan.");
                }
            }
            "3" => {
                let id_target: u32 = baca_input("ID tugas yang dihapus: ").trim().parse().unwrap_or(0);
                let jumlah_awal = tasks.len();
                // retain() mempertahankan elemen yang memenuhi kondisi
                tasks.retain(|t| t.id != id_target);

                if tasks.len() < jumlah_awal {
                    simpan_data(&tasks).expect("Gagal menyimpan perubahan");
                    println!("-> Tugas dihapus!");
                } else {
                    println!("-> ID tidak ditemukan.");
                }
            }
            "0" => break,
            _ => println!("Pilihan tidak valid."),
        }
    }
}

// Contoh penggunaan operator '?' untuk meneruskan Result<T, E>
fn simpan_data(tasks: &Vec<Task>) -> Result<(), Box<dyn std::error::Error>> {
    let json_string = serde_json::to_string_pretty(tasks)?;
    fs::write(FILE_DB, json_string)?;
    Ok(())
}

fn muat_data() -> Result<Vec<Task>, Box<dyn std::error::Error>> {
    let isi_file = fs::read_to_string(FILE_DB)?;
    let tasks: Vec<Task> = serde_json::from_str(&isi_file)?;
    Ok(tasks)
}

fn baca_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).unwrap();
    buf
}