import type { DailyRevenue } from "@volt/api";

import { formatMoney } from "@/lib/format";

/** Revenue per day as an SVG bar chart: no chart library, renders the same on the server and the client. */
export function RevenueChart({ daily }: { daily: DailyRevenue[] }) {
  const max = Math.max(1, ...daily.map((d) => d.cents));
  const width = 600;
  const height = 160;
  const bar = width / daily.length;
  return (
    <svg viewBox={`0 0 ${width} ${height + 20}`} className="h-48 w-full" role="img" aria-label="Revenue per day">
      {daily.map((d, i) => {
        const h = (d.cents / max) * height;
        return (
          <g key={d.day}>
            <title>{`Day ${d.day}: ${formatMoney(d.cents)}`}</title>
            <rect x={i * bar + 2} y={height - h} width={bar - 4} height={h} rx={2} className="fill-primary" />
            {d.day % 5 === 0 && (
              <text x={i * bar + bar / 2} y={height + 16} textAnchor="middle" className="fill-muted-foreground text-[11px]">
                {d.day}
              </text>
            )}
          </g>
        );
      })}
    </svg>
  );
}
