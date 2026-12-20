// Reine Regeln der Lizenz, ohne Netz und ohne Datenbank (getestet in tests/lizenz.test.mjs).

export const START = Date.parse("2027-01-19T00:00:00+01:00"); // Kauf-Launch
export const BETA_BIS = Date.parse("2027-02-01T00:00:00+01:00"); // Beta-Konten laufen bis einschließlich 31.01.
export const TEST_TAGE = 14; // neue Konten ab dem Kauf-Launch
export const OFFLINE_TAGE = 7; // so lange gilt ein Token ohne Netz (Lukas 20.12., vorher 30)
export const MAX_MACS = 2;

const TAG = 24 * 60 * 60 * 1000;

/** Bis wann ein Konto ohne Kauf testen darf (ms). */
export function testBis(kontoSeit: number): number {
  const test = kontoSeit + TEST_TAGE * TAG;
  return kontoSeit < START ? Math.max(BETA_BIS, test) : test;
}

export type Entscheid =
  | { ok: true; art: "voll" | "test"; exp: number }
  | { ok: false; fehler: "keine_lizenz"; testBis: number }
  | { ok: false; fehler: "zu_viele_macs" };

/**
 * gekauft: hat das Konto eine Lizenz; macs: schon eingetragene Macs (ohne diesen);
 * bekannt: ist dieser Mac schon eingetragen.
 */
export function entscheide(jetzt: number, kontoSeit: number, gekauft: boolean, andereMacs: number, bekannt: boolean): Entscheid {
  const offline = jetzt + OFFLINE_TAGE * TAG;
  if (gekauft) {
    if (!bekannt && andereMacs >= MAX_MACS) return { ok: false, fehler: "zu_viele_macs" };
    return { ok: true, art: "voll", exp: offline };
  }
  const bis = testBis(kontoSeit);
  if (jetzt >= bis) return { ok: false, fehler: "keine_lizenz", testBis: bis };
  return { ok: true, art: "test", exp: Math.min(bis, offline) };
}

const b64url = (bytes: Uint8Array) =>
  btoa(String.fromCharCode(...bytes)).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");

/** Token = base64url(JSON) + "." + base64url(Ed25519-Signatur über die JSON-Bytes). */
export async function signiere(payload: Record<string, unknown>, schluessel: CryptoKey): Promise<string> {
  const daten = new TextEncoder().encode(JSON.stringify(payload));
  const sig = new Uint8Array(await crypto.subtle.sign("Ed25519", schluessel, daten));
  return b64url(daten) + "." + b64url(sig);
}

/** Privater Schlüssel als PKCS8 in Base64 (Secret LIZENZ_SCHLUESSEL). */
export function ladeSchluessel(pkcs8b64: string): Promise<CryptoKey> {
  const der = Uint8Array.from(atob(pkcs8b64.trim()), (c) => c.charCodeAt(0));
  return crypto.subtle.importKey("pkcs8", der, { name: "Ed25519" }, false, ["sign"]);
}
