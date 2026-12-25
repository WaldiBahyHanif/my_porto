use gloo_net::http::Request;
use serde::{Deserialize, Serialize};

use crate::data::{Project, Skill};

pub fn supabase_url() -> Option<&'static str> {
    option_env!("SUPABASE_URL").filter(|v| !v.trim().is_empty())
}

pub fn supabase_anon_key() -> Option<&'static str> {
    option_env!("SUPABASE_ANON_KEY").filter(|v| !v.trim().is_empty())
}

pub fn has_supabase_config() -> bool {
    supabase_url().is_some() && supabase_anon_key().is_some()
}

pub fn public_asset_url(image_path: &str) -> Option<String> {
    let trimmed = image_path.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") || trimmed.starts_with('/') {
        return Some(trimmed.to_string());
    }
    let base = supabase_url()?.trim_end_matches('/');
    Some(format!(
        "{base}/storage/v1/object/public/portfolio-assets/{}",
        trimmed.trim_start_matches('/')
    ))
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChatTurn {
    pub role: String,
    pub content: String,
}

#[derive(Serialize)]
struct ChatRequest<'a> {
    message: &'a str,
    lang: &'a str,
    history: &'a [ChatTurn],
}

#[derive(Deserialize)]
pub struct ChatResponse {
    pub reply: String,
    #[allow(dead_code)]
    pub lang: String,
}

#[derive(Serialize)]
struct PantunRequest<'a> {
    topic: &'a str,
    lang: &'a str,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PantunResponse {
    pub pantun: Vec<String>,
    pub needs_review: bool,
}

#[derive(Deserialize)]
struct ApiErrorEnvelope {
    error: ApiErrorBody,
}

#[derive(Deserialize)]
struct ApiErrorBody {
    code: String,
    message: String,
}

#[derive(Clone, Debug)]
pub struct ApiError {
    pub status: u16,
    pub code: String,
    pub message: String,
}

async fn parse_error(resp: gloo_net::http::Response) -> ApiError {
    let status = resp.status();
    if let Ok(env) = resp.json::<ApiErrorEnvelope>().await {
        return ApiError {
            status,
            code: env.error.code,
            message: env.error.message,
        };
    }
    ApiError {
        status,
        code: if status == 429 {
            "RATE_LIMITED".to_string()
        } else {
            "INTERNAL_ERROR".to_string()
        },
        message: format!("HTTP {status}"),
    }
}

pub async fn post_chat(
    message: &str,
    lang: &str,
    history: &[ChatTurn],
) -> Result<ChatResponse, ApiError> {
    let trimmed_history: Vec<ChatTurn> = history
        .iter()
        .rev()
        .take(10)
        .cloned()
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();

    let payload = ChatRequest {
        message,
        lang,
        history: &trimmed_history,
    };

    let resp = Request::post("/api/chat")
        .header("Content-Type", "application/json")
        .json(&payload)
        .map_err(|e| ApiError {
            status: 0,
            code: "BAD_REQUEST".into(),
            message: e.to_string(),
        })?
        .send()
        .await
        .map_err(|e| ApiError {
            status: 0,
            code: "NETWORK_ERROR".into(),
            message: e.to_string(),
        })?;

    if resp.ok() {
        resp.json::<ChatResponse>().await.map_err(|e| ApiError {
            status: 500,
            code: "PARSE_ERROR".into(),
            message: e.to_string(),
        })
    } else {
        Err(parse_error(resp).await)
    }
}

pub async fn post_pantun(topic: &str, lang: &str) -> Result<PantunResponse, ApiError> {
    let payload = PantunRequest { topic, lang };

    let resp = Request::post("/api/pantun")
        .header("Content-Type", "application/json")
        .json(&payload)
        .map_err(|e| ApiError {
            status: 0,
            code: "BAD_REQUEST".into(),
            message: e.to_string(),
        })?
        .send()
        .await
        .map_err(|e| ApiError {
            status: 0,
            code: "NETWORK_ERROR".into(),
            message: e.to_string(),
        })?;

    if resp.ok() {
        resp.json::<PantunResponse>().await.map_err(|e| ApiError {
            status: 500,
            code: "PARSE_ERROR".into(),
            message: e.to_string(),
        })
    } else {
        Err(parse_error(resp).await)
    }
}

pub async fn fetch_supabase_projects() -> Option<Vec<Project>> {
    let base = supabase_url()?.trim_end_matches('/');
    let key = supabase_anon_key()?;
    let url = format!("{base}/rest/v1/projects?select=id,title,summary,tags,year,image_path,needs_review&order=year.desc.nullslast");
    let resp = Request::get(&url)
        .header("apikey", key)
        .header("Authorization", &format!("Bearer {key}"))
        .send()
        .await
        .ok()?;
    if !resp.ok() {
        return None;
    }
    let rows = resp.json::<Vec<Project>>().await.ok()?;
    if rows.is_empty() {
        None
    } else {
        Some(rows)
    }
}

pub async fn fetch_supabase_skills() -> Option<Vec<Skill>> {
    let base = supabase_url()?.trim_end_matches('/');
    let key = supabase_anon_key()?;
    let url = format!("{base}/rest/v1/skills?select=name,level,category&order=name.asc");
    let resp = Request::get(&url)
        .header("apikey", key)
        .header("Authorization", &format!("Bearer {key}"))
        .send()
        .await
        .ok()?;
    if !resp.ok() {
        return None;
    }
    let rows = resp.json::<Vec<Skill>>().await.ok()?;
    if rows.is_empty() {
        None
    } else {
        Some(rows)
    }
}

pub async fn fetch_local_projects() -> Option<Vec<Project>> {
    let resp = Request::get("/data/projects.json").send().await.ok()?;
    if !resp.ok() {
        return None;
    }
    resp.json::<Vec<Project>>().await.ok()
}

#[derive(Serialize)]
struct GuestbookPayload<'a> {
    name: &'a str,
    message: &'a str,
}

pub async fn submit_guestbook(name: &str, message: &str) -> Result<(), String> {
    let base = supabase_url()
        .ok_or_else(|| "Supabase belum dikonfigurasi".to_string())?
        .trim_end_matches('/');
    let key = supabase_anon_key().ok_or_else(|| "Supabase key kosong".to_string())?;
    let url = format!("{base}/rest/v1/guestbook");
    let resp = Request::post(&url)
        .header("apikey", key)
        .header("Authorization", &format!("Bearer {key}"))
        .header("Content-Type", "application/json")
        .header("Prefer", "return=minimal")
        .json(&GuestbookPayload { name, message })
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if resp.ok() {
        Ok(())
    } else {
        Err(format!("HTTP {}", resp.status()))
    }
}

#[derive(Serialize)]
struct ContactPayload<'a> {
    name: &'a str,
    email: &'a str,
    message: &'a str,
}

pub async fn submit_contact(name: &str, email: &str, message: &str) -> Result<(), String> {
    let base = supabase_url()
        .ok_or_else(|| "Supabase belum dikonfigurasi".to_string())?
        .trim_end_matches('/');
    let key = supabase_anon_key().ok_or_else(|| "Supabase key kosong".to_string())?;
    let url = format!("{base}/rest/v1/contact_messages");
    let resp = Request::post(&url)
        .header("apikey", key)
        .header("Authorization", &format!("Bearer {key}"))
        .header("Content-Type", "application/json")
        .header("Prefer", "return=minimal")
        .json(&ContactPayload {
            name,
            email,
            message,
        })
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if resp.ok() {
        Ok(())
    } else {
        Err(format!("HTTP {}", resp.status()))
    }
}
