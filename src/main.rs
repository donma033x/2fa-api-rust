use actix_files::NamedFile;
use actix_web::{get, post, web, App, HttpResponse, HttpServer, Result};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use hmac::{Hmac, Mac};
use sha1::Sha1;

type HmacSha1 = Hmac<Sha1>;

#[derive(Serialize)]
struct TOTPResponse {
    code: String,
    remaining_seconds: u64,
}

#[derive(Serialize)]
struct ErrorResponse {
    detail: String,
}

#[derive(Deserialize)]
struct TOTPRequest {
    secret: String,
}

fn base32_decode(input: &str) -> Option<Vec<u8>> {
    let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let mut result = Vec::new();
    let mut buffer: u64 = 0;
    let mut bits = 0;
    
    for c in input.bytes() {
        let val = alphabet.iter().position(|&x| x == c)? as u64;
        buffer = (buffer << 5) | val;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            result.push((buffer >> bits) as u8);
            buffer &= (1 << bits) - 1;
        }
    }
    Some(result)
}

fn generate_totp(secret: &str) -> std::result::Result<(String, u64), String> {
    let secret_clean = secret.to_uppercase().replace(" ", "");
    
    // Base32 解码
    let key = base32_decode(&secret_clean)
        .ok_or_else(|| "无效的 secret: base32 解码失败".to_string())?;
    
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    
    let counter = now / 30;
    let remaining = 30 - (now % 30);
    
    // HMAC-SHA1
    let counter_bytes = counter.to_be_bytes();
    let mut mac = HmacSha1::new_from_slice(&key)
        .map_err(|e| format!("无效的 secret: {}", e))?;
    mac.update(&counter_bytes);
    let hash = mac.finalize().into_bytes();
    
    // 动态截断
    let offset = (hash[19] & 0x0f) as usize;
    let code = u32::from_be_bytes([
        hash[offset] & 0x7f,
        hash[offset + 1],
        hash[offset + 2],
        hash[offset + 3],
    ]) % 1_000_000;
    
    Ok((format!("{:06}", code), remaining))
}

#[get("/totp/{secret}")]
async fn get_totp(path: web::Path<String>) -> HttpResponse {
    let secret = path.into_inner();
    
    match generate_totp(&secret) {
        Ok((code, remaining)) => HttpResponse::Ok().json(TOTPResponse {
            code,
            remaining_seconds: remaining,
        }),
        Err(e) => HttpResponse::BadRequest().json(ErrorResponse { detail: e }),
    }
}

#[post("/totp")]
async fn post_totp(req: web::Json<TOTPRequest>) -> HttpResponse {
    match generate_totp(&req.secret) {
        Ok((code, remaining)) => HttpResponse::Ok().json(TOTPResponse {
            code,
            remaining_seconds: remaining,
        }),
        Err(e) => HttpResponse::BadRequest().json(ErrorResponse { detail: e }),
    }
}

async fn index() -> Result<NamedFile> {
    Ok(NamedFile::open("static/index.html")?)
}

async fn index_api() -> Result<NamedFile> {
    Ok(NamedFile::open("static/index-api.html")?)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("2FA API (Rust) running on :8000");
    
    HttpServer::new(|| {
        App::new()
            .service(get_totp)
            .service(post_totp)
            .route("/", web::get().to(index))
            .route("/api", web::get().to(index_api))
    })
    .bind("0.0.0.0:8000")?
    .run()
    .await
}
