begin;
create schema if not exists afk_private;
create table afk_private.party (
  id boolean primary key default true check (id),
  verifier text not null,
  revision bigint not null default 0,
  payload text
);
alter table afk_private.party enable row level security;
revoke all on afk_private.party from public, anon, authenticated;
insert into afk_private.party(verifier) values ('VERIFIER');
create function public.afk_sync(pairing text, known bigint, candidate text)
returns jsonb language plpgsql security definer set search_path = '' as $$
declare
  current_rev bigint;
  saved text;
begin
  select revision, payload into current_rev, saved from afk_private.party
    where verifier = encode(sha256(convert_to(pairing,'UTF8')), 'hex') for update;
  if not found then raise exception 'Pairing failed'; end if;
  if candidate is not null and known = current_rev then
    if length(candidate) > 4000000 then raise exception 'Save too large'; end if;
    update afk_private.party set payload = candidate, revision = revision + 1 where id;
    return jsonb_build_object('revision',current_rev+1,'ok',true);
  end if;
  return jsonb_build_object('revision',current_rev,'ok',false,
    'payload',case when current_rev <> known then saved end);
end;
$$;
revoke all on function public.afk_sync(text,bigint,text) from public;
grant execute on function public.afk_sync(text,bigint,text) to anon;
commit;
