export type Plan = { id: "free" | "pro" | "business"; name: string; monthly: number; seats: number; blurb: string; perks: string[] };
export const PLANS: Plan[] = [
  { id: "free", name: "Free", monthly: 0, seats: 3, blurb: "For trying things out with a couple of teammates.", perks: ["3 seats", "Email and OAuth sign-in", "Community support"] },
  { id: "pro", name: "Pro", monthly: 19, seats: 10, blurb: "For small teams shipping every week.", perks: ["10 seats", "Roles and invitations", "Billing portal", "Email support"] },
  { id: "business", name: "Business", monthly: 49, seats: 50, blurb: "For organisations with many teams.", perks: ["50 seats", "Everything in Pro", "Priority support", "Custom contracts"] },
];
export const price = (p: Plan, yearly: boolean) => (yearly ? p.monthly * 10 : p.monthly);

export type Role = "owner" | "admin" | "member";
export type Member = { name: string; email: string; role: Role };
export type Team = { name: string; slug: string; plan: Plan["id"]; members: Member[]; invites: { email: string; role: Role }[] };

export const seedTeam = (): Team => ({
  name: "Acme Inc",
  slug: "acme-inc",
  plan: "free",
  members: [
    { name: "Ada King", email: "ada@example.com", role: "owner" },
    { name: "Bob Builder", email: "bob@example.com", role: "admin" },
  ],
  invites: [],
});
