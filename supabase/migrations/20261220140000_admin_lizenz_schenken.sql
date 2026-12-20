-- /admin (Lukas 20.12.2026): Lizenz schenken, z. B. für Tester, Presse, Freunde. Nur für Admins.
-- Eine geschenkte Lizenz ist eine Zeile in lizenzen ohne Stripe-Kauf (stripe_session null, betrag 0).
-- Zurücknehmen geht nur bei geschenkten Lizenzen, gekaufte bleiben unangetastet.
drop function if exists public.admin_konten();
create function public.admin_konten()
returns table (id uuid, email text, name text, firma text, website text, angelegt timestamptz, letzter_login timestamptz, bestaetigt timestamptz, lizenz timestamptz, macs integer, gesperrt boolean, admin boolean, geschenkt boolean)
language plpgsql security definer set search_path = '' as $$
begin
  if coalesce((auth.jwt() -> 'app_metadata' ->> 'admin')::boolean, false) is not true then
    raise exception 'kein_admin' using errcode = '42501';
  end if;
  return query select u.id, u.email::text, nullif(u.raw_user_meta_data ->> 'name',''), nullif(u.raw_user_meta_data ->> 'company',''), nullif(u.raw_user_meta_data ->> 'website',''),
    u.created_at, u.last_sign_in_at, u.email_confirmed_at, l.gekauft_am,
    (select count(*)::integer from public.lizenz_macs m where m.user_id = u.id),
    coalesce(u.banned_until > now(), false),
    coalesce((u.raw_app_meta_data ->> 'admin')::boolean, false),
    (l.user_id is not null and l.stripe_session is null)
  from auth.users u left join public.lizenzen l on l.user_id = u.id order by u.created_at desc;
end; $$;
revoke all on function public.admin_konten() from public, anon;
grant execute on function public.admin_konten() to authenticated;

create or replace function public.admin_lizenz(konto uuid, geben boolean)
returns void
language plpgsql security definer set search_path = '' as $$
begin
  if coalesce((auth.jwt() -> 'app_metadata' ->> 'admin')::boolean, false) is not true then
    raise exception 'kein_admin' using errcode = '42501';
  end if;
  if geben then
    insert into public.lizenzen (user_id, betrag) values (konto, 0) on conflict (user_id) do nothing;
  else
    delete from public.lizenzen where user_id = konto and stripe_session is null;
  end if;
end; $$;
revoke all on function public.admin_lizenz(uuid, boolean) from public, anon;
grant execute on function public.admin_lizenz(uuid, boolean) to authenticated;
