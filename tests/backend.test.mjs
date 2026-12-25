import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { PGlite } from "@electric-sql/pglite";
import chat from "../api/chat.ts";
import pantun from "../api/pantun.ts";

test("migration, seed, grants and rolling quota", async () => {
  const db = new PGlite();
  try {
    await db.exec(`create role anon; create role authenticated; create role service_role bypassrls;
      create schema storage; create table storage.buckets(id text primary key,name text,public boolean);`);
    await db.exec(readFileSync("supabase/migrations/202612250001_portfolio.sql","utf8"));
    const seed = readFileSync("supabase/seed.sql","utf8");
    await db.exec(seed + seed);
    for (const role of ["anon","authenticated"]) {
      await db.exec("set role " + role);
      await db.exec(`select * from projects; select * from skills;
        insert into guestbook(name,message) values ('A','Hi');
        insert into contact_messages(name,email,message) values ('A','a@b.co','Hi');`);
      for (const sql of ["select * from guestbook","select * from contact_messages","delete from guestbook",
        "update projects set title='X'", "delete from skills","select * from rate_limits",
        "select consume_request(repeat('a',64))"]) await assert.rejects(db.exec(sql), /permission denied/);
      await db.exec("reset role");
    }
    await db.exec("set role service_role");
    const hit = async () => (await db.query("select consume_request(repeat('a',64)) ok")).rows[0].ok;
    for (let i=0;i<10;i++) assert.equal(await hit(),true);
    assert.equal(await hit(),false);
    await db.exec("update rate_limits set hits[1]=now()-interval '11 minutes'");
    assert.equal(await hit(),true);
    assert.equal(await hit(),false);
  } finally { await db.close(); }
});

test("handlers, validation, upstream errors and grounding", async t => {
  for (const name of ["GEMINI_API_KEY","SUPABASE_ANON_KEY","SUPABASE_SERVICE_ROLE_KEY","RATE_LIMIT_SALT"])
    process.env[name] = crypto.randomUUID();
  process.env.SUPABASE_URL = "https://db.invalid";
  let allowed = true, output = [0], hits = [];
  t.mock.method(globalThis,"fetch", async (url, options) => {
    const path = new URL(url).pathname;
    if (path.endsWith("consume_request")) {
      hits.push(JSON.parse(options.body).p_hash);
      return Response.json(allowed);
    }
    if (path.endsWith("projects")) return Response.json([]);
    if (path.endsWith("skills")) return Response.json([{name:"Rust"}]);
    return Response.json({candidates:[{finishReason:"STOP",content:{parts:[{text:JSON.stringify(output)}]}}]});
  });
  const call = (handler,data) => handler.fetch(new Request("https://example.org", {
    method:"POST",headers:{"x-vercel-forwarded-for":"192.0.2.1"},body:JSON.stringify(data),
  }));
  const q = {lang:"id",message:"Skill?"};
  assert.equal((await chat.fetch(new Request("https://example.org"))).status,405);
  for (const bad of [{lang:"xx"},{message:" "},{message:"x".repeat(501)},{history:[null]},
    {history:Array(11).fill({role:"user",content:"a"})}])
    assert.equal((await call(chat,{...q,...bad})).status,400);
  assert.equal((await call(pantun,{lang:"id",topic:"x".repeat(61)})).status,400);
  assert.equal(hits.length,0);
  assert.match((await (await call(chat,q)).json()).reply,/Rust/);
  output = [3];
  assert.equal((await call(chat,q)).status,502);
  output = ["a","b","c","d"];
  const p = {lang:"lampung",topic:"laut"};
  assert.deepEqual(await (await call(pantun,p)).json(),{pantun:output,needs_review:true});
  allowed = false;
  assert.equal((await call(chat,q)).status,429);
  assert.equal(new Set(hits).size,1);
  assert.match(hits[0],/^[a-f0-9]{64}$/);
});
