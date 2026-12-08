// Lizenz für Archery 1.x (Sicherheitscheck 08.12., Befund B).
// Die Supabase-Funktion `lizenz` stellt pro Mac ein Token aus:
// base64url(JSON) "." base64url(Ed25519-Signatur über die JSON-Bytes).
// Die App prüft es hier mit dem eingebauten öffentlichen Schlüssel, nicht im
// Fenster-Code. Ein Token gilt nur auf dem Mac, für den es ausgestellt ist, und
// nur bis `exp` (höchstens 30 Tage ohne Netz).

use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;
use ed25519_dalek::{Signature, VerifyingKey};
use serde::{Deserialize, Serialize};

/// Öffentlicher Schlüssel (32 Byte, Base64). Den privaten Teil hat nur Supabase
/// (Secret LIZENZ_SCHLUESSEL). Erzeugt von Lukas am 08.12.2026.
pub const OEFFENTLICH: &str = "hnDjcVXi5e77bwE5AOvu5Kv/sLVqdxKl+yRd0vQaCnA=";

/// Ab hier verlangt die App eine Lizenz (Kauf-Launch 19.01.2027, 00:00 MEZ).
pub const START: u64 = 1_800_313_200;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Lizenz {
    pub v: u32,
    pub sub: String,
    #[serde(default)]
    pub email: String,
    pub mac: String,
    /// "voll" (gekauft) oder "test"
    pub art: String,
    pub iat: u64,
    pub exp: u64,
    /// Entwicklermodus (08.12., Lukas): nur Konten mit app_metadata.developer.
    /// Schaltet Vorab-Kanal und Testblöcke frei; fehlt er, gilt die Hauptversion.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dev: bool,
}

pub fn pruefe(token: &str, oeffentlich: &str, mac: &str, jetzt: u64) -> Result<Lizenz, String> {
    let key: [u8; 32] = STANDARD
        .decode(oeffentlich.trim())
        .ok()
        .and_then(|b| b.try_into().ok())
        .ok_or("Lizenzschlüssel fehlt")?;
    let key = VerifyingKey::from_bytes(&key).map_err(|_| "Lizenzschlüssel ungültig")?;
    let (daten, sig) = token.trim().split_once('.').ok_or("Lizenz unlesbar")?;
    let daten = URL_SAFE_NO_PAD.decode(daten).map_err(|_| "Lizenz unlesbar")?;
    let sig: [u8; 64] = URL_SAFE_NO_PAD
        .decode(sig)
        .ok()
        .and_then(|b| b.try_into().ok())
        .ok_or("Lizenz unlesbar")?;
    key.verify_strict(&daten, &Signature::from_bytes(&sig)).map_err(|_| "Lizenz nicht echt")?;
    let l: Lizenz = serde_json::from_slice(&daten).map_err(|_| "Lizenz unlesbar")?;
    if l.v != 1 || (l.art != "voll" && l.art != "test") {
        return Err("Lizenz unbekannt".into());
    }
    if l.mac != mac {
        return Err("Lizenz gehört zu einem anderen Mac".into());
    }
    if l.exp <= jetzt {
        return Err("Lizenz abgelaufen".into());
    }
    Ok(l)
}

/// Kennung dieses Macs: Hash der Hardware-UUID, die UUID selbst verlässt den Mac nicht.
pub fn mac_id() -> String {
    static ID: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    ID.get_or_init(|| {
        let uuid = hardware_uuid().unwrap_or_default();
        blake3::hash(format!("archery-lizenz:{uuid}").as_bytes()).to_hex().to_string()
    })
    .clone()
}

#[cfg(target_os = "macos")]
fn hardware_uuid() -> Option<String> {
    let out = std::process::Command::new("/usr/sbin/ioreg").args(["-rd1", "-c", "IOPlatformExpertDevice"]).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text.lines().find(|l| l.contains("\"IOPlatformUUID\""))?;
    let uuid = line.rsplit('"').nth(1)?.to_string();
    (!uuid.is_empty()).then_some(uuid)
}

#[cfg(not(target_os = "macos"))]
fn hardware_uuid() -> Option<String> {
    std::fs::read_to_string("/etc/machine-id").ok().map(|s| s.trim().to_string())
}

