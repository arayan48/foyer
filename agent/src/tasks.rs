//! Tâches planifiées par serveur (Minecraft) : `tasks/<serveur>.json`. Heure locale de la machine.
use crate::{backups, games, journal, App, Err, Status, S};
use axum::extract::{Path as UrlPath, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{Datelike, Local, Timelike};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Backup,
    Restart,
    Command,
    Message,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Task {
    #[serde(default)]
    id: u64,
    kind: Kind,
    /// minute du jour (0 à 1439) : heure de la tâche, ou début de la répétition
    at: u16,
    /// répète toutes les `every` minutes à partir de `at`, 0 = une fois par jour
    #[serde(default)]
    every: u16,
    /// jours actifs, bit 0 = lundi ; 0 = tous les jours
    #[serde(default)]
    days: u8,
    /// commande ou message
    #[serde(default)]
    text: String,
    /// sauvegardes planifiées gardées
    #[serde(default = "seven")]
    keep: u8,
    #[serde(default = "games::yes")]
    on: bool,
}

fn seven() -> u8 {
    7
}

/// `weekday` : 0 = lundi.
fn due(t: &Task, weekday: u32, minute: u16) -> bool {
    let day = t.days == 0 || t.days & (1 << weekday) != 0;
    let time = if t.every == 0 { minute == t.at } else { minute >= t.at && (minute - t.at) % t.every == 0 };
    t.on && day && time
}

fn file(data: &Path, id: &str) -> PathBuf {
    data.join("tasks").join(format!("{id}.json"))
}

async fn load(data: &Path, id: &str) -> Vec<Task> {
    tokio::fs::read(file(data, id)).await.ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

async fn store(data: &Path, id: &str, tasks: &[Task]) -> Result<(), Err> {
    let fail = |e: std::io::Error| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string());
    tokio::fs::create_dir_all(data.join("tasks")).await.map_err(fail)?;
    tokio::fs::write(file(data, id), serde_json::to_vec_pretty(tasks).unwrap()).await.map_err(fail)
}

/// Serveur effacé définitivement.
pub async fn forget(data: &Path, id: &str) {
    tokio::fs::remove_file(file(data, id)).await.ok();
}

/// Une écriture à la fois : deux ajouts simultanés ne s'écrasent pas.
static WRITE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Serveur Minecraft connu.
async fn check(app: &App, id: &str) -> Result<(), Err> {
    match app.servers.lock().await.iter().find(|s| s.id == id) {
        Some(s) if s.game == games::Game::Minecraft => Ok(()),
        Some(_) => Err((StatusCode::BAD_REQUEST, "Réservé à Minecraft".into())),
        None => Err((StatusCode::NOT_FOUND, "serveur inconnu".into())),
    }
}

fn valid(t: &Task) -> Result<(), Err> {
    let bad = |m: &str| Err((StatusCode::BAD_REQUEST, m.to_string()));
    let text = matches!(t.kind, Kind::Command | Kind::Message);
    if t.at >= 1440 || t.every >= 1440 || t.days >= 128 {
        return bad("Heure invalide");
    }
    if text && (t.text.trim().is_empty() || t.text.len() > 500 || t.text.contains(['\n', '\r'])) {
        return bad("Texte vide, trop long ou sur plusieurs lignes");
    }
    if t.kind == Kind::Backup && !(1..=100).contains(&t.keep) {
        return bad("Garder entre 1 et 100 sauvegardes");
    }
    Ok(())
}

pub async fn list(State(app): S, UrlPath(id): UrlPath<String>) -> Result<Json<Vec<Task>>, Err> {
    check(&app, &id).await?;
    Ok(Json(load(&app.data, &id).await))
}

pub async fn add(State(app): S, UrlPath(id): UrlPath<String>, Json(mut t): Json<Task>) -> Result<Json<Task>, Err> {
    valid(&t)?;
    check(&app, &id).await?;
    let _w = WRITE.lock().await;
    let mut tasks = load(&app.data, &id).await;
    if tasks.len() >= 50 {
        return Err((StatusCode::BAD_REQUEST, "Trop de tâches".into()));
    }
    t.id = rand::random::<u32>().into();
    tasks.push(t.clone());
    store(&app.data, &id, &tasks).await?;
    Ok(Json(t))
}

pub async fn update(State(app): S, UrlPath((id, n)): UrlPath<(String, u64)>, Json(mut t): Json<Task>) -> Result<Json<Task>, Err> {
    valid(&t)?;
    check(&app, &id).await?;
    let _w = WRITE.lock().await;
    let mut tasks = load(&app.data, &id).await;
    let old = tasks.iter_mut().find(|x| x.id == n).ok_or((StatusCode::NOT_FOUND, "tâche introuvable".into()))?;
    t.id = n;
    *old = t.clone();
    store(&app.data, &id, &tasks).await?;
    Ok(Json(t))
}

pub async fn delete(State(app): S, UrlPath((id, n)): UrlPath<(String, u64)>) -> Result<StatusCode, Err> {
    check(&app, &id).await?;
    let _w = WRITE.lock().await;
    let mut tasks = load(&app.data, &id).await;
    let len = tasks.len();
    tasks.retain(|x| x.id != n);
    if tasks.len() == len {
        return Err((StatusCode::NOT_FOUND, "tâche introuvable".into()));
    }
    store(&app.data, &id, &tasks).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn note(app: &App, id: &str, m: String) {
    if let Some(l) = app.live.lock().await.get_mut(id) {
        l.push(format!("[foyer] {m}"));
    }
}

async fn run(app: &Arc<App>, id: &str, t: &Task) {
    let running = app.live.lock().await.get(id).is_some_and(|l| l.status == Status::Running);
    let r = match t.kind {
        Kind::Backup => backups::start(app, id, backups::PLANNED, t.keep.into()).await.map_err(|(_, e)| anyhow::anyhow!(e)),
        // serveur arrêté : rien à redémarrer, ni personne à qui parler
        _ if !running => return,
        Kind::Restart => {
            note(app, id, "Redémarrage planifié.".into()).await;
            crate::stop(app, id).await;
            crate::start(app, id).await
        }
        Kind::Command => backups::command(app, id, t.text.trim()).await,
        Kind::Message => backups::command(app, id, &format!("say {}", t.text.trim())).await,
    };
    if let Err(e) = r {
        note(app, id, format!("Tâche planifiée : {e:#}")).await;
        journal::agent(&format!("tâche planifiée de {id} : {e:#}"));
    }
}

pub async fn run_loop(app: Arc<App>) {
    let mut last = None;
    loop {
        let now = Local::now();
        let minute = (now.hour() * 60 + now.minute()) as u16;
        // une seule fois par minute, même si l'horloge recule d'une heure
        if last != Some((now.date_naive(), minute)) {
            last = Some((now.date_naive(), minute));
            let ids: Vec<String> = app.servers.lock().await.iter().filter(|s| s.game == games::Game::Minecraft).map(|s| s.id.clone()).collect();
            for id in ids {
                for t in load(&app.data, &id).await.into_iter().filter(|t| due(t, now.weekday().num_days_from_monday(), minute)) {
                    let (app, id) = (app.clone(), id.clone());
                    tokio::spawn(async move { run(&app, &id, &t).await });
                }
            }
        }
        tokio::time::sleep(Duration::from_secs(60 - u64::from(now.second().min(59)))).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(at: u16, every: u16, days: u8) -> Task {
        Task { id: 1, kind: Kind::Backup, at, every, days, text: String::new(), keep: 7, on: true }
    }

    #[test]
    fn est_ce_l_heure() {
        // tous les jours à 4 h
        assert!(due(&t(240, 0, 0), 0, 240) && due(&t(240, 0, 0), 6, 240));
        assert!(!due(&t(240, 0, 0), 0, 241) && !due(&t(240, 0, 0), 0, 239));
        // lundi et dimanche seulement
        let d = t(240, 0, 1 | 1 << 6);
        assert!(due(&d, 0, 240) && due(&d, 6, 240) && !due(&d, 2, 240));
        // toutes les 6 h à partir de 1 h
        let r = t(60, 360, 0);
        assert!(due(&r, 3, 60) && due(&r, 3, 420) && due(&r, 3, 1140) && !due(&r, 3, 0) && !due(&r, 3, 61));
        // éteinte
        let mut off = t(240, 0, 0);
        off.on = false;
        assert!(!due(&off, 0, 240));
    }

    #[test]
    fn validation() {
        assert!(valid(&t(1440, 0, 0)).is_err() && valid(&t(0, 0, 128)).is_err());
        let mut b = t(0, 0, 0);
        b.keep = 0;
        assert!(valid(&b).is_err());
        let mut c = t(0, 0, 0);
        c.kind = Kind::Command;
        assert!(valid(&c).is_err());
        c.text = "op Bob\nstop".into();
        assert!(valid(&c).is_err());
        c.text = "time set day".into();
        assert!(valid(&c).is_ok());
        // champs absents : valeurs par défaut
        let j: Task = serde_json::from_str(r#"{"kind":"backup","at":240}"#).unwrap();
        assert!(j.on && j.keep == 7 && j.days == 0 && j.every == 0);
    }
}
