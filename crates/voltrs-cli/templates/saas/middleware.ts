import { type NextRequest, NextResponse } from "next/server";

// A fast first check: without a session cookie there is no point rendering a protected page. The Rust guards
// in server/auth/presentation/guards.rs still verify the session on every loader and action.
export function middleware(request: NextRequest) {
  if (request.cookies.get("session")) return NextResponse.next();
  // The query is kept so links such as /invite?token=… still work after signing in.
  const url = new URL("/sign-in", request.url);
  url.searchParams.set("next", request.nextUrl.pathname + request.nextUrl.search);
  return NextResponse.redirect(url);
}

export const config = {
  matcher: ["/dashboard/:path*", "/settings/:path*", "/admin/:path*", "/teams/:path*", "/invite"],
};
