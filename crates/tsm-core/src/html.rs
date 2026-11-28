//! Finding the pages of a plain HTML website.

use std::path::Path;

/// Folders a ready-to-serve page is usually in.
const ROOTS: [&str; 5] = ["", "public", "dist", "build", "www"];

pub fn is_page(path: &Path) -> bool {
    path.extension().map(|e| e.eq_ignore_ascii_case("html") || e.eq_ignore_ascii_case("htm")).unwrap_or(false)
}

/// A bare file name that is safe to write into a Caddyfile.
pub fn safe_name(name: &str) -> bool {
    !name.is_empty() && !name.chars().any(|c| c.is_control() || matches!(c, '/' | '\\' | '"' | '{' | '}' | '*' | '?'))
}

/// `(web root, start page)` of an index page. The start page is empty for
/// `index.html`, which the web server finds by itself.
pub fn index_page(folder: &Path) -> Option<(String, String)> {
    ROOTS.iter().find_map(|root| {
        let dir = folder.join(root);
        if dir.join("index.html").is_file() {
            Some((root.to_string(), String::new()))
        } else if dir.join("index.htm").is_file() {
            Some((root.to_string(), "index.htm".to_string()))
        } else {
            None
        }
    })
}

/// Any page directly in `folder`: `home`, `main` or `default` first, then by name.
pub fn any_page(folder: &Path) -> Option<String> {
    let rank = |name: &str| {
        let stem = Path::new(name).file_stem().map(|s| s.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        ["home", "main", "default"].iter().position(|p| *p == stem).unwrap_or(3)
    };
    std::fs::read_dir(folder)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && is_page(p))
        .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
        // dot-files are never served
        .filter(|n| safe_name(n) && !n.starts_with('.'))
        .min_by_key(|n| (rank(n), n.to_lowercase()))
}

/// Drive roots, the user profile and its everyday folders: serving one of
/// them would publish personal files.
pub fn is_personal_folder(folder: &Path) -> bool {
    if folder.parent().is_none() {
        return true;
    }
    let same = |a: &Path| crate::security::path_is_within(a, folder) && crate::security::path_is_within(folder, a);
    let home = dirs::home_dir();
    let users = home.as_ref().and_then(|h| h.parent().map(Path::to_path_buf));
    [home, users, dirs::desktop_dir(), dirs::download_dir(), dirs::document_dir(), dirs::picture_dir(), dirs::video_dir(), dirs::audio_dir()]
        .iter()
        .flatten()
        .any(|d| same(d))
}
