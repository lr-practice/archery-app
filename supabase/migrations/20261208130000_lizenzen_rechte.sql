-- Das Projekt vergibt für neue Tabellen keine Rechte von selbst.
-- Die Edge Functions (service_role) müssen lesen und schreiben, Nutzer nur ihre eigenen Zeilen lesen (RLS).
grant select, insert, update, delete on public.lizenzen, public.lizenz_macs to service_role;
grant select on public.lizenzen, public.lizenz_macs to authenticated;
