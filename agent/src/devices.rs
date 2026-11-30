//! Appareils : un jeton par appareil (ami, autre PC), révocable un par un. Seule l'empreinte SHA-256
//! du jeton est gardée dans `devices.json` ; le jeton n'est montré qu'une fois, à la création.
//! Le jeton principal (`token`) reste valable et seul lui gère la liste.
use crate::{eq_ct, App, Err, S};
use axum::extract::{Path as UrlPath, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Serialize, Deserialize)]
pub struct Device {
    pub id: String,
    pub name: String,
    /// SHA-256 du jeton, en hexadécimal
    #[serde(skip_serializing_if = "String::is_empty", default)]
    hash: String,
    /// secondes Unix
    pub created: u64,
    pub last_used: Option<u64>,
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn hash(token: &str) -> String {
    ring::digest::digest(&ring::digest::SHA256, token.as_bytes()).as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

fn hex(n: usize) -> String {
    (0..n).map(|_| format!("{:x}", rand::random::<u8>() % 16)).collect()
}

pub fn load(data: &std::path::Path) -> Vec<Device> {
    std::fs::read(data.join("devices.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

async fn store(app: &App, list: &[Device]) -> Result<(), Err> {
    let json = serde_json::to_vec_pretty(list).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    tokio::fs::write(app.data.join("devices.json"), json).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Appareils : {e}")))
}

/// Jeton d'un appareil connu ? Note alors son dernier usage (écrit au plus une fois par heure).
pub async fn check(app: &App, given: &str) -> bool {
    if given.is_empty() {
        return false;
    }
    let h = hash(given);
    let mut list = app.devices.lock().await;
    let Some(d) = list.iter_mut().find(|d| eq_ct(d.hash.as_bytes(), h.as_bytes())) else { return false };
    let t = now();
    if d.last_used.is_none_or(|u| t.saturating_sub(u) >= 3600) {
        d.last_used = Some(t);
        let _ = store(app, &list).await;
    }
    true
}

fn owner(app: &App, h: &HeaderMap) -> Result<(), Err> {
    let given = h.get("authorization").and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer ")).unwrap_or_default();
    if eq_ct(given.as_bytes(), app.token.as_bytes()) {
        Ok(())
    } else {
        Err((StatusCode::FORBIDDEN, "Seul le jeton principal gère les appareils".into()))
    }
}

/// GET /api/devices
pub async fn list(State(app): S, h: HeaderMap) -> Result<Json<Vec<Device>>, Err> {
    owner(&app, &h)?;
    // l'empreinte reste dans le fichier
    Ok(Json(app.devices.lock().await.iter().map(|d| Device { hash: String::new(), ..d.clone() }).collect()))
}

#[derive(Deserialize)]
pub struct New {
    name: String,
}

/// POST /api/devices : renvoie le jeton, une seule fois.
pub async fn add(State(app): S, h: HeaderMap, Json(n): Json<New>) -> Result<Json<serde_json::Value>, Err> {
    owner(&app, &h)?;
    let name = n.name.trim().chars().take(60).collect::<String>();
    if name.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Nom de l'appareil vide".into()));
    }
    let token = hex(32);
    let d = Device { id: hex(12), name, hash: hash(&token), created: now(), last_used: None };
    let mut list = app.devices.lock().await;
    list.push(d.clone());
    store(&app, &list).await?;
    crate::journal::agent(&format!("Appareil ajouté : {}", d.name));
    Ok(Json(serde_json::json!({ "id": d.id, "name": d.name, "token": token })))
}

/// DELETE /api/devices/{id}
pub async fn revoke(State(app): S, h: HeaderMap, UrlPath(id): UrlPath<String>) -> Result<StatusCode, Err> {
    owner(&app, &h)?;
    let mut list = app.devices.lock().await;
    let Some(i) = list.iter().position(|d| d.id == id) else { return Err((StatusCode::NOT_FOUND, "Appareil inconnu".into())) };
    let d = list.remove(i);
    store(&app, &list).await?;
    crate::journal::agent(&format!("Appareil révoqué : {}", d.name));
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn app() -> Arc<App> {
        let data = std::env::temp_dir().join(format!("foyer-dev-{:x}", rand::random::<u64>()));
        std::fs::create_dir_all(&data).unwrap();
        Arc::new(App { data, token: "principal".into(), devices: Default::default(), servers: Default::default(), live: Default::default(), failures: Default::default(), host: Default::default() })
    }

    fn headers(t: &str) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert("authorization", format!("Bearer {t}").parse().unwrap());
        h
    }

    #[tokio::test]
    async fn jeton_revoque_refuse() {
        let app = app();
        let Json(v) = add(State(app.clone()), headers("principal"), Json(New { name: "Ami".into() })).await.unwrap();
        let token = v["token"].as_str().unwrap().to_string();
        assert!(check(&app, &token).await);
        assert!(!check(&app, "faux").await && !check(&app, "").await);
        // le jeton n'est pas écrit en clair, et survit au redémarrage
        let saved = std::fs::read_to_string(app.data.join("devices.json")).unwrap();
        assert!(!saved.contains(&token));
        assert_eq!(load(&app.data).len(), 1);
        // un appareil ne gère pas la liste
        assert!(list(State(app.clone()), headers(&token)).await.is_err());
        revoke(State(app.clone()), headers("principal"), UrlPath(v["id"].as_str().unwrap().into())).await.unwrap();
        assert!(!check(&app, &token).await);
        assert!(load(&app.data).is_empty());
        std::fs::remove_dir_all(&app.data).unwrap();
    }
}
