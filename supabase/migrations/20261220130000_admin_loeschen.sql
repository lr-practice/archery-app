-- Konto löschen (Lukas 20.12.): nur Admins, keine Admin-Konten, keine Konten mit gekaufter Lizenz
-- (der Kauf soll nachvollziehbar bleiben). Sitzungen, Identitäten und Macs gehen mit (Cascade). Angewendet am 20.12.
create or replace function public.admin_loeschen(konto uuid)
returns void
language plpgsql security definer set search_path = '' as $$
begin
  if coalesce((auth.jwt() -> 'app_metadata' ->> 'admin')::boolean, false) is not true then
    raise exception 'kein_admin' using errcode = '42501';
  end if;
  if exists (select 1 from auth.users where id = konto and coalesce((raw_app_meta_data ->> 'admin')::boolean, false)) then
    raise exception 'admin_nicht_loeschbar' using errcode = '42501';
  end if;
  if exists (select 1 from public.lizenzen where user_id = konto) then
    raise exception 'lizenz_vorhanden' using errcode = '42501';
  end if;
  delete from auth.users where id = konto;
end; $$;
revoke all on function public.admin_loeschen(uuid) from public, anon;
grant execute on function public.admin_loeschen(uuid) to authenticated;
