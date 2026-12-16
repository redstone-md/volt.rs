import type { ReactNode } from "react";

import Grainient from "@/components/Grainient";
import { Brand } from "@/components/site/brand";

/** Split screen of the sign-in pages: the form on the left, a slow gradient on the right. */
export function AuthShell({ children }: { children: ReactNode }) {
  return (
    <div className="grid min-h-screen lg:grid-cols-2">
      <div className="flex flex-col px-6 py-8 sm:px-12">
        <Brand />
        <div className="flex flex-1 items-center justify-center py-12">
          <div className="w-full max-w-sm">{children}</div>
        </div>
      </div>
      <aside className="relative hidden overflow-hidden border-l lg:block">
        <div className="absolute inset-0" data-motion="decorative">
          <Grainient colors={["#2e1065", "#7c3aed", "#c4b5fd"]} speed={0.25} grainAmount={0.08} />
        </div>
        <blockquote className="absolute inset-x-12 bottom-12 space-y-2 text-white">
          <p className="text-2xl font-medium tracking-tight text-balance">
            “We moved sign-in, sessions and the admin area to this starter and shipped the product in a week.”
          </p>
          <footer className="text-sm text-white/70">Replace this quote with your own customer.</footer>
        </blockquote>
      </aside>
    </div>
  );
}
