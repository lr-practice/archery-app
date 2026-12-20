# Mail-Vorlagen (Supabase Auth)

Layout C „Karte“ (Design & Marketing, gewählt von Lukas 20.12.): grauer Grund #ededed, Key-Visual oben
(Bilder unter archery-visual.com/brand/mail/), weiße Karte, Label in Mono statt Wortmarke, Kopf 36 px,
Code im gestrichelten Rahmen, Fuß unter der Karte. Englisch, Absender Archery.
Vorlage und Bilder: 04-marketing/mail-layouts-2026-12-20/.
App und Website melden mit Code an, darum steht der Code im Mittelpunkt und es gibt keinen
Link-Knopf (nur die Einladung braucht ihn).

Ändern: `erzeugen.py` anpassen und ausführen (`python3 erzeugen.py <dieser Ordner> <archery-website>/website/static`,
schreibt auch die drei Website-Mails), dann in Supabase eintragen:
Authentication › Emails › Templates, je Vorlage Betreff und Inhalt (HTML) einfügen.

| Vorlage in Supabase | Datei | Betreff |
|---|---|---|
| Magic Link | magic_link.html | Your Archery sign-in code |
| Confirm signup | confirmation.html | Confirm your Archery account |
| Change Email Address | email_change.html | Confirm your new email for Archery |
| Reauthentication | reauthentication.html | Your Archery confirmation code |
| Invite user | invite.html | You're invited to Archery |
| Reset Password | recovery.html | Sign in to Archery |
