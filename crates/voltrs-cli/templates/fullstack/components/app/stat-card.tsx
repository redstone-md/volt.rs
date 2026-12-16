import type { LucideIcon } from "lucide-react";

import CountUp from "@/components/CountUp";
import { Card, CardContent } from "@/components/ui/card";

/** A number that counts up once it scrolls into view. */
export function StatCard({ label, value, icon: Icon, hint }: { label: string; value: number; icon: LucideIcon; hint?: string }) {
  return (
    <Card>
      <CardContent className="space-y-3">
        <div className="flex items-center justify-between text-sm text-muted-foreground">
          {label}
          <Icon className="size-4" />
        </div>
        <CountUp to={value} className="block text-3xl font-semibold tabular-nums" duration={1} />
        {hint && <p className="text-xs text-muted-foreground">{hint}</p>}
      </CardContent>
    </Card>
  );
}
