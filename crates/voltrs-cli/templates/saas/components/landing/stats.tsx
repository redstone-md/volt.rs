import CountUp from "@/components/CountUp";

const stats = [
  { value: 4, suffix: "", label: "databases supported" },
  { value: 3, suffix: "", label: "OAuth providers" },
  { value: 30, suffix: " MB", label: "server memory at idle" },
  { value: 0, suffix: "", label: "lines to write before launch" },
];

export function Stats() {
  return (
    <section className="mx-auto grid max-w-6xl grid-cols-2 gap-8 px-6 pb-24 md:grid-cols-4">
      {stats.map((stat) => (
        <div key={stat.label} className="text-center">
          <p className="text-4xl font-semibold tracking-tight tabular-nums">
            <CountUp to={stat.value} duration={1.2} />
            {stat.suffix}
          </p>
          <p className="mt-1 text-sm text-muted-foreground">{stat.label}</p>
        </div>
      ))}
    </section>
  );
}
