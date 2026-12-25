create table public.projects (
  id text primary key,
  title text not null,
  summary text not null,
  tags text[] not null default '{}',
  image_path text,
  year integer,
  needs_review boolean not null default true,
  created_at timestamptz not null default now()
);
create table public.skills (
  id uuid primary key default gen_random_uuid(),
  name text unique not null,
  level text,
  category text
);
create table public.guestbook (
  id uuid primary key default gen_random_uuid(),
  name text not null check (length(trim(name)) between 1 and 100),
  message text not null check (length(trim(message)) between 1 and 1000),
  created_at timestamptz not null default now()
);
create table public.contact_messages (
  id uuid primary key default gen_random_uuid(),
  name text not null check (length(trim(name)) between 1 and 100),
  email text not null check (length(email) between 3 and 254 and email like '%_@_%'),
  message text not null check (length(trim(message)) between 1 and 5000),
  created_at timestamptz not null default now()
);
create table public.rate_limits (
  ip_hash text primary key check (ip_hash ~ '^[0-9a-f]{64}$'),
  window_start timestamptz not null default now(),
  count integer not null default 0 check (count between 0 and 10),
  hits timestamptz[] not null default '{}'
);
create index rate_limits_start on public.rate_limits(window_start);

alter table public.projects enable row level security;
alter table public.skills enable row level security;
alter table public.guestbook enable row level security;
alter table public.contact_messages enable row level security;
alter table public.rate_limits enable row level security;

revoke all on public.projects, public.skills, public.guestbook, public.contact_messages,
  public.rate_limits from public, anon, authenticated;
grant select on public.projects, public.skills to anon, authenticated;
grant insert (name, message) on public.guestbook to anon, authenticated;
grant insert (name, email, message) on public.contact_messages to anon, authenticated;
grant select, insert, update, delete on public.rate_limits to service_role;

create policy read_projects on public.projects for select to anon, authenticated using (true);
create policy read_skills on public.skills for select to anon, authenticated using (true);
create policy sign_book on public.guestbook for insert to anon, authenticated with check (true);
create policy send_contact on public.contact_messages for insert to anon, authenticated with check (true);

-- Row lock serializes requests from one address, even across different functions.
create function public.consume_request(p_hash text) returns boolean
language plpgsql security invoker set search_path = '' as $$
declare
  recent timestamptz[];
  t timestamptz;
begin
  if random() < 0.01 then
    delete from public.rate_limits where window_start < now() - interval '1 day';
  end if;
  insert into public.rate_limits(ip_hash) values (p_hash) on conflict do nothing;
  select hits into recent from public.rate_limits where ip_hash = p_hash for update;
  t := clock_timestamp();
  recent := array(select h from unnest(recent) h where h > t - interval '10 minutes' order by h);
  if cardinality(recent) >= 10 then return false; end if;
  recent := array_append(recent, t);
  update public.rate_limits set hits = recent, window_start = recent[1], count = cardinality(recent)
    where ip_hash = p_hash;
  return true;
end;
$$;
revoke all on function public.consume_request(text) from public, anon, authenticated;
grant execute on function public.consume_request(text) to service_role;

-- Public downloads via /object/public. No client upload policies.
insert into storage.buckets(id, name, public)
values ('portfolio-assets', 'portfolio-assets', true)
on conflict (id) do update set public = true;
