import { type NextRequest, NextResponse } from "next/server";

// A fast first check at the edge of the app: without a session cookie there is no point rendering a
// protected page. The Rust guards in server/auth/guards.rs still verify the session on every request,
// and they are what protects the server actions, which middleware does not run for.
export function middleware(request: NextRequest) {
  if (request.cookies.get("session")) return NextResponse.next();
  const url = request.nextUrl.clone();
  url.searchParams.set("next", url.pathname);
  url.pathname = "/sign-in";
  return NextResponse.redirect(url);
}

export const config = {
  matcher: ["/dashboard/:path*", "/admin/:path*"],
};
