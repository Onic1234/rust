use reqwest::header::USER_AGENT;
use serde::Deserialize;
use std::io::{self, Write};

// Struct hanya perlu mendefinisikan field JSON yang ingin diambil saja
#[derive(Deserialize, Debug)]
struct GithubUser {
    login: String,
    name: Option<String>, // Pakai Option karena di GitHub nama bisa kosong (null)
    bio: Option<String>,
    public_repos: u32,
    followers: u32,
}

#[derive(Deserialize, Debug)]
struct GithubRepo {
    name: String,
    language: Option<String>,
    stargazers_count: u32,
}

// Macro #[tokio::main] mengubah fungsi main() menjadi asynchronous
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    print!("Masukkan username GitHub: ");
    io::stdout().flush()?;

    let mut username = String::new();
    io::stdin().read_line(&mut username)?;
    let username = username.trim();

    println!("\nMengambil data '{}' dari GitHub API...", username);

    // Inisialisasi HTTP Client (GitHub API mewajibkan header User-Agent)
    let client = reqwest::Client::new();

    // 1. Fetch Profil User (menggunakan .await seperti di JS/Python)
    let url_user = format!("https://api.github.com/users/{}", username);
    let res_user = client
        .get(&url_user)
        .header(USER_AGENT, "rust-cli-learner")
        .send()
        .await?;

    if !res_user.status().is_success() {
        println!("[GAGAL] User '{}' tidak ditemukan (Status: {})", username, res_user.status());
        return Ok(());
    }

    // Parse JSON response langsung menjadi struct GithubUser
    let user: GithubUser = res_user.json().await?;

    println!("\n=== PROFIL GITHUB ===");
    println!("Username  : @{}", user.login);
    println!("Nama      : {}", user.name.unwrap_or_else(|| String::from("-")));
    println!("Bio       : {}", user.bio.unwrap_or_else(|| String::from("-")));
    println!("Repo      : {} publik | Followers: {}", user.public_repos, user.followers);

    // 2. Fetch 5 Repo Terbaru
    let url_repos = format!("https://api.github.com/users/{}/repos?sort=updated&per_page=5", username);
    let repos: Vec<GithubRepo> = client
        .get(&url_repos)
        .header(USER_AGENT, "rust-cli-learner")
        .send()
        .await?
        .json()
        .await?;

    println!("\n=== 5 REPO TERBARU ===");
    for r in repos {
        let bahasa = r.language.unwrap_or_else(|| String::from("Lainnya"));
        println!("- {} [{}] (Stars: {})", r.name, bahasa, r.stargazers_count);
    }

    Ok(())
}