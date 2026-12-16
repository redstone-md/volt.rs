import { type NextRequest, NextResponse } from "next/server";

// A fast first check: without a session cookie there is no point rendering a protected page. The Rust guards
// in server/auth/presentation/guards.rs still verify the session on every loader and action.
export function middleware(request: NextRequest) {
  if (request.cookies.get("session")) return NextResponse.next();
  const url = request.nextUrl.clone();
  url.searchParams.set("next", url.pathname);
  url.pathname = "/sign-in";
  return NextResponse.redirect(url);
}

export const config = {
  matcher: ["/dashboard/:path*", "/settings/:path*", "/admin/:path*"],
};
