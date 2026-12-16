import type { ButtonHTMLAttributes, InputHTMLAttributes, ReactNode } from "react";

// shadcn/ui look-alikes for the demos, in the two looks the templates use:
// light (default, web, blog, auth, dashboard) and the violet dark theme (fullstack, saas, store).

type Tone = "light" | "dark";

export function Card({ tone = "light", className = "", children }: { tone?: Tone; className?: string; children: ReactNode }) {
  const look = tone === "light" ? "border-zinc-200 bg-white shadow-sm" : "border-white/10 bg-white/[.03]";
  return <div className={`rounded-xl border ${look} ${className}`}>{children}</div>;
}

export function Button({ tone = "light", variant = "primary", className = "", ...props }: ButtonHTMLAttributes<HTMLButtonElement> & { tone?: Tone; variant?: "primary" | "outline" | "ghost" | "danger" }) {
  const looks: Record<Tone, Record<string, string>> = {
    light: {
      primary: "bg-zinc-900 text-white hover:bg-zinc-800",
      outline: "border border-zinc-200 bg-white hover:bg-zinc-50",
      ghost: "hover:bg-zinc-100",
      danger: "text-red-600 hover:bg-red-50",
    },
    dark: {
      primary: "bg-violet-500 text-white hover:bg-violet-400",
      outline: "border border-white/15 hover:bg-white/5",
      ghost: "text-zinc-300 hover:bg-white/5",
      danger: "text-red-400 hover:bg-red-500/10",
    },
  };
  return (
    <button
      type="button"
      className={`inline-flex h-9 items-center justify-center gap-2 rounded-md px-4 text-sm font-medium whitespace-nowrap transition disabled:pointer-events-none disabled:opacity-50 ${looks[tone][variant]} ${className}`}
      {...props}
    />
  );
}

export function Input({ tone = "light", className = "", ...props }: InputHTMLAttributes<HTMLInputElement> & { tone?: Tone }) {
  const look = tone === "light" ? "border-zinc-200 bg-white focus:ring-zinc-400" : "border-white/15 bg-white/[.04] text-white placeholder:text-zinc-500 focus:ring-violet-400";
  return <input className={`h-9 w-full rounded-md border px-3 text-sm outline-none focus:ring-2 ${look} ${className}`} {...props} />;
}

export function Label({ children, htmlFor }: { children: ReactNode; htmlFor?: string }) {
  return <label htmlFor={htmlFor} className="mb-1.5 block text-sm font-medium">{children}</label>;
}

const BADGE: Record<string, string> = {
  pending: "bg-amber-100 text-amber-800",
  paid: "bg-emerald-100 text-emerald-800",
  shipped: "bg-sky-100 text-sky-800",
  refunded: "bg-zinc-100 text-zinc-600",
  violet: "bg-violet-500/15 text-violet-300",
  amber: "bg-amber-400/15 text-amber-300",
  green: "bg-emerald-400/15 text-emerald-300",
  gray: "bg-white/10 text-zinc-300",
};

export function Badge({ color, children }: { color: keyof typeof BADGE | string; children: ReactNode }) {
  return <span className={`inline-flex items-center rounded-full px-2 py-0.5 text-xs font-medium ${BADGE[color] ?? BADGE.gray}`}>{children}</span>;
}

/** A logo mark in the shape the dark templates use. */
export function Mark({ name }: { name: string }) {
  return (
    <span className="flex items-center gap-2 font-semibold">
      <span className="grid size-6 place-items-center rounded-md bg-violet-500 text-[11px] text-white">✦</span>
      {name}
    </span>
  );
}

export const money = (cents: number) => `$${(cents / 100).toLocaleString("en-US", { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;
