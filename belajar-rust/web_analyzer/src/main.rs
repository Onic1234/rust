use comfy_table::{Attribute, Cell, Color, ContentArrangement, Table};
use reqwest::header::USER_AGENT;
use scraper::{Html, Selector};
use std::io::{self, Write};
use std::time::Instant;

struct HasilAudit {
    kategori: &'static str,
    parameter: String,
    nilai: String,
    status: StatusAudit,
}

enum StatusAudit {
    Baik,
    Peringatan,
    Kurang,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    print!("Masukkan URL website (contoh: https://onicgustino.my.id): ");
    io::stdout().flush()?;

    let mut input_url = String::new();
    io::stdin().read_line(&mut input_url)?;
    let mut url = input_url.trim().to_string();

    if !url.starts_with("http://") && !url.starts_with("https://") {
        url = format!("https://{}", url);
    }

    println!("\nMengaudit {} ...\n", url);

    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::limited(5))
        .build()?;

    // Ukur waktu respons jaringan
    let mulai = Instant::now();
    let response = client
        .get(&url)
        .header(USER_AGENT, "RustWebAnalyzer/1.0")
        .send()
        .await?;
    let durasi_ms = mulai.elapsed().as_millis();

    let status_http = response.status();
    let headers = response.headers().clone();
    let final_url = response.url().to_string();
    let is_https = final_url.starts_with("https://");

    let html_bytes = response.bytes().await?;
    let ukuran_kb = html_bytes.len() as f64 / 1024.0;
    let body_html = String::from_utf8_lossy(&html_bytes).to_string();

    let mut laporan: Vec<HasilAudit> = Vec::new();
    let mut skor: i32 = 100;

    // ==========================================
    // 1. KATEGORI PERFORMA & JARINGAN
    // ==========================================
    laporan.push(HasilAudit {
        kategori: "Performa",
        parameter: "Status HTTP".into(),
        nilai: status_http.to_string(),
        status: if status_http.is_success() {
            StatusAudit::Baik
        } else {
            skor -= 20;
            StatusAudit::Kurang
        },
    });

    let status_latensi = if durasi_ms < 500 {
        StatusAudit::Baik
    } else if durasi_ms < 1200 {
        skor -= 5;
        StatusAudit::Peringatan
    } else {
        skor -= 15;
        StatusAudit::Kurang
    };

    laporan.push(HasilAudit {
        kategori: "Performa",
        parameter: "Waktu Respons (TTFB)".into(),
        nilai: format!("{} ms", durasi_ms),
        status: status_latensi,
    });

    let status_ukuran = if ukuran_kb < 150.0 {
        StatusAudit::Baik
    } else if ukuran_kb < 500.0 {
        skor -= 5;
        StatusAudit::Peringatan
    } else {
        skor -= 10;
        StatusAudit::Kurang
    };

    laporan.push(HasilAudit {
        kategori: "Performa",
        parameter: "Ukuran Dokumen HTML".into(),
        nilai: format!("{:.2} KB", ukuran_kb),
        status: status_ukuran,
    });

    // ==========================================
    // 2. KATEGORI KEAMANAN (SECURITY HEADERS)
    // ==========================================
    laporan.push(HasilAudit {
        kategori: "Keamanan",
        parameter: "Protokol HTTPS".into(),
        nilai: if is_https { "Aktif".into() } else { "Tidak Aktif".into() },
        status: if is_https {
            StatusAudit::Baik
        } else {
            skor -= 15;
            StatusAudit::Kurang
        },
    });

    let cek_headers = [
        ("strict-transport-security", "HSTS Header", 5),
        ("content-security-policy", "Content-Security-Policy (CSP)", 5),
        ("x-frame-options", "X-Frame-Options (Anti-Clickjacking)", 5),
        ("x-content-type-options", "X-Content-Type-Options", 5),
    ];

    for (header_key, label, penalti) in cek_headers {
        let ada = headers.contains_key(header_key);
        if !ada {
            skor -= penalti;
        }
        laporan.push(HasilAudit {
            kategori: "Keamanan",
            parameter: label.into(),
            nilai: if ada { "Terpasang".into() } else { "Tidak Ada".into() },
            status: if ada { StatusAudit::Baik } else { StatusAudit::Peringatan },
        });
    }

    // ==========================================
    // 3. KATEGORI SEO & METADATA
    // ==========================================
    let document = Html::parse_document(&body_html);

    let title_text = ambil_teks_selector(&document, "title");
    let ada_title = !title_text.is_empty();
    if !ada_title {
        skor -= 10;
    }
    laporan.push(HasilAudit {
        kategori: "SEO",
        parameter: "Tag <title>".into(),
        nilai: if ada_title {
            potong_teks(&title_text, 35)
        } else {
            "Kosong / Tidak Ada".into()
        },
        status: if ada_title { StatusAudit::Baik } else { StatusAudit::Kurang },
    });

    let meta_desc = ambil_atribut_selector(&document, "meta[name='description']", "content");
    let ada_desc = !meta_desc.is_empty();
    if !ada_desc {
        skor -= 10;
    }
    laporan.push(HasilAudit {
        kategori: "SEO",
        parameter: "Meta Description".into(),
        nilai: if ada_desc {
            format!("Ada ({} karakter)", meta_desc.len())
        } else {
            "Tidak Ada".into()
        },
        status: if ada_desc { StatusAudit::Baik } else { StatusAudit::Peringatan },
    });

    let jumlah_h1 = hitung_elemen(&document, "h1");
    laporan.push(HasilAudit {
        kategori: "SEO",
        parameter: "Heading Utama (<h1>)".into(),
        nilai: format!("{} tag ditemukan", jumlah_h1),
        status: if jumlah_h1 == 1 {
            StatusAudit::Baik
        } else {
            skor -= 5;
            StatusAudit::Peringatan
        },
    });

    // ==========================================
    // 4. KATEGORI ASET & AKSESIBILITAS
    // ==========================================
    let jumlah_script = hitung_elemen(&document, "script");
    let jumlah_css = hitung_elemen(&document, "link[rel='stylesheet']");
    let (total_img, img_tanpa_alt) = audit_gambar(&document);

    if img_tanpa_alt > 0 {
        skor -= 5;
    }

    laporan.push(HasilAudit {
        kategori: "Aset & UI",
        parameter: "Script JS & Stylesheet CSS".into(),
        nilai: format!("{} JS | {} CSS", jumlah_script, jumlah_css),
        status: if jumlah_script <= 15 {
            StatusAudit::Baik
        } else {
            StatusAudit::Peringatan
        },
    });

    laporan.push(HasilAudit {
        kategori: "Aset & UI",
        parameter: "Gambar & Atribut Alt".into(),
        nilai: format!("{} total ({} tanpa alt)", total_img, img_tanpa_alt),
        status: if img_tanpa_alt == 0 {
            StatusAudit::Baik
        } else {
            StatusAudit::Peringatan
        },
    });

    // ==========================================
    // RENDER TABEL LAPORAN
    // ==========================================
    let skor_akhir = skor.max(0);
    tampilkan_tabel(&final_url, skor_akhir, &laporan);

    Ok(())
}

