# Erzeugt die Supabase-Mailvorlagen im Stil der Wartelisten-Mail (signup/mail.html der Website)
import os
OUT = __import__('os').path.dirname(__file__) or '.'
FOOT = ('<tr><td style="border-top:1px solid #d6d4cd;padding:20px 0 0;font-size:12px;line-height:1.5;color:#8a8a8a;">'
        'Archery · Lukas Rudolph<br>'
        '<a href="https://archery-visual.com" style="color:#8a8a8a;">archery-visual.com</a> · '
        '<a href="https://archery-visual.com/impressum.html" style="color:#8a8a8a;">Imprint</a> · '
        '<a href="https://archery-visual.com/privacy.html" style="color:#8a8a8a;">Privacy</a></td></tr>')
def mail(title, pre, head, text, code=True, button=None, note=''):
    rows = [f'<tr><td style="font-size:28px;line-height:1.2;font-weight:400;letter-spacing:-0.01em;padding:0 0 20px;">{head}</td></tr>',
            f'<tr><td style="font-size:16px;line-height:1.5;padding:0 0 32px;">{text}</td></tr>']
    if code:
        rows.append('<tr><td style="padding:0 0 32px;"><span style="display:inline-block;font-family:\'SF Mono\',Menlo,Consolas,monospace;font-size:32px;line-height:1;letter-spacing:0.18em;color:#141414;">{{ .Token }}</span></td></tr>')
    if button:
        if code:
            rows.append('<tr><td style="font-size:13px;line-height:1.5;color:#5e5e5e;padding:0 0 12px;">In a browser, you can also use this button:</td></tr>')
        rows.append('<tr><td style="padding:0 0 32px;"><table role="presentation" cellpadding="0" cellspacing="0" border="0"><tr><td style="background:#141414;border-radius:3px;">'
                    f'<a href="{{{{ .ConfirmationURL }}}}" style="display:inline-block;padding:16px 28px;font-size:16px;line-height:1;color:#f4f3ef;text-decoration:none;">{button}</a></td></tr></table></td></tr>')
    rows.append(f'<tr><td style="font-size:13px;line-height:1.5;color:#5e5e5e;padding:0 0 56px;">{note}</td></tr>')
    return f'''<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<meta name="color-scheme" content="light">
<title>{title}</title>
</head>
<body style="margin:0;padding:0;background:#f4f3ef;">
<div style="display:none;max-height:0;overflow:hidden;">{pre}</div>
<table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0" style="background:#f4f3ef;">
<tr><td align="center" style="padding:48px 20px;">
<table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0" style="max-width:560px;font-family:-apple-system,BlinkMacSystemFont,'Helvetica Neue',Helvetica,Arial,sans-serif;color:#141414;">
<tr><td style="padding:0 0 56px;"><img src="https://archery-visual.com/brand/archery-wordmark-mail@2x.png" width="90" height="24" alt="Archery" style="display:block;border:0;width:90px;height:24px;"></td></tr>
''' + '\n'.join(rows) + '\n' + FOOT + '''
</table>
</td></tr>
</table>
</body>
</html>
'''
IGN = "If you didn't ask for this, ignore this email. The code works once."
T = {
 'magic_link': ('Your Archery sign-in code', 'Sign in to Archery', 'Your code is {{ .Token }}.', 'Sign in to Archery',
   'Enter this code in the Archery app or on archery-visual.com to sign in:', True, None, IGN),
 'confirmation': ('Confirm your Archery account', 'Confirm your account', 'Your code is {{ .Token }}.', 'Welcome to Archery',
   'Enter this code to confirm your email and finish creating your account:', True, None, IGN),
 'email_change': ('Confirm your new email for Archery', 'Confirm your new email', 'Your code is {{ .Token }}.', 'Confirm your new email',
   'Your Archery account will use {{ .NewEmail }} from now on. Enter this code to confirm:', True, None, IGN),
 'reauthentication': ('Your Archery confirmation code', 'Confirm it\'s you', 'Your code is {{ .Token }}.', 'Confirm it\'s you',
   'Enter this code in Archery to continue:', True, None, IGN),
 'invite': ('You\'re invited to Archery', 'You\'re invited to Archery', 'Your access to the Archery beta.', 'You\'re invited to Archery',
   'You now have access to Archery, the visual library for creative research. Accept the invitation to set up your account:', False, 'Accept invitation',
   "If you weren't expecting this, ignore this email."),
 'recovery': ('Sign in to Archery', 'Sign in to Archery', 'Your code is {{ .Token }}.', 'Sign in to Archery',
   'Archery works without a password. Enter this code to sign in:', True, None, IGN),
}
for k, (subj, title, pre, head, text, code, btn, note) in T.items():
    open(f'{OUT}/{k}.html', 'w').write(mail(subj, pre, head, text, code, btn, note))
    print(k, '|', subj)
