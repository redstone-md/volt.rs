const NOT_FOUND = "VOLT_NOT_FOUND";
const ACCESS = "VOLT_ACCESS";
const REDIRECT = "VOLT_REDIRECT";

/** Segment file and route-module field of each access fallback status, as in Next.js. */
export const ACCESS_FIELDS = { 401: "unauthorized", 403: "forbidden", 404: "notFound" };

export function notFound() {
  const error = new Error(NOT_FOUND);
  error.digest = NOT_FOUND;
  throw error;
}

function denyAccess(status) {
  const error = new Error(`${ACCESS};${status}`);
  error.digest = `${ACCESS};${status}`;
  throw error;
}

/** Renders the nearest `forbidden` file with status 403. */
export function forbidden() {
  denyAccess(403);
}

/** Renders the nearest `unauthorized` file with status 401. */
export function unauthorized() {
  denyAccess(401);
}

export function redirect(location, type = "replace") {
  const error = new Error(REDIRECT);
  error.digest = `${REDIRECT};${type};${location};307`;
  throw error;
}

export function permanentRedirect(location, type = "replace") {
  const error = new Error(REDIRECT);
  error.digest = `${REDIRECT};${type};${location};308`;
  throw error;
}

export const isNotFound = (error) => error?.digest === NOT_FOUND;

/** The status of an error raised by `notFound()`, `forbidden()` or `unauthorized()`, else `null`. */
export function accessStatus(error) {
  if (isNotFound(error)) return 404;
  if (typeof error?.digest !== "string" || !error.digest.startsWith(`${ACCESS};`)) return null;
  const status = Number(error.digest.slice(ACCESS.length + 1));
  return ACCESS_FIELDS[status] ? status : null;
}

export function readRedirect(error) {
  if (typeof error?.digest !== "string" || !error.digest.startsWith(REDIRECT)) return null;
  const [, type, ...rest] = error.digest.split(";");
  const status = Number(rest.pop());
  return { location: rest.join(";"), type, status };
}

export class ActionError extends Error {
  constructor(error) {
    super(error?.message ?? "Action failed");
    this.name = "ActionError";
    this.status = error?.status ?? 500;
    this.fieldErrors = error?.fieldErrors;
  }
}
