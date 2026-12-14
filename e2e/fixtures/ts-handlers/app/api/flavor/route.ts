import { cookies } from "next/headers";

export async function POST() {
  const jar = await cookies();
  const before = jar.get("flavor")?.value ?? null;
  jar.set("flavor", "mint", { httpOnly: true });
  return Response.json({ before, after: jar.get("flavor")?.value });
}
