//! Nyu's painted poses: `/nyu/…` for the admin app (`loadNyuPoses("/nyu/")`) and
//! `/_status/nyu/…` for the status pages.
//!
//! The pictures (MinifyX/Nyu, all rights reserved) are never part of this source: only the official image copies the Nyu
//! repo's `assets/` (with `uwu.json`) into the folder. Without it every request is a 404, the admin
//! app shows no Nyu and the status pages show the coloured dot instead.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use axum::extract::Path as UrlPath;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};

/// Where the image puts the poses; `UWUSTATUS_NYU_DIR` overrides it.
const DEFAULT_DIR: &str = "/usr/share/uwustatus/nyu";

fn dir() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| std::env::var_os("UWUSTATUS_NYU_DIR").map_or_else(|| DEFAULT_DIR.into(), PathBuf::from))
}

/// Width and height of a pose at 1x, from `uwu.json`; `None` when the folder lacks it.
pub fn size(pose: &str) -> Option<(u32, u32)> {
    static SIZES: OnceLock<HashMap<String, (u32, u32)>> = OnceLock::new();
    SIZES.get_or_init(|| sizes(dir())).get(pose).copied()
}

fn sizes(dir: &Path) -> HashMap<String, (u32, u32)> {
    #[derive(serde::Deserialize)]
    struct Size {
        width: u32,
        height: u32,
    }
    let Ok(text) = std::fs::read_to_string(dir.join("uwu.json")) else { return HashMap::new() };
    let all: HashMap<String, Size> = serde_json::from_str(&text).unwrap_or_default();
    // Only poses whose picture is really there, so a page never shows a broken image.
    all.into_iter()
        .filter(|(pose, _)| {
            content_type(&format!("{pose}.webp")).is_some() && dir.join(format!("{pose}.webp")).is_file()
        })
        .map(|(pose, s)| (pose, (s.width, s.height)))
        .collect()
}

/// The type of a file the folder may hold, by its name; anything else is not served. One plain
/// name, no folders, so nothing outside the folder can be reached.
fn content_type(name: &str) -> Option<&'static str> {
    let plain = !name.is_empty()
        && !name.starts_with('.')
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'@' | b'.' | b'_' | b'-'));
    if !plain {
        return None;
    }
    match name.rsplit_once('.')?.1 {
        "webp" => Some("image/webp"),
        "json" => Some("application/json"),
        _ => None,
    }
}

pub async fn file(UrlPath(name): UrlPath<String>) -> Response {
    serve(dir(), &name)
}

/// For the status pages, whose handler is synchronous. The files are a few kB.
pub fn status_file(name: &str) -> Response {
    serve(dir(), name)
}

fn serve(dir: &Path, name: &str) -> Response {
    let Some(content_type) = content_type(name) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Ok(bytes) = std::fs::read(dir.join(name)) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    // The list may change with an update; the pictures keep their names, so a day is fine.
    let cache = if content_type == "application/json" { "no-cache" } else { "public, max-age=86400" };
    (
        [
            (header::CONTENT_TYPE, HeaderValue::from_static(content_type)),
            (header::CACHE_CONTROL, HeaderValue::from_static(cache)),
        ],
        bytes,
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_plain_names_of_known_types() {
        assert_eq!(content_type("froh.webp"), Some("image/webp"));
        assert_eq!(content_type("froh@2x.webp"), Some("image/webp"));
        assert_eq!(content_type("uwu.json"), Some("application/json"));
        for bad in ["", ".hidden.json", "../secret.json", "a/b.webp", "a\\b.webp", "x.svg", "x.html", "noext"] {
            assert_eq!(content_type(bad), None, "{bad}");
        }
    }

    #[test]
    fn serves_what_the_folder_holds_and_nothing_else() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("uwu.json"),
            r#"{"froh":{"width":256,"height":214},"lampe":{"width":1,"height":2}}"#,
        )
        .unwrap();
        std::fs::write(dir.path().join("froh.webp"), "x").unwrap();
        let found = serve(dir.path(), "uwu.json");
        assert_eq!(found.status(), StatusCode::OK);
        assert_eq!(found.headers()[header::CONTENT_TYPE], "application/json");
        assert_eq!(serve(dir.path(), "lampe.webp").status(), StatusCode::NOT_FOUND);
        assert_eq!(serve(&dir.path().join("missing"), "uwu.json").status(), StatusCode::NOT_FOUND);
        // lampe is listed but has no picture.
        assert_eq!(sizes(dir.path()), HashMap::from([("froh".to_owned(), (256, 214))]));
        assert!(sizes(&dir.path().join("missing")).is_empty());
    }
}
