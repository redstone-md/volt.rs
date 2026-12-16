import type { DayRevenue } from "@volt/api";

import { formatMoney } from "@/lib/money";

/** Revenue per day as SVG bars: no chart library, the same markup on the server and the client. */
export function RevenueChart({ days, currency }: { days: DayRevenue[]; currency: string }) {
  const max = Math.max(1, ...days.map((d) => d.revenue.minor));
  const width = 600;
  const height = 160;
  const bar = width / Math.max(1, days.length);
  const date = (unix: number) => new Date(unix * 1000).toLocaleDateString("en-US", { month: "short", day: "numeric", timeZone: "UTC" });
  return (
    <svg viewBox={`0 0 ${width} ${height + 20}`} className="h-52 w-full" role="img" aria-label="Revenue per day, last 30 days">
      <line x1={0} x2={width} y1={height} y2={height} className="stroke-border" />
      {days.map((d, i) => {
        const h = (d.revenue.minor / max) * (height - 8);
        return (
          <g key={d.day}>
            <title>{`${date(d.day)}: ${formatMoney(d.revenue, currency)}, ${d.orders} orders`}</title>
            <rect x={i * bar + 2} y={height - h} width={bar - 4} height={Math.max(h, 0)} rx={3} className="fill-primary" />
            {i % 7 === 0 && (
              <text x={i * bar + bar / 2} y={height + 16} textAnchor="middle" className="fill-muted-foreground text-[11px]">
                {date(d.day)}
              </text>
            )}
          </g>
        );
      })}
    </svg>
  );
}
