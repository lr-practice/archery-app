// Stripe meldet einen Kauf, wir tragen die Lizenz ins Konto ein.
// Der Zahlungslink hängt die Konto-ID als client_reference_id an (Kontoseite der Website).
// Secret: STRIPE_WEBHOOK_SECRET (whsec_…). Ohne gültige Signatur passiert nichts.
// In Supabase ohne JWT-Prüfung deployen (Stripe hat kein Supabase-Token): verify_jwt = false.
import { createClient } from "npm:@supabase/supabase-js@2";
import { lizenzAus, signaturOk } from "./logik.ts";

const admin = createClient(Deno.env.get("SUPABASE_URL")!, Deno.env.get("SUPABASE_SERVICE_ROLE_KEY")!, { auth: { persistSession: false } });
const GEHEIMNIS = Deno.env.get("STRIPE_WEBHOOK_SECRET") ?? "";

Deno.serve(async (req) => {
  if (req.method !== "POST") return new Response("methode", { status: 405 });
  const roh = await req.text();
  if (!(await signaturOk(roh, req.headers.get("Stripe-Signature"), GEHEIMNIS))) return new Response("signatur", { status: 400 });

  const event = JSON.parse(roh);
  const zeile = lizenzAus(event);
  if (!zeile) {
    // Kein bezahlter Kauf mit Konto-ID: quittieren, damit Stripe nicht erneut sendet
    if (event?.type?.startsWith("checkout.session.")) console.warn("Kauf ohne Lizenz-Zuordnung", event.data?.object?.id);
    return new Response("ok");
  }
  const { error } = await admin.from("lizenzen").upsert(zeile, { onConflict: "user_id", ignoreDuplicates: true });
  if (error) {
    console.error("Lizenz nicht gespeichert", zeile.stripe_session, error.message);
    return new Response("fehler", { status: 500 }); // Stripe versucht es später noch mal
  }
  return new Response("ok");
});
