import { z } from "zod";

export const bank_schema = z.object({
  id: z.number(),
  name: z.string(),
  owner_id: z.string(),
  created_at: z.string().transform((s) => new Date(s)),
});

export type Bank = z.infer<typeof bank_schema>;
