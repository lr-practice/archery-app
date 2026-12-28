# Mails im Layout C „Karte“ (D&M, Lukas 20.12.): grau #ededed, Key-Visual oben, weiße Karte, Label in Mono.
import sys, os, re
KV = 'https://archery-visual.com/brand/mail/'
MONO = "font-family:'SF Mono',Menlo,Consolas,monospace;"
def schritt(nr, text):
    return (f'<tr><td width="36" valign="top" style="padding:14px 0;border-top:1px solid #dcdcdc;{MONO}font-size:11px;line-height:24px;letter-spacing:.08em;color:#6b6b6b;">{nr}</td>'
            f'<td style="padding:14px 0;border-top:1px solid #dcdcdc;font-size:16px;line-height:1.5;color:#141414;text-align:left;">{text}</td></tr>')
def lk(t):
    a = 'style="color:#141414;text-decoration:none;"'
    t = re.sub(r'(?<![/\w.@"])archery-visual\.com(?![/\w])', f'<a href="https://archery-visual.com" {a}>archery-visual.com</a>', t)
    for e in ('{{EMAIL}}', '{{ .NewEmail }}', '{{ .Email }}'):
        t = t.replace(e, f'<a href="mailto:{e}" {a}>{e}</a>')
    return t
def mail(title, pre, bild, label, head, text, code=False, schritte=None, knopf=None, url=None, link=False, note='', marke=True):
    bild = OVAL  # ein Header für alle Mails (Lukas 20.12. abends), ersetzt Ring, Collect, Cloud, Focus, Net und GIF
    text = lk(text); schritte = [lk(x) for x in schritte] if schritte else schritte
    z = [f'<tr><td align="left" style="padding:0 32px 14px;{MONO}font-size:11px;line-height:1.4;letter-spacing:.08em;text-transform:uppercase;color:#6b6b6b;">{label}</td></tr>',
         f'<tr><td align="left" style="padding:0 32px 20px;font-size:36px;line-height:1.05;font-weight:400;letter-spacing:-0.02em;color:#141414;">{head}</td></tr>',
         f'<tr><td align="left" style="padding:0 32px 28px;font-size:16px;line-height:1.5;color:#141414;">{text}</td></tr>']
    if code:
        z.append(f'<tr><td align="left" style="padding:0 32px 28px;"><span style="display:inline-block;padding:18px 22px;border:1px dashed #8c8c8c;border-radius:3px;{MONO}font-size:30px;line-height:1;letter-spacing:.2em;color:#141414;">{{{{ .Token }}}}</span></td></tr>')
    if schritte:
        z.append('<tr><td style="padding:0 32px 28px;"><table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0">'
                 + ''.join(schritt(f'0{i+1}', s) for i, s in enumerate(schritte)) + '</table></td></tr>')
    if knopf:
        z.append(f'<tr><td align="left" style="padding:0 32px {"16" if link else "32"}px;"><table role="presentation" cellpadding="0" cellspacing="0" border="0"><tr><td style="background:#141414;border-radius:3px;"><a href="{url}" style="display:inline-block;padding:18px 30px;font-size:16px;line-height:1;color:#ededed;text-decoration:none;">{knopf}</a></td></tr></table></td></tr>')
    if link:
        z.append(f'<tr><td align="left" style="padding:0 32px 28px;font-size:13px;line-height:1.5;color:#6b6b6b;word-break:break-all;">If the button doesn\'t work, open this link:<br><a href="{url}" style="color:#141414;">{url}</a></td></tr>')
    z.append(f'<tr><td align="left" style="padding:0 32px 40px;font-size:13px;line-height:1.5;color:#6b6b6b;">{note}</td></tr>')
    return f'''<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<meta name="color-scheme" content="light">
<title>{title}</title>
<meta name="format-detection" content="telephone=no,date=no,address=no,email=no,url=no">
<style>a[x-apple-data-detectors]{{color:inherit!important;text-decoration:none!important;font:inherit!important}}u+#body a{{color:inherit;text-decoration:none}}</style>
</head>
<body id="body" style="margin:0;padding:0;background:#ededed;">
<div style="display:none;max-height:0;overflow:hidden;">{pre}</div>
<table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0" style="background:#ededed;">
<tr><td align="center" style="padding:24px 16px 48px;">
<table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0" style="max-width:560px;font-family:-apple-system,BlinkMacSystemFont,'Helvetica Neue',Helvetica,Arial,sans-serif;color:#141414;">
{MARKE if marke else ''}<tr><td style="padding:0 0 8px;"><img src="{KV}{bild}" width="560" alt="" style="display:block;border:0;width:100%;max-width:560px;height:auto;"></td></tr>
<tr><td style="background:#ffffff;border-radius:3px;">
<table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0">
<tr><td style="height:36px;"></td></tr>
''' + '\n'.join(z) + '''
</table></td></tr>
<tr><td style="height:28px;"></td></tr>
<tr><td align="left" style="padding:20px 8px 0;border-top:1px solid #d4d4d4;font-size:12px;line-height:1.6;color:#8c8c8c;">Archery · Lukas Rudolph<br><a href="https://archery-visual.com" style="color:#8c8c8c;">archery-visual.com</a> · <a href="https://archery-visual.com/impressum.html" style="color:#8c8c8c;">Imprint</a> · <a href="https://archery-visual.com/privacy.html''' + '{PRIV}' + '''" style="color:#8c8c8c;">Privacy</a></td></tr>
</table>
</td></tr>
</table>
</body>
</html>
'''
IGN = "If you didn't ask for this, ignore this email. The code works once."
# Wortmarke über dem Header (Zugangsmail, Lukas 20.12.)
MARKE = '<tr><td align="left" style="padding:4px 0 18px;"><a href="https://archery-visual.com" style="text-decoration:none;"><img src="https://archery-visual.com/brand/archery-wordmark-mail@2x.png" width="98" height="26" alt="Archery" style="display:block;border:0;width:98px;height:26px;"></a></td></tr>\n'
# Header der Zugangsmail: RING (Video m1-ring) oder COLLECT (Section Collect der Startseite), Lukas 20.12.
COLLECT = 'mail-kv-collect.jpg'
OVAL = 'mail-kv-ring-oval.jpg'
NET, CLOUD, FOCUS, ANIM, RING = 'mail-kv-net.jpg', 'mail-kv-cloud.jpg', 'mail-kv-focus.jpg', 'mail-kv-anim.gif', 'mail-kv-ring.jpg'
SB = {
 'magic_link': mail('Your Archery sign-in code', 'Your code is {{ .Token }}.', NET, 'Sign in', 'Sign in to Archery', 'Enter this code in the Archery app or on archery-visual.com:', code=True, note=IGN),
 'confirmation': mail('Confirm your Archery account', 'Your code is {{ .Token }}.', CLOUD, 'Account', 'Welcome to Archery', 'Enter this code to confirm your email and finish creating your account:', code=True, note=IGN),
 'email_change': mail('Confirm your new email for Archery', 'Your code is {{ .Token }}.', CLOUD, 'Account', 'Confirm your new email', 'Your Archery account will use {{ .NewEmail }} from now on. Enter this code to confirm:', code=True, note=IGN),
 'reauthentication': mail('Your Archery confirmation code', 'Your code is {{ .Token }}.', NET, 'Account', "Confirm it's you", 'Enter this code in Archery to continue:', code=True, note=IGN),
 'invite': mail("You're invited to Archery", 'Your access to the Archery beta.', FOCUS, 'Public beta', "You're invited", 'You now have access to Archery, the visual library for creative research. Accept the invitation to set up your account:', knopf='Accept invitation', url='{{ .ConfirmationURL }}', note="If you weren't expecting this, ignore this email."),
 'recovery': mail('Sign in to Archery', 'Your code is {{ .Token }}.', NET, 'Sign in', 'Sign in to Archery', 'Archery works without a password. Enter this code to sign in:', code=True, note=IGN),
}
WEB = {
 'signup/mail.html': (mail('Confirm your Archery waitlist sign-up', "One click and you're on the Archery waitlist.", CLOUD, 'Waitlist', 'Confirm your email',
    'Someone, hopefully you, entered this address on archery-visual.com to get an invitation to the Archery beta{{NEWS}}. Please confirm:',
    knopf='Confirm email', url='{{CONFIRM_URL}}', link=True, note="If you didn't sign up, ignore this email. Your address will be deleted after 7 days."), '#early-access'),
 'signup/einladung-mail.tpl': (mail('Your Archery beta access', 'Your access to the Archery beta is ready.', RING, 'Public beta', "You're in",
    'Thanks for waiting. Your access to the Archery beta is ready. Three steps:',
    schritte=["Sign in on archery-visual.com with {{EMAIL}}. We'll send you a code, no password needed. Your account is set up on the way.",
              "Download the Mac app and the Chrome extension from your account page.",
              'Open Archery and sign in with the same address.'],
    knopf='Get started', url='{{URL}}',
    note='Questions or feedback? Just reply to this email.<br>You get this email because you signed up for Archery.'), '#early-access'),
 'entry/mail.html': (mail('Archery · We have your works', 'Thank you, we have your works.', FOCUS, 'Contribution', 'Thank you, {{NAME}}',
    'We have your works:<br><br>{{WERKE}}',
    note='Channels: {{KANAELE}}<br>Contributor terms, version {{VERSION}}: <a href="https://archery-visual.com/entry/terms/" style="color:#141414;">archery-visual.com/entry/terms</a>'), ''),
}
if __name__ == '__main__':
    sb, web = sys.argv[1], sys.argv[2]
    for k, h in SB.items(): open(f'{sb}/{k}.html', 'w').write(h.replace('{PRIV}', ''))
    for k, (h, p) in WEB.items(): open(f'{web}/{k}', 'w').write(h.replace('{PRIV}', p))
