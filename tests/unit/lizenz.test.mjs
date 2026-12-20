// Regeln der Lizenz (supabase/functions/lizenz) und Stripe-Signatur (supabase/functions/stripe-webhook)
import { test } from "node:test";
import assert from "node:assert/strict";
import { createHmac, generateKeyPairSync } from "node:crypto";
import { entscheide, testBis, signiere, ladeSchluessel, START, BETA_BIS, MAX_MACS } from "../../supabase/functions/lizenz/logik.ts";
import { signaturOk, lizenzAus } from "../../supabase/functions/stripe-webhook/logik.ts";

const TAG = 864e5;

test("Beta-Konto testet bis 31.01., neues Konto 14 Tage", () => {
  const beta = Date.parse("2026-11-20T10:00:00Z");
  assert.equal(testBis(beta), BETA_BIS);
  const neu = START + 3 * TAG;
  assert.equal(testBis(neu), neu + 14 * TAG);
  // Konto kurz vor dem Launch: 14 Tage, wenn das später ist als der 31.01.
  const knapp = START - TAG;
  assert.equal(testBis(knapp), Math.max(BETA_BIS, knapp + 14 * TAG));
});

test("ohne Kauf: Test, danach keine Lizenz", () => {
  const seit = START + TAG;
  const t = entscheide(seit + TAG, seit, false, 0, false);
  assert.equal(t.ok && t.art, "test");
  assert.ok(t.exp <= seit + 14 * TAG);
  const aus = entscheide(seit + 15 * TAG, seit, false, 0, false);
  assert.deepEqual(aus, { ok: false, fehler: "keine_lizenz", testBis: seit + 14 * TAG });
});

test("Test-Token gilt nie länger als 7 Tage (Lukas 20.12.)", () => {
  const jetzt = Date.parse("2026-12-08T10:00:00Z");
  const t = entscheide(jetzt, jetzt - TAG, false, 0, false);
  assert.equal(t.exp, jetzt + 7 * TAG);
});

test("gekauft: zwei Macs, der dritte wird abgewiesen, bekannte gehen immer", () => {
  const j = START + 100 * TAG;
  assert.equal(entscheide(j, START, true, 0, false).art, "voll");
  assert.equal(entscheide(j, START, true, MAX_MACS - 1, false).ok, true);
  assert.deepEqual(entscheide(j, START, true, MAX_MACS, false), { ok: false, fehler: "zu_viele_macs" });
  assert.equal(entscheide(j, START, true, MAX_MACS, true).ok, true);
  assert.equal(entscheide(j, START, true, 0, false).exp, j + 7 * TAG);
});

test("Token: Ed25519 über die JSON-Bytes, prüfbar mit dem öffentlichen Schlüssel", async () => {
  const { privateKey, publicKey } = generateKeyPairSync("ed25519");
  const key = await ladeSchluessel(privateKey.export({ type: "pkcs8", format: "der" }).toString("base64"));
  const token = await signiere({ v: 1, sub: "x", art: "voll" }, key);
  const [daten, sig] = token.split(".");
  const roh = Buffer.from(daten, "base64url");
  assert.deepEqual(JSON.parse(roh), { v: 1, sub: "x", art: "voll" });
  const pub = await crypto.subtle.importKey("spki", publicKey.export({ type: "spki", format: "der" }), { name: "Ed25519" }, false, ["verify"]);
  assert.ok(await crypto.subtle.verify("Ed25519", pub, Buffer.from(sig, "base64url"), roh));
  roh[2] ^= 1;
  assert.ok(!(await crypto.subtle.verify("Ed25519", pub, Buffer.from(sig, "base64url"), roh)));
});

test("Stripe: nur gültige, frische Signatur", async () => {
  const geheim = "whsec_test";
  const body = '{"id":"evt_1"}';
  const t = 1_800_000_000;
  const v1 = createHmac("sha256", geheim).update(`${t}.${body}`).digest("hex");
  assert.ok(await signaturOk(body, `t=${t},v1=${v1}`, geheim, t + 10));
  assert.ok(!(await signaturOk(body + " ", `t=${t},v1=${v1}`, geheim, t + 10)), "Body verändert");
  assert.ok(!(await signaturOk(body, `t=${t},v1=${v1}`, "whsec_anders", t + 10)), "falsches Geheimnis");
  assert.ok(!(await signaturOk(body, `t=${t},v1=${v1}`, geheim, t + 301)), "zu alt");
  assert.ok(!(await signaturOk(body, null, geheim, t)));
  assert.ok(!(await signaturOk(body, `t=${t},v1=${v1}`, "", t)), "ohne Geheimnis nie gültig");
});

test("Stripe: nur bezahlte Käufe mit Konto-ID werden Lizenz", () => {
  const s = { id: "cs_1", mode: "payment", payment_status: "paid", client_reference_id: "0F8E3C1A-1111-4222-8333-444455556666", amount_total: 1900, currency: "eur" };
  const ev = (type, o = {}) => ({ type, data: { object: { ...s, ...o } } });
  assert.deepEqual(lizenzAus(ev("checkout.session.completed")), { user_id: "0f8e3c1a-1111-4222-8333-444455556666", stripe_session: "cs_1", betrag: 1900, waehrung: "eur" });
  assert.ok(lizenzAus(ev("checkout.session.async_payment_succeeded")));
  assert.equal(lizenzAus(ev("checkout.session.completed", { payment_status: "unpaid" })), null, "SEPA noch offen");
  assert.equal(lizenzAus(ev("checkout.session.completed", { client_reference_id: null })), null);
  assert.equal(lizenzAus(ev("checkout.session.completed", { client_reference_id: "'; drop table" })), null);
  assert.equal(lizenzAus(ev("checkout.session.completed", { mode: "subscription" })), null);
  assert.equal(lizenzAus(ev("payment_intent.succeeded")), null);
});
