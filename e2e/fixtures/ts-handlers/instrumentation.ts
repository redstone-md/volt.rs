const state = globalThis as typeof globalThis & { registered?: boolean };

export async function register() {
  await Promise.resolve();
  state.registered = true;
}

/** Sends each report to a Rust endpoint, which every render worker shares. */
export async function onRequestError(
  error: unknown,
  request: { path: string; method: string; headers: Record<string, string | string[]> },
  context: { routePath: string; routeType: string },
) {
  const message = error instanceof Error ? error.message : String(error);
  const report = { message, path: request.path, method: request.method, ...context, registered: state.registered };
  await fetch(`http://${request.headers.host}/api/reported`, { method: "POST", body: JSON.stringify(report) });
}
