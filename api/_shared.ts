import { createHmac } from "node:crypto";
import { isIP } from "node:net";

export type Lang = "id" | "en" | "lampung";
export type Body = Record<string, unknown>;
export function validText(value: unknown, max: number): value is string {
  return typeof value === "string" && !!value.trim() && [...value].length <= max;
}

const errors = {
  400: ["BAD_REQUEST", "Periksa isi permintaan."],
  405: ["METHOD_NOT_ALLOWED", "Gunakan metode POST."],
  429: ["RATE_LIMITED", "Terlalu banyak permintaan. Coba lagi dalam beberapa menit."],
  502: ["UPSTREAM_ERROR", "Gemini tidak tersedia. Coba lagi nanti."],
  500: ["INTERNAL_ERROR", "Terjadi kesalahan di server."],
};
function fail(status: keyof typeof errors) {
  const [code, message] = errors[status];
  return Response.json({ error: { code, message } }, {
    status, headers: status === 405 ? { Allow: "POST" } : {},
  });
}
function env(name: string) {
  const value = process.env[name]?.trim();
  if (!value) throw new Error(name);
  return value;
}

async function database(path: string, hash?: string) {
  const key = env(hash ? "SUPABASE_SERVICE_ROLE_KEY" : "SUPABASE_ANON_KEY");
  const res = await fetch(new URL("/rest/v1/" + path, env("SUPABASE_URL")), {
    method: hash ? "POST" : "GET",
    headers: { apikey: key, Authorization: "Bearer " + key, "Content-Type": "application/json" },
    body: hash ? JSON.stringify({ p_hash: hash }) : undefined,
    signal: AbortSignal.timeout(5000),
  });
  if (!res.ok) throw new Error("Supabase");
  return res.json();
}

export async function facts(): Promise<string[]> {
  const [projects, skills] = await Promise.all([
    database("projects?select=title,year,summary,tags&needs_review=eq.false&order=year.desc.nullslast,created_at.desc"),
    database("skills?select=name,level,category&order=name"),
  ]);
  return [
    ...projects.map((p: any) => [p.title, p.year, p.summary, p.tags.join(", ")].filter(Boolean).join(" — ")),
    ...skills.map((s: any) => [s.name, s.level, s.category].filter(Boolean).join(" — ")),
  ];
}

class UpstreamError extends Error {}
export async function generate(instruction: string, data: Body, schema: Body): Promise<unknown> {
  const model = process.env.GEMINI_MODEL?.trim() || "gemini-3.1-flash-lite";
  const key = env("GEMINI_API_KEY");
  try {
    const res = await fetch("https://generativelanguage.googleapis.com/v1beta/models/" +
      encodeURIComponent(model) + ":generateContent", {
      method: "POST",
      headers: { "x-goog-api-key": key, "Content-Type": "application/json" },
      body: JSON.stringify({
        systemInstruction: { parts: [{ text: instruction }] },
        contents: [{ role: "user", parts: [{ text: JSON.stringify(data) }] }],
        generationConfig: { responseMimeType: "application/json", responseJsonSchema: schema },
      }),
      signal: AbortSignal.timeout(18000),
    });
    if (!res.ok) throw new UpstreamError();
    const candidate = (await res.json()).candidates[0];
    if (candidate.finishReason !== "STOP") throw new UpstreamError();
    return JSON.parse(candidate.content.parts.filter((p: any) => !p.thought).map((p: any) => p.text).join(""));
  } catch {
    throw new UpstreamError();
  }
}
export function invalidOutput(): never { throw new UpstreamError(); }

export function endpoint<T>(parse: (body: Body) => T | null, run: (input: T, lang: Lang) => Promise<Body>) {
  return async (request: Request) => {
    if (request.method !== "POST") return fail(405);
    try {
      const body = await request.json().catch(() => null);
      const lang = body?.lang;
      if (lang !== "id" && lang !== "en" && lang !== "lampung") return fail(400);
      const input = parse(body);
      if (input === null) return fail(400);

      const ip = request.headers.get("x-vercel-forwarded-for")?.trim();
      if (!ip || !isIP(ip)) return fail(500);
      const hash = createHmac("sha256", env("RATE_LIMIT_SALT")).update(ip).digest("hex");
      const allowed = await database("rpc/consume_request", hash);
      if (allowed !== true) return fail(allowed === false ? 429 : 500);
      return Response.json(await run(input, lang));
    } catch (error) {
      return fail(error instanceof UpstreamError ? 502 : 500);
    }
  };
}
