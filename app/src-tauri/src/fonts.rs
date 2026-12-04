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
    // Ohne lesbare Namen: Familie und Schnitt aus dem Dateinamen („Inter-BoldItalic“)
    let base = from_stem(base);
    let Ok(raw) = std::fs::read(abs) else { return vec![base] };
    // WOFF/WOFF2: die Tabellen mit den Namen entpacken (0.50.2), vorher stand nur
    // der Dateiname da und jede Datei wurde eine eigene Familie
    let data = match &raw[..raw.len().min(4)] {
        b"wOFF" => woff1(&raw),
        b"wOF2" => woff2(&raw),
        _ => Some(raw),
    };
    let Some(data) = data else { return vec![base] };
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
    f.style = name(face, &[TYPOGRAPHIC_SUBFAMILY, SUBFAMILY]).unwrap_or_default();
    if let Some(fam) = name(face, &[TYPOGRAPHIC_FAMILY]) {
        f.family = fam;
    } else if let Some(fam) = name(face, &[FAMILY]) {
        // Ältere Schriften tragen den Schnitt im Familiennamen („Inter Medium“):
        // dann gehört der Schnitt zur Familie „Inter“
        let (family, style) = split_style(&fam);
        f.family = family;
        if !style.is_empty() && matches!(f.style.as_str(), "" | "Regular" | "Italic" | "Bold" | "Bold Italic") {
            f.style = if f.style == "Italic" || f.style == "Bold Italic" { format!("{style} Italic") } else { style };
        }
    }
    f.foundry = name(face, &[MANUFACTURER]).unwrap_or_default();
    f.weight = face.weight().to_number();
    f.italic = face.is_italic();
    f.class = classify(face, &f.family).to_string();
    f
}

/// Wörter, die einen Schnitt benennen, nicht die Familie
const STYLE_WORDS: &[&str] = &[
    "hairline", "thin", "extralight", "ultralight", "light", "book", "regular", "normal", "roman", "medium", "semibold", "demibold",
    "bold", "extrabold", "ultrabold", "heavy", "black", "ultra", "italic", "oblique", "it", "extra", "semi", "demi",
];

/// Schnitt-Wörter am Ende abtrennen: „Inter Medium“ → („Inter“, „Medium“),
/// „InterBoldItalic“ → („Inter“, „Bold Italic“). Bleibt nichts übrig, bleibt alles.
fn split_style(name: &str) -> (String, String) {
    // CamelCase in Wörter: „InterBoldItalic“ → „Inter Bold Italic“
    let mut spaced = String::new();
    let mut prev = ' ';
    for c in name.chars() {
        if c.is_uppercase() && prev.is_lowercase() {
            spaced.push(' ');
        }
        spaced.push(c);
        prev = c;
    }
    let words: Vec<&str> = spaced.split(|c: char| c == ' ' || c == '-' || c == '_').filter(|w| !w.is_empty()).collect();
    let mut cut = words.len();
    while cut > 1 && STYLE_WORDS.contains(&words[cut - 1].to_ascii_lowercase().as_str()) {
        cut -= 1;
    }
    if cut == words.len() {
        return (name.trim().to_string(), String::new());
    }
    (words[..cut].join(" "), words[cut..].join(" "))
}

/// Gewicht aus dem Namen des Schnitts (nur, wenn die Datei selbst nichts sagt)
fn weight_of(style: &str) -> u16 {
    let s = style.to_ascii_lowercase().replace([' ', '-', '_'], "");
    for (w, n) in [
        ("hairline", 100), ("thin", 100), ("extralight", 200), ("ultralight", 200), ("semibold", 600), ("demibold", 600),
        ("extrabold", 800), ("ultrabold", 800), ("light", 300), ("medium", 500), ("bold", 700), ("black", 900), ("heavy", 900),
    ] {
        if s.contains(w) {
            return n;
        }
    }
    400
}

