import CountUp from "@/components/CountUp";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";

/** A KPI tile. Numbers count up once when the tile scrolls into view; `format` turns the number into text. */
export function StatCard({ label, value, hint, prefix, suffix, decimals = 0 }: {
  label: string;
  value: number;
  hint?: string;
  prefix?: string;
  suffix?: string;
  decimals?: number;
}) {
  return (
    <Card className="gap-2">
      <CardHeader>
        <CardDescription>{label}</CardDescription>
        <CardTitle className="text-3xl tabular-nums">
          {prefix}
          <CountUp to={value} decimals={decimals} separator="," duration={1.2} />
          {suffix}
        </CardTitle>
      </CardHeader>
      {hint && <CardContent className="text-xs text-muted-foreground">{hint}</CardContent>}
    </Card>
  );
}
