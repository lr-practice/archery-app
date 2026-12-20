# Supabase: Lizenz

Tabellen und Funktionen für die Lizenz von Archery 1.x. Nichts davon ist live,
bis Lukas Go gibt. Ablauf und Regeln: `functions/lizenz/logik.ts`, Tests in
`tests/unit/lizenz.test.mjs`, App-Seite in `app/src-tauri/src/lizenz.rs`.

## Einrichten (einmal, vor dem Kauf-Launch)

1. **Schlüssel erzeugen, auf deinem Mac** (der private Teil verlässt ihn nur Richtung Supabase):
   ```sh
   openssl genpkey -algorithm ed25519 -out ~/archery-lizenz.pem
   openssl pkey -in ~/archery-lizenz.pem -outform DER | base64          # privat → Supabase-Secret
   openssl pkey -in ~/archery-lizenz.pem -pubout -outform DER | tail -c 32 | base64   # öffentlich → in die App
   ```
   Die `.pem` wie den Updater-Key offline sichern, nie in ein Repo oder einen Archery-Ordner.
2. **Supabase-Dashboard → Edge Functions → Secrets:** `LIZENZ_SCHLUESSEL` = privater Wert.
   Nach dem Stripe-Webhook (Schritt 5) auch `STRIPE_WEBHOOK_SECRET` = `whsec_…`.
3. **Öffentlicher Wert** steht seit 08.12. in `app/src-tauri/src/lizenz.rs` bei `OEFFENTLICH`
   (der darf öffentlich sein).
4. **Tabellen** aus `migrations/20261208120000_lizenzen.sql` anwenden, **Funktionen**
   `lizenz` (mit JWT-Prüfung) und `stripe-webhook` (ohne, siehe `config.toml`) deployen.
5. **Stripe:** Zahlungslink für die Lizenz anlegen, die URL in `app/src/app.js` bei
   `KAUF_URL` eintragen. Webhook auf
   `https://azaslhrsoziwasehynoe.supabase.co/functions/v1/stripe-webhook` mit den Events
   `checkout.session.completed` und `checkout.session.async_payment_succeeded`.

## Regeln

- Pflicht ab 19.01.2027. Konten von davor testen bis 31.01., neuere 14 Tage.
- Ein Token gilt für einen Mac und höchstens 7 Tage (Lukas 20.12., vorher 30), die App erneuert es bei jedem Abgleich.
- Zwei Macs pro Lizenz. Beim dritten zeigt die App die Liste zum Entfernen.
  Support: Zeile in `lizenz_macs` löschen.
- Lizenz von Hand vergeben (z. B. Kauf ohne Konto-ID): Zeile in `lizenzen` mit der `user_id`.