/// Name des Macs für die Liste „Einen Mac abmelden“.
pub fn mac_name() -> String {
    #[cfg(target_os = "macos")]
    if let Ok(out) = std::process::Command::new("/usr/sbin/scutil").args(["--get", "ComputerName"]).output() {
        let name = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if !name.is_empty() {
            return name.chars().take(80).collect();
        }
    }
    "Mac".into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    const MAC: &str = "abcdef0123456789abcdef0123456789";

    fn setup() -> (SigningKey, String) {
        let sk = SigningKey::from_bytes(&[7u8; 32]);
        let pk = STANDARD.encode(sk.verifying_key().to_bytes());
        (sk, pk)
    }

    fn token(sk: &SigningKey, json: &str) -> String {
        let sig = sk.sign(json.as_bytes());
        format!("{}.{}", URL_SAFE_NO_PAD.encode(json), URL_SAFE_NO_PAD.encode(sig.to_bytes()))
    }

    fn json(mac: &str, art: &str, exp: u64) -> String {
        format!(r#"{{"v":1,"sub":"u1","email":"a@b.c","mac":"{mac}","art":"{art}","iat":1,"exp":{exp}}}"#)
    }

    #[test]
    fn echtes_token_gilt() {
        let (sk, pk) = setup();
        let l = pruefe(&token(&sk, &json(MAC, "voll", 2000)), &pk, MAC, 1000).unwrap();
        assert_eq!((l.art.as_str(), l.sub.as_str(), l.exp), ("voll", "u1", 2000));
    }

    #[test]
    fn faelschung_faellt_durch() {
        let (sk, pk) = setup();
        let echt = token(&sk, &json(MAC, "test", 2000));
        // Inhalt geändert (test → voll), Signatur bleibt: ungültig
        let (_, sig) = echt.split_once('.').unwrap();
        let falsch = format!("{}.{sig}", URL_SAFE_NO_PAD.encode(json(MAC, "voll", 2000)));
        assert_eq!(pruefe(&falsch, &pk, MAC, 1000).unwrap_err(), "Lizenz nicht echt");
        // eigener Schlüssel: ungültig
        let fremd = SigningKey::from_bytes(&[9u8; 32]);
        assert_eq!(pruefe(&token(&fremd, &json(MAC, "voll", 2000)), &pk, MAC, 1000).unwrap_err(), "Lizenz nicht echt");
        assert!(pruefe("quatsch", &pk, MAC, 1000).is_err());
        assert!(pruefe("", &pk, MAC, 1000).is_err());
    }

    #[test]
    fn anderer_mac_und_ablauf() {
        let (sk, pk) = setup();
        let t = token(&sk, &json(MAC, "voll", 2000));
        assert_eq!(pruefe(&t, &pk, "ffff0123456789abcdef0123456789ab", 1000).unwrap_err(), "Lizenz gehört zu einem anderen Mac");
        assert_eq!(pruefe(&t, &pk, MAC, 2000).unwrap_err(), "Lizenz abgelaufen");
    }

    #[test]
    fn entwickler_nur_aus_signiertem_token() {
        let (sk, pk) = setup();
        assert!(!pruefe(&token(&sk, &json(MAC, "voll", 2000)), &pk, MAC, 1000).unwrap().dev);
        let dev = json(MAC, "test", 2000).replace("}", r#","dev":true}"#);
        assert!(pruefe(&token(&sk, &dev), &pk, MAC, 1000).unwrap().dev);
        // dev nachträglich eingesetzt: Signatur passt nicht mehr
        let ohne = token(&sk, &json(MAC, "test", 2000));
        let (_, sig) = ohne.split_once('.').unwrap();
        assert!(pruefe(&format!("{}.{sig}", URL_SAFE_NO_PAD.encode(&dev)), &pk, MAC, 1000).is_err());
    }

    #[test]
    fn ohne_schluessel_nie_gueltig() {
        let (sk, _) = setup();
        assert_eq!(pruefe(&token(&sk, &json(MAC, "voll", 2000)), "", MAC, 1000).unwrap_err(), "Lizenzschlüssel fehlt");
    }

    #[test]
    fn unbekannte_art() {
        let (sk, pk) = setup();
        assert_eq!(pruefe(&token(&sk, &json(MAC, "studio", 2000)), &pk, MAC, 1000).unwrap_err(), "Lizenz unbekannt");
    }

    #[test]
    fn mac_id_ist_hex() {
        let id = mac_id();
        assert_eq!(id.len(), 64);
        assert!(id.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn eingebauter_schluessel_ist_gueltig() {
        let b: [u8; 32] = STANDARD.decode(OEFFENTLICH).unwrap().try_into().unwrap();
        assert!(VerifyingKey::from_bytes(&b).is_ok());
    }

    #[test]
    fn start_ist_19_januar() {
        // 2027-01-19T00:00:00+01:00
        assert_eq!(START, 1_800_313_200);
    }
}
