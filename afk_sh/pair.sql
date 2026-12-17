-- Add to an existing AFK.sh project. No changes to saved parties.
begin;
create table if not exists afk_private.mobile_ticket (
  id boolean primary key default true check (id),
  digest text not null,
  cipher text not null,
  expires timestamptz not null
);
alter table afk_private.mobile_ticket enable row level security;
revoke all on afk_private.mobile_ticket from public, anon, authenticated;

create or replace function public.afk_issue(pairing text, ticket_hash text, masked text)
returns boolean language plpgsql security definer set search_path = '' as $$
begin
  if ticket_hash !~ '^[0-9a-f]{64}$' or masked !~ '^[0-9a-f]{64}$'
     or not exists(select 1 from afk_private.party
       where verifier = encode(sha256(convert_to(pairing,'UTF8')), 'hex') and payload is not null)
  then raise exception 'Pairing failed'; end if;
  insert into afk_private.mobile_ticket(digest,cipher,expires)
    values(ticket_hash,masked,now()+interval '3 minutes')
    on conflict (id) do update set digest=excluded.digest,cipher=excluded.cipher,expires=excluded.expires;
  return true;
end;
$$;

create or replace function public.afk_redeem(ticket text)
returns text language sql security definer set search_path = '' as $$
  delete from afk_private.mobile_ticket
  where digest = encode(sha256(convert_to(ticket,'UTF8')), 'hex') and expires > now()
  returning cipher;
$$;
revoke all on function public.afk_issue(text,text,text), public.afk_redeem(text) from public;
grant execute on function public.afk_issue(text,text,text), public.afk_redeem(text) to anon;
commit;
