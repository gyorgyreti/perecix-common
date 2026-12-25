//! Automatic update from the `latest.json` of the app's GitHub releases, with a signature check: the address and the public
//! key are in the app's `tauri.conf.json`. It looks after the start and every 6 hours; it installs only when the user asks
//! for it.
//!
//! The app adds `tauri_plugin_updater` and manages a `Pending`. The pages get the events `update` (`UpdateInfo` or null) and
//! `update-progress` (per cent, or null if the size is not known).

use std::fmt;
use std::time::Duration;

use parking_lot::Mutex;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

#[derive(Default)]
pub struct Pending(Mutex<Option<Update>>);

#[derive(Clone, Debug, Serialize)]
pub struct UpdateInfo {
    pub version: String,
}

#[derive(Debug)]
pub enum Error {
    /// It can't be told whether there is a new version.
    Check,
    /// There is nothing to install.
    Nothing,
    /// Downloading or installing it failed, for this reason.
    Install(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Check => f.write_str("can't check for updates"),
            Error::Nothing => f.write_str("there is no update"),
            Error::Install(e) => write!(f, "the update failed: {e}"),
        }
    }
}

impl std::error::Error for Error {}

fn info(u: &Update) -> UpdateInfo {
    UpdateInfo { version: u.version.clone() }
}

pub async fn check(app: &AppHandle) -> Result<Option<UpdateInfo>, Error> {
    let found = match app.updater().map_err(|_| Error::Check)?.check().await {
        // The Mac's files may join a release later than the others: until then there is nothing new for a Mac.
        Err(tauri_plugin_updater::Error::TargetsNotFound(_)) => None,
        r => r.map_err(|_| Error::Check)?,
    };
    let out = found.as_ref().map(info);
    *app.state::<Pending>().0.lock() = found;
    let _ = app.emit("update", out.clone());
    Ok(out)
}

pub fn pending(app: &AppHandle) -> Option<UpdateInfo> {
    app.state::<Pending>().0.lock().as_ref().map(info)
}

/// Installs it and starts the app again.
pub async fn install(app: AppHandle) -> Result<(), Error> {
    if pending(&app).is_none() {
        check(&app).await?;
    }
    let update = app.state::<Pending>().0.lock().clone().ok_or(Error::Nothing)?;
    let (a, mut got) = (app.clone(), 0u64);
    update
        .download_and_install(
            move |chunk, total| {
                got += chunk as u64;
                let _ = a.emit("update-progress", total.filter(|t| *t > 0).map(|t| got * 100 / t));
            },
            || {},
        )
        .await
        .map_err(|e| Error::Install(e.to_string()))?;
    app.restart();
}

pub fn spawn(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(20)).await;
        loop {
            let _ = check(&app).await;
            tokio::time::sleep(Duration::from_secs(6 * 3600)).await;
        }
    });
}
