// Prüft die Stripe-Signatur (Header Stripe-Signature: t=…,v1=…) ohne Stripe-SDK.
// https://docs.stripe.com/webhooks#verify-manually

export const TOLERANZ_S = 300;

const hex = (buf: ArrayBuffer) => [...new Uint8Array(buf)].map((b) => b.toString(16).padStart(2, "0")).join("");

function gleich(a: string, b: string): boolean {
  if (a.length !== b.length) return false;
  let d = 0;
  for (let i = 0; i < a.length; i++) d |= a.charCodeAt(i) ^ b.charCodeAt(i);
  return d === 0;
}

export async function signaturOk(roh: string, kopf: string | null, geheimnis: string, jetztS = Math.floor(Date.now() / 1000)): Promise<boolean> {
  if (!kopf || !geheimnis) return false;
  const teile = kopf.split(",").map((p) => p.split("=", 2));
  const t = Number(teile.find(([k]) => k === "t")?.[1]);
  const v1 = teile.filter(([k]) => k === "v1").map(([, v]) => v);
  if (!Number.isFinite(t) || !v1.length || Math.abs(jetztS - t) > TOLERANZ_S) return false;
  const key = await crypto.subtle.importKey("raw", new TextEncoder().encode(geheimnis), { name: "HMAC", hash: "SHA-256" }, false, ["sign"]);
  const soll = hex(await crypto.subtle.sign("HMAC", key, new TextEncoder().encode(`${t}.${roh}`)));
  return v1.some((v) => gleich(v, soll));
}

const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

/** Aus einem Stripe-Event die Lizenz-Zeile machen, oder null, wenn es keine bezahlte Lizenz ist. */
export function lizenzAus(event: any): { user_id: string; stripe_session: string; betrag: number | null; waehrung: string | null } | null {
  if (event?.type !== "checkout.session.completed" && event?.type !== "checkout.session.async_payment_succeeded") return null;
  const s = event.data?.object;
  if (!s || s.mode !== "payment" || s.payment_status !== "paid") return null;
  if (typeof s.client_reference_id !== "string" || !UUID.test(s.client_reference_id)) return null;
  return { user_id: s.client_reference_id.toLowerCase(), stripe_session: s.id, betrag: s.amount_total ?? null, waehrung: s.currency ?? null };
}