fn from_stem(mut f: Face) -> Face {
    let (family, style) = split_style(&f.family);
    f.family = family;
    f.weight = weight_of(&style);
    f.italic = style.to_ascii_lowercase().contains("italic") || style.to_ascii_lowercase().contains("oblique");
    f.style = if style.is_empty() { "Regular".into() } else { style };
    f
}

// ---- WOFF und WOFF2: nur so viel entpacken, dass ttf-parser die Namen liest ----

fn be16(d: &[u8], at: usize) -> Option<u16> {
    d.get(at..at + 2).map(|b| u16::from_be_bytes([b[0], b[1]]))
}
fn be32(d: &[u8], at: usize) -> Option<u32> {
    d.get(at..at + 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
}

/// Ein schlichtes sfnt aus den Tabellen, Einträge nach Tag sortiert
fn sfnt(mut tables: Vec<([u8; 4], Vec<u8>)>) -> Vec<u8> {
    tables.sort_by(|a, b| a.0.cmp(&b.0));
    let n = tables.len();
    let mut out = Vec::new();
    out.extend_from_slice(&0x0001_0000u32.to_be_bytes());
    out.extend_from_slice(&(n as u16).to_be_bytes());
    out.extend_from_slice(&[0; 6]);
    let mut offset = 12 + 16 * n;
    for (tag, data) in &tables {
        out.extend_from_slice(tag);
        out.extend_from_slice(&[0; 4]);
        out.extend_from_slice(&(offset as u32).to_be_bytes());
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        offset += (data.len() + 3) & !3;
    }
    for (_, data) in &tables {
        out.extend_from_slice(data);
        out.resize((out.len() + 3) & !3, 0);
    }
    out
}

/// Tabellen, die für Namen, Gewicht und Klasse reichen
const KEEP: &[&[u8; 4]] = &[b"head", b"hhea", b"maxp", b"name", b"OS/2", b"post"];

fn woff1(d: &[u8]) -> Option<Vec<u8>> {
    use std::io::Read;
    let n = be16(d, 12)? as usize;
    let mut tables = Vec::new();
    for i in 0..n {
        let e = 44 + i * 20;
        let tag: [u8; 4] = d.get(e..e + 4)?.try_into().ok()?;
        if !KEEP.contains(&&tag) {
            continue;
        }
        let (off, comp, orig) = (be32(d, e + 4)? as usize, be32(d, e + 8)? as usize, be32(d, e + 12)? as usize);
        let raw = d.get(off..off + comp)?;
        let data = if comp < orig {
            let mut v = Vec::with_capacity(orig);
            flate2::read::ZlibDecoder::new(raw).read_to_end(&mut v).ok()?;
            v
        } else {
            raw.to_vec()
        };
        tables.push((tag, data));
    }
    Some(sfnt(tables))
}

const WOFF2_TAGS: [&[u8; 4]; 63] = [
    b"cmap", b"head", b"hhea", b"hmtx", b"maxp", b"name", b"OS/2", b"post", b"cvt ", b"fpgm", b"glyf", b"loca", b"prep", b"CFF ", b"VORG", b"EBDT",
    b"EBLC", b"gasp", b"hdmx", b"kern", b"LTSH", b"PCLT", b"VDMX", b"vhea", b"vmtx", b"BASE", b"GDEF", b"GPOS", b"GSUB", b"EBSC", b"JSTF", b"MATH",
    b"CBDT", b"CBLC", b"COLR", b"CPAL", b"SVG ", b"sbix", b"acnt", b"avar", b"bdat", b"bloc", b"bsln", b"cvar", b"fdsc", b"feat", b"fmtx", b"fvar",
    b"gvar", b"hsty", b"just", b"lcar", b"mort", b"morx", b"opbd", b"prop", b"trak", b"Zapf", b"Silf", b"Glat", b"Gloc", b"Feat", b"Sill",
];

fn base128(d: &[u8], at: &mut usize) -> Option<u32> {
    let mut v: u32 = 0;
    for _ in 0..5 {
        let b = *d.get(*at)?;
        *at += 1;
        v = v.checked_mul(128)? | (b & 0x7f) as u32;
        if b & 0x80 == 0 {
            return Some(v);
        }
    }
    None
}

fn woff2(d: &[u8]) -> Option<Vec<u8>> {
    use std::io::Read;
    // Sammlungen (ttcf) bleiben beim Dateinamen
    if d.get(4..8)? == b"ttcf" {
        return None;
    }
    let n = be16(d, 12)? as usize;
    let comp_len = be32(d, 20)? as usize;
    let mut at = 48;
    let mut dir = Vec::new();
    for _ in 0..n {
        let flags = *d.get(at)?;
        at += 1;
        let tag: [u8; 4] = if flags & 0x3f == 63 {
            let t = d.get(at..at + 4)?.try_into().ok()?;
            at += 4;
            t
        } else {
            *WOFF2_TAGS[(flags & 0x3f) as usize]
        };
        let orig = base128(d, &mut at)? as usize;
        let version = flags >> 6;
        // glyf/loca: Version 0 heißt umgeformt; bei allen anderen heißt 0 unverändert
        let transformed = if &tag == b"glyf" || &tag == b"loca" { version == 0 } else { version != 0 };
        let len = if transformed { base128(d, &mut at)? as usize } else { orig };
        dir.push((tag, len));
    }
    let mut stream = Vec::new();
    brotli_decompressor::Decompressor::new(d.get(at..at + comp_len)?, 4096).read_to_end(&mut stream).ok()?;
    let mut off = 0;
    let mut tables = Vec::new();
    for (tag, len) in dir {
        if KEEP.contains(&&tag) {
            tables.push((tag, stream.get(off..off + len)?.to_vec()));
        }
        off += len;
    }
    Some(sfnt(tables))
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
        assert_eq!(f[0].style, "Regular");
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

    #[test]
    fn woff_and_woff2_give_real_names() {
        // DejaVu (freie Lizenz), auf „Aa“ verkleinert
        let dir = tempfile::tempdir().unwrap();
        for (name, bytes) in [
            ("x1.woff", &include_bytes!("testdata/DejaVuSerif-Bold.woff")[..]),
            ("x2.woff2", &include_bytes!("testdata/DejaVuSerif-Bold.woff2")[..]),
        ] {
            let p = dir.path().join(name);
            std::fs::write(&p, bytes).unwrap();
            let f = faces(&p, "Type/x", 0);
            assert_eq!(f[0].family, "DejaVu Serif", "{name}");
            assert_eq!(f[0].style, "Bold", "{name}");
            assert_eq!(f[0].weight, 700, "{name}");
            assert_eq!(f[0].class, "serif", "{name}");
        }
    }

    #[test]
    fn style_words_leave_the_family() {
        assert_eq!(split_style("Inter Medium"), ("Inter".into(), "Medium".into()));
        assert_eq!(split_style("InterBoldItalic"), ("Inter".into(), "Bold Italic".into()));
        assert_eq!(split_style("Neue-Haas-Grotesk_SemiBold"), ("Neue Haas Grotesk".into(), "Semi Bold".into()));
        assert_eq!(split_style("Ultra"), ("Ultra".into(), "".into()));
        assert_eq!(split_style("Helvetica Neue"), ("Helvetica Neue".into(), "".into()));
        let f = from_stem(Face { family: "Söhne-Kräftig".into(), ..faces(Path::new("/nope/a.woff2"), "T/a", 0)[0].clone() });
        assert_eq!(f.family, "Söhne-Kräftig");
        let f = from_stem(Face { family: "GT-America-Light-Italic".into(), ..f });
        assert_eq!((f.family.as_str(), f.weight, f.italic), ("GT America", 300, true));
    }
}
