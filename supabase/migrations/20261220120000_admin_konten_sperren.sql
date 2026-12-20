-- /admin (Lukas 20.12.2026): Konten lesen und sperren, nur für Konten mit app_metadata.admin.
-- Angewendet am 20.12. per Supabase (admin_konten, dann admin_sperren).
drop function if exists public.admin_konten();
create function public.admin_konten()
returns table (id uuid, email text, name text, firma text, website text, angelegt timestamptz, letzter_login timestamptz, bestaetigt timestamptz, lizenz timestamptz, macs integer, gesperrt boolean, admin boolean)
language plpgsql security definer set search_path = '' as $$
begin
  if coalesce((auth.jwt() -> 'app_metadata' ->> 'admin')::boolean, false) is not true then
    raise exception 'kein_admin' using errcode = '42501';
  end if;
  return query select u.id, u.email::text, nullif(u.raw_user_meta_data ->> 'name',''), nullif(u.raw_user_meta_data ->> 'company',''), nullif(u.raw_user_meta_data ->> 'website',''),
    u.created_at, u.last_sign_in_at, u.email_confirmed_at, l.gekauft_am,
    (select count(*)::integer from public.lizenz_macs m where m.user_id = u.id),
    coalesce(u.banned_until > now(), false),
    coalesce((u.raw_app_meta_data ->> 'admin')::boolean, false)
  from auth.users u left join public.lizenzen l on l.user_id = u.id order by u.created_at desc;
end; $$;
revoke all on function public.admin_konten() from public, anon;
grant execute on function public.admin_konten() to authenticated;

-- Konto sperren oder entsperren: Sperre in auth.users, beim Sperren alle Sitzungen und Macs weg,
-- damit kein Refresh-Token mehr gilt. Die App fliegt beim nächsten Abgleich raus. Admins lassen sich nicht sperren.
create or replace function public.admin_sperren(konto uuid, sperren boolean)
returns void
language plpgsql security definer set search_path = '' as $$
begin
  if coalesce((auth.jwt() -> 'app_metadata' ->> 'admin')::boolean, false) is not true then
    raise exception 'kein_admin' using errcode = '42501';
  end if;
  if exists (select 1 from auth.users where id = konto and coalesce((raw_app_meta_data ->> 'admin')::boolean, false)) then
    raise exception 'admin_nicht_sperrbar' using errcode = '42501';
  end if;
  update auth.users set banned_until = case when sperren then 'infinity'::timestamptz else null end where id = konto;
  if sperren then
    delete from auth.sessions where user_id = konto;
    delete from auth.refresh_tokens where user_id = konto::text;
    delete from public.lizenz_macs where user_id = konto;
  end if;
end; $$;
revoke all on function public.admin_sperren(uuid, boolean) from public, anon;
grant execute on function public.admin_sperren(uuid, boolean) to authenticated;
