import { z } from "zod";

export async function ffetch<T, M = null>(
  url: string,
  opts: RequestInit,
  schema: z.ZodSchema<T>,
) {
  try {
    const res = await fetch(`http://127.0.0.1:8000${url}`, {
      ...opts,
    });
    const json = (await res.json()) as { data: T; meta: M };
    return schema.parse(json.data);
  } catch (err) {
    console.error(err);
    return null;
  }
}
