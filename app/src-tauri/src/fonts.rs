//! Typefaces (App 0.49.0, Lukas 01.12.): Schriftdateien aus allen Zonen lesen,
//! dauerhaft für den Mac-Benutzer aktivieren oder deaktivieren (CoreText) und
//! melden, welche Familien der Mac gerade kennt.

use serde::Serialize;
use std::path::Path;

pub const FONT_EXTS: &[&str] = &["otf", "ttf", "ttc", "otc", "woff", "woff2"];
/// Diese Formate aktiviert macOS; WOFF und WOFF2 lassen sich nur ansehen.
const ACTIVATE_EXTS: &[&str] = &["otf", "ttf", "ttc", "otc"];

pub fn is_font(path: &Path) -> bool {
    FONT_EXTS.contains(&ext(path).as_str())
}

fn ext(path: &Path) -> String {
    path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase()
}

/// Ein Schnitt. Eine Familie bildet die Oberfläche aus `family`.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Face {
    pub path: String,
    pub rel: String,
    pub zone: String,
    pub family: String,
    pub style: String,
    pub foundry: String,
    /// serif, sans, mono, display, script oder "" (unbekannt)
    pub class: String,
    pub weight: u16,
    pub italic: bool,
    pub format: String,
    pub index: u32,
    pub added: i64,
    pub can_activate: bool,
}

/// Liest alle Schnitte einer Datei. Bei WOFF/WOFF2 (komprimiert) oder kaputten
/// Dateien steht der Dateiname als Familie da.
pub fn faces(abs: &Path, rel: &str, added: i64) -> Vec<Face> {
    let format = ext(abs);
    let zone = rel.split('/').next().unwrap_or("").to_string();
    let stem = abs.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
    let base = Face {
        path: abs.to_string_lossy().into_owned(),
        rel: rel.to_string(),
        zone,
        family: stem.clone(),
        style: String::new(),
        foundry: String::new(),
        class: String::new(),
        weight: 400,
        italic: false,
        format: format.clone(),
        index: 0,
        added,
        can_activate: ACTIVATE_EXTS.contains(&format.as_str()),
    };
    let parsed = if format.starts_with("woff") { None } else { std::fs::read(abs).ok() };
    let Some(data) = parsed else { return vec![base] };
    let count = ttf_parser::fonts_in_collection(&data).unwrap_or(1).max(1);
    let mut out = Vec::new();
    for index in 0..count {
        let Ok(face) = ttf_parser::Face::parse(&data, index) else { continue };
        out.push(describe(&face, Face { index, ..base.clone() }));
    }
    if out.is_empty() {
        out.push(base);
    }
    out
}

fn name(face: &ttf_parser::Face, ids: &[u16]) -> Option<String> {
    for id in ids {
        let found = face.names().into_iter().filter(|n| n.name_id == *id).find_map(|n| n.to_string());
        if let Some(s) = found.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) {
            return Some(s);
        }
    }
    None
}

fn describe(face: &ttf_parser::Face, mut f: Face) -> Face {
    use ttf_parser::name_id::*;
    if let Some(fam) = name(face, &[TYPOGRAPHIC_FAMILY, FAMILY]) {
        f.family = fam;
    }
    f.style = name(face, &[TYPOGRAPHIC_SUBFAMILY, SUBFAMILY]).unwrap_or_default();
    f.foundry = name(face, &[MANUFACTURER]).unwrap_or_default();
    f.weight = face.weight().to_number();
    f.italic = face.is_italic();
    f.class = classify(face, &f.family).to_string();
    f
}

/// Klasse aus OS/2 (sFamilyClass, Panose), Monospace aus post.isFixedPitch.
fn classify(face: &ttf_parser::Face, family: &str) -> &'static str {
    if face.is_monospaced() {
        return "mono";
    }
    let lower = family.to_lowercase();
    if lower.contains("mono") {
        return "mono";
    }
    if lower.contains("display") || lower.contains("poster") {
        return "display";
    }
    let raw = face.raw_face();
    if let Some(os2) = raw.table(ttf_parser::Tag::from_bytes(b"OS/2")) {
        if os2.len() >= 42 {
            let class = os2[30];
            let panose_family = os2[32];
            let panose_serif = os2[33];
            match class {
                1..=5 | 7 => return "serif",
                8 => return "sans",
                9 => return "display",
                10 => return "script",
                _ => {}
            }
            match panose_family {
                2 if (11..=13).contains(&panose_serif) => return "sans",
                2 if (2..=10).contains(&panose_serif) => return "serif",
                3 => return "script",
                4 => return "display",
                _ => {}
            }
        }
    }
    if lower.contains("serif") && !lower.contains("sans") {
        return "serif";
    }
    if lower.contains("sans") || lower.contains("grotesk") || lower.contains("gothic") {
        return "sans";
    }
    ""
}

