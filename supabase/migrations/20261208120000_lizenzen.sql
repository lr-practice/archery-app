-- Lizenzen für Archery 1.x (Sicherheitscheck 08.12., Befund B)
-- Gekauft wird über einen Stripe-Zahlungslink, die Funktion stripe-webhook trägt
-- die Lizenz ein. Die Funktion lizenz stellt pro Mac ein signiertes Token aus.
-- Nutzer sehen nur ihre eigenen Zeilen. Schreiben und Mac abmelden geht nur über
-- die Funktionen (service_role umgeht RLS).

create table public.lizenzen (
  user_id uuid primary key references auth.users (id) on delete cascade,
  art text not null default 'v1' check (art in ('v1')),
  stripe_session text unique,
  betrag integer,
  waehrung text,
  gekauft_am timestamptz not null default now()
);

create table public.lizenz_macs (
  user_id uuid not null references auth.users (id) on delete cascade,
  mac_id text not null check (length(mac_id) between 16 and 128),
  name text not null default '' check (length(name) <= 80),
  zuerst timestamptz not null default now(),
  zuletzt timestamptz not null default now(),
  primary key (user_id, mac_id)
);

alter table public.lizenzen enable row level security;
alter table public.lizenz_macs enable row level security;

create policy "eigene Lizenz lesen" on public.lizenzen
  for select to authenticated using ((select auth.uid()) = user_id);

create policy "eigene Macs lesen" on public.lizenz_macs
  for select to authenticated using ((select auth.uid()) = user_id);

-- Keine Schreib-Policy: Nutzer können sich weder Lizenz noch Mac selbst eintragen.
revoke insert, update, delete, truncate on public.lizenzen, public.lizenz_macs from anon, authenticated;
revoke all on public.lizenzen, public.lizenz_macs from anon;
