use comfy_table::{Attribute, Cell, Color, ContentArrangement, Table};
use std::io::{self, Write};

struct Menu {
    id: u32,
    nama: String,
    harga: u32,
    stok: u32,
}

enum StatusTransaksi {
    Berhasil { kembalian: u32 },
    StokHabis,
    UangKurang { kurang: u32 },
}

fn main() {
    let mut daftar_menu = vec![
        Menu { id: 1, nama: String::from("Es Kopi Susu"), harga: 15_000, stok: 5 },
        Menu { id: 2, nama: String::from("Es Teh Jumbo"), harga: 5_000, stok: 10 },
        Menu { id: 3, nama: String::from("Matcha Latte"), harga: 18_000, stok: 2 },
        Menu { id: 4, nama: String::from("Roti Bakar Coklat"), harga: 12_000, stok: 0 },
    ];

    let mut total_omzet: u32 = 0;

    loop {
        print!("\x1B[2J\x1B[1;1H");
        tampilkan_dashboard(&daftar_menu, total_omzet);

        let pilihan = baca_angka("\nPilih ID Menu (0 untuk keluar): ");
        if pilihan == 0 {
            println!("Kasir ditutup. Total omzet hari ini: Rp{}", total_omzet);
            break;
        }

        match daftar_menu.iter_mut().find(|m| m.id == pilihan) {
            Some(menu) => {
                let bayar = baca_angka(&format!("Total Rp{} - Masukkan uang bayar: Rp", menu.harga));

                match proses_beli(menu, bayar) {
                    StatusTransaksi::Berhasil { kembalian } => {
                        total_omzet += menu.harga;
                        println!("\n[SUKSES] {} terjual! Kembalian: Rp{}", menu.nama, kembalian);
                    }
                    StatusTransaksi::StokHabis => {
                        println!("\n[GAGAL] Stok {} sedang habis!", menu.nama);
                    }
                    StatusTransaksi::UangKurang { kurang } => {
                        println!("\n[GAGAL] Uang kurang Rp{}", kurang);
                    }
                }
            }
            None => println!("\n[ERROR] ID menu {} tidak ditemukan!", pilihan),
        }

        baca_teks("\nTekan ENTER untuk transaksi berikutnya...");
    }
}

fn proses_beli(menu: &mut Menu, bayar: u32) -> StatusTransaksi {
    if menu.stok == 0 {
        return StatusTransaksi::StokHabis;
    }
    if bayar < menu.harga {
        return StatusTransaksi::UangKurang {
            kurang: menu.harga - bayar,
        };
    }

    menu.stok -= 1;
    StatusTransaksi::Berhasil {
        kembalian: bayar - menu.harga,
    }
}

fn tampilkan_dashboard(daftar_menu: &Vec<Menu>, omzet: u32) {
    let mut table = Table::new();
    table
        .set_content_arrangement(ContentArrangement::Dynamic)
        .set_header(vec![
            Cell::new("ID").add_attribute(Attribute::Bold),
            Cell::new("Menu").add_attribute(Attribute::Bold),
            Cell::new("Harga").add_attribute(Attribute::Bold),
            Cell::new("Stok").add_attribute(Attribute::Bold),
            Cell::new("Status").add_attribute(Attribute::Bold),
        ]);

    for m in daftar_menu {
        let status_cell = if m.stok > 0 {
            Cell::new("Tersedia").fg(Color::Green)
        } else {
            Cell::new("Habis").fg(Color::Red)
        };

        table.add_row(vec![
            Cell::new(m.id),
            Cell::new(&m.nama),
            Cell::new(format!("Rp{}", m.harga)),
            Cell::new(m.stok),
            status_cell,
        ]);
    }

    println!("=== SISTEM KASIR MINI (RUST TUI) ===");
    println!("Total Omzet Sesi Ini: Rp{}\n", omzet);
    println!("{}", table);
}

fn baca_angka(prompt: &str) -> u32 {
    loop {
        let teks = baca_teks(prompt);
        match teks.trim().parse::<u32>() {
            Ok(angka) => return angka,
            Err(_) => println!("Input tidak valid, masukkan angka!"),
        }
    }
}

fn baca_teks(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input
}