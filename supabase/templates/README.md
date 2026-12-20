# Mail-Vorlagen (Supabase Auth)

Alle Mails im Stil der Wartelisten-Mail der Website (`website/static/signup/mail.html`):
Wortmarke, 28 px Kopf, Code in Mono, Fuß mit Imprint und Privacy. Englisch, Absender Archery.
App und Website melden mit Code an, darum steht der Code im Mittelpunkt und es gibt keinen
Link-Knopf (nur die Einladung braucht ihn).

Ändern: `erzeugen.py` anpassen und ausführen, dann in Supabase eintragen:
Authentication › Emails › Templates, je Vorlage Betreff und Inhalt (HTML) einfügen.

| Vorlage in Supabase | Datei | Betreff |
|---|---|---|
| Magic Link | magic_link.html | Your Archery sign-in code |
| Confirm signup | confirmation.html | Confirm your Archery account |
| Change Email Address | email_change.html | Confirm your new email for Archery |
| Reauthentication | reauthentication.html | Your Archery confirmation code |
| Invite user | invite.html | You're invited to Archery |
| Reset Password | recovery.html | Sign in to Archery |