/// Familien, die der Mac gerade kennt (aktiv, egal von wo installiert).
#[cfg(target_os = "macos")]
pub fn active_families() -> Vec<String> {
    use core_foundation::array::CFArray;
    use core_foundation::base::TCFType;
    use core_foundation::string::CFString;
    #[link(name = "CoreText", kind = "framework")]
    extern "C" {
        fn CTFontManagerCopyAvailableFontFamilyNames() -> core_foundation::array::CFArrayRef;
    }
    unsafe {
        let r = CTFontManagerCopyAvailableFontFamilyNames();
        if r.is_null() {
            return Vec::new();
        }
        let arr: CFArray<CFString> = CFArray::wrap_under_create_rule(r);
        arr.iter().map(|s| s.to_string()).collect()
    }
}

#[cfg(not(target_os = "macos"))]
pub fn active_families() -> Vec<String> {
    Vec::new()
}

/// Dauerhaft für den Benutzer (kCTFontManagerScopePersistent = 2) an- oder abmelden.
#[cfg(target_os = "macos")]
pub fn set_active(paths: &[String], on: bool) -> Result<(), String> {
    use core_foundation::base::TCFType;
    use core_foundation::url::{CFURL, CFURLRef};
    #[link(name = "CoreText", kind = "framework")]
    extern "C" {
        fn CTFontManagerRegisterFontsForURL(url: CFURLRef, scope: u32, error: *mut *const std::ffi::c_void) -> bool;
        fn CTFontManagerUnregisterFontsForURL(url: CFURLRef, scope: u32, error: *mut *const std::ffi::c_void) -> bool;
        fn CFErrorGetCode(err: *const std::ffi::c_void) -> isize;
    }
    let mut failed = Vec::new();
    for p in paths {
        let path = Path::new(p);
        if !ACTIVATE_EXTS.contains(&ext(path).as_str()) || !path.is_file() {
            failed.push(p.clone());
            continue;
        }
        let Some(url) = CFURL::from_path(path, false) else {
            failed.push(p.clone());
            continue;
        };
        let mut e: *const std::ffi::c_void = std::ptr::null();
        let ok = unsafe {
            if on {
                CTFontManagerRegisterFontsForURL(url.as_concrete_TypeRef(), 2, &mut e)
            } else {
                CTFontManagerUnregisterFontsForURL(url.as_concrete_TypeRef(), 2, &mut e)
            }
        };
        let code = if e.is_null() { 0 } else { unsafe { CFErrorGetCode(e) } };
        if !e.is_null() {
            unsafe { core_foundation::base::CFRelease(e) };
        }
        // Schon angemeldet (105) bzw. nicht angemeldet (201) zählt nicht als Fehler
        if !ok && code != 105 && code != 201 {
            failed.push(p.clone());
        }
    }
    if failed.is_empty() {
        Ok(())
    } else {
        Err(format!("font-activate:{}", failed.len()))
    }
}

#[cfg(not(target_os = "macos"))]
pub fn set_active(_paths: &[String], _on: bool) -> Result<(), String> {
    Err("mac-only".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_family_style_and_class_from_a_real_font() {
        // Eine Schrift aus dem System, die es auf Linux-Runnern und dem Mac nicht
        // sicher gibt: dann nur den Dateinamen-Fall prüfen.
        let dir = tempfile::tempdir().unwrap();
        let woff = dir.path().join("Demo Grotesk.woff2");
        std::fs::write(&woff, b"wOF2").unwrap();
        let f = faces(&woff, "Type/Demo Grotesk.woff2", 5);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].family, "Demo Grotesk");
        assert_eq!(f[0].zone, "Type");
        assert!(!f[0].can_activate);
        assert!(is_font(Path::new("a/B.OTF")));
        assert!(!is_font(Path::new("a/b.png")));
        for sys in ["/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf", "/System/Library/Fonts/Supplemental/Georgia.ttf"] {
            let p = Path::new(sys);
            if !p.is_file() {
                continue;
            }
            let f = faces(p, "Type/x.ttf", 0);
            assert!(!f[0].family.is_empty() && f[0].family != "x");
            assert_eq!(f[0].class, "serif");
            assert!(f[0].can_activate);
        }
    }
}