fn ambil_teks_selector(doc: &Html, query: &str) -> String {
    let selector = Selector::parse(query).unwrap();
    doc.select(&selector)
        .next()
        .map(|el| el.text().collect::<String>().trim().to_string())
        .unwrap_or_default()
}

fn ambil_atribut_selector(doc: &Html, query: &str, attr: &str) -> String {
    let selector = Selector::parse(query).unwrap();
    doc.select(&selector)
        .next()
        .and_then(|el| el.value().attr(attr))
        .map(|v| v.trim().to_string())
        .unwrap_or_default()
}

fn hitung_elemen(doc: &Html, query: &str) -> usize {
    let selector = Selector::parse(query).unwrap();
    doc.select(&selector).count()
}

fn audit_gambar(doc: &Html) -> (usize, usize) {
    let selector = Selector::parse("img").unwrap();
    let mut total = 0;
    let mut tanpa_alt = 0;
    for img in doc.select(&selector) {
        total += 1;
        match img.value().attr("alt") {
            Some(alt) if !alt.trim().is_empty() => {}
            _ => tanpa_alt += 1,
        }
    }
    (total, tanpa_alt)
}

fn potong_teks(teks: &str, maks: usize) -> String {
    if teks.chars().count() > maks {
        let singkat: String = teks.chars().take(maks).collect();
        format!("{}...", singkat)
    } else {
        teks.to_string()
    }
}

fn tampilkan_tabel(url: &str, skor: i32, laporan: &Vec<HasilAudit>) {
    let mut table = Table::new();
    table
        .set_content_arrangement(ContentArrangement::Dynamic)
        .set_header(vec![
            Cell::new("Kategori").add_attribute(Attribute::Bold),
            Cell::new("Parameter Audit").add_attribute(Attribute::Bold),
            Cell::new("Hasil Terdeteksi").add_attribute(Attribute::Bold),
            Cell::new("Status").add_attribute(Attribute::Bold),
        ]);

    for item in laporan {
        let status_cell = match item.status {
            StatusAudit::Baik => Cell::new("BAIK").fg(Color::Green),
            StatusAudit::Peringatan => Cell::new("PERINGATAN").fg(Color::Yellow),
            StatusAudit::Kurang => Cell::new("KURANG").fg(Color::Red),
        };

        table.add_row(vec![
            Cell::new(item.kategori).add_attribute(Attribute::Bold),
            Cell::new(&item.parameter),
            Cell::new(&item.nilai),
            status_cell,
        ]);
    }

    println!("============================================================");
    println!("HASIL AUDIT WEBSITE: {}", url);
    println!("SKOR KESELURUHAN   : {}/100", skor);
    println!("============================================================");
    println!("{}", table);
}