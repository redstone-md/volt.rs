import { AsyncLocalStorage } from "node:async_hooks";
import { headers } from "next/headers";
import { after } from "next/server";

const storage = new AsyncLocalStorage<{ id: string }>();
const sleep = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

async function slow(ms: number) {
  await sleep(ms);
  try {
    await Promise.reject(new Error("checked"));
  } catch {
    // The store must survive a rejected await too.
  }
  return storage.getStore()?.id;
}

// Concurrent requests interleave on one worker: each must keep its own store and headers across awaits.
export async function GET(request: Request) {
  const url = new URL(request.url);
  const id = url.searchParams.get("id") ?? "";
  const store = await storage.run({ id }, async () => {
    const seen = await slow(Number(url.searchParams.get("delay") ?? 0));
    const header = (await headers()).get("x-trace");
    return { seen, header, then: await sleep(1).then(() => storage.getStore()?.id) };
  });
  // Runs once the response is sent, still in this request's context.
  after(async () => {
    await sleep(1);
    const header = (await headers()).get("x-trace");
    await fetch(new URL(`/api/after-log?id=${id}:${header}`, url.origin));
  });
  return Response.json({ id, ...store });
}
