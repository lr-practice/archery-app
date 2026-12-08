// Stellt der App ein signiertes Lizenz-Token für diesen Mac aus.
// POST { mac, name }            → 200 { token, art, exp } | 402 keine_lizenz | 409 zu_viele_macs (+ macs)
// POST { mac, abmelden: macId } → meldet einen eigenen Mac ab, danach wie oben
// Angemeldet sein ist Pflicht (Authorization: Bearer <access_token> des Kontos).
// Secret: LIZENZ_SCHLUESSEL (Ed25519, PKCS8, Base64). Den öffentlichen Teil kennt die App.
import { createClient } from "npm:@supabase/supabase-js@2";
import { entscheide, ladeSchluessel, signiere } from "./logik.ts";

const URL_ = Deno.env.get("SUPABASE_URL")!;
const admin = createClient(URL_, Deno.env.get("SUPABASE_SERVICE_ROLE_KEY")!, { auth: { persistSession: false } });
const schluessel = ladeSchluessel(Deno.env.get("LIZENZ_SCHLUESSEL") ?? "");
schluessel.catch(() => console.error("LIZENZ_SCHLUESSEL fehlt oder ist ungültig"));

// Die App ruft aus ihrem Fenster (tauri://localhost) auf, der Browser fragt vorher per OPTIONS.
// Zugriff regelt das Bearer-Token, keine Cookies, daher ist * hier unbedenklich.
const CORS = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Methods": "POST, OPTIONS",
  "Access-Control-Allow-Headers": "authorization, apikey, content-type, x-client-info",
};

const antwort = (status: number, body: unknown) =>
  new Response(JSON.stringify(body), { status, headers: { ...CORS, "Content-Type": "application/json", "Cache-Control": "no-store" } });

// Kann die Datenbank nicht gelesen oder beschrieben werden, gibt es kein Token (sonst fiele die Mac-Grenze weg).
const dbFehler = (e: unknown) => {
  console.error("Datenbank", e);
  return antwort(500, { fehler: "datenbank" });
};

const macOk = (m: unknown): m is string => typeof m === "string" && /^[a-f0-9]{16,128}$/.test(m);

Deno.serve(async (req) => {
  if (req.method === "OPTIONS") return new Response(null, { status: 204, headers: CORS });
  if (req.method !== "POST") return antwort(405, { fehler: "methode" });

  const jwt = (req.headers.get("Authorization") ?? "").replace(/^Bearer\s+/i, "");
  const { data: wer, error: authFehler } = await admin.auth.getUser(jwt);
  if (authFehler || !wer?.user) return antwort(401, { fehler: "anmelden" });
  const user = wer.user;

  const body = await req.json().catch(() => ({}));
  const mac = body?.mac;
  if (!macOk(mac)) return antwort(400, { fehler: "mac" });
  const name = typeof body?.name === "string" ? body.name.slice(0, 80) : "";

  if (body?.abmelden !== undefined) {
    if (!macOk(body.abmelden)) return antwort(400, { fehler: "mac" });
    const { error } = await admin.from("lizenz_macs").delete().eq("user_id", user.id).eq("mac_id", body.abmelden);
    if (error) return dbFehler(error);
  }

  const [{ data: lizenz, error: f1 }, { data: macs, error: f2 }] = await Promise.all([
    admin.from("lizenzen").select("art").eq("user_id", user.id).maybeSingle(),
    admin.from("lizenz_macs").select("mac_id, name, zuletzt").eq("user_id", user.id),
  ]);
  if (f1 || f2) return dbFehler(f1 ?? f2);
  const liste = macs ?? [];
  const bekannt = liste.some((m) => m.mac_id === mac);
  const jetzt = Date.now();
  const e = entscheide(jetzt, Date.parse(user.created_at), !!lizenz, liste.filter((m) => m.mac_id !== mac).length, bekannt);

  if (!e.ok && e.fehler === "zu_viele_macs") {
    return antwort(409, { fehler: e.fehler, macs: liste.map((m) => ({ mac: m.mac_id, name: m.name, zuletzt: m.zuletzt })) });
  }
  if (!e.ok) return antwort(402, { fehler: e.fehler, testBis: e.testBis });

  const { error: f3 } = await admin.from("lizenz_macs").upsert({ user_id: user.id, mac_id: mac, name, zuletzt: new Date(jetzt).toISOString() });
  if (f3) return dbFehler(f3);

  // Entwicklermodus (08.12., Lukas): nur Konten mit app_metadata.developer, setzt nur der Server
  const dev = user.app_metadata?.developer === true ? { dev: true } : {};
  const token = await signiere(
    { v: 1, sub: user.id, email: user.email, mac, art: e.art, iat: Math.floor(jetzt / 1000), exp: Math.floor(e.exp / 1000), ...dev },
    await schluessel,
  );
  return antwort(200, { token, art: e.art, exp: Math.floor(e.exp / 1000) });
});
