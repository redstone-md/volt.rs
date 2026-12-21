// Every published measurement, from docs/benchmarks.md. Add a release at the top on every release.

export type Metric = { id: string; label: string; unit: string; better: "higher" | "lower"; group: Group };
export type Group = "throughput" | "latency" | "memory" | "startup";
export type Release = { version: string; date: string; next: string | null; note?: string; values: Record<string, [number, number | null]> };

export const GROUPS: { id: Group; label: string }[] = [
  { id: "throughput", label: "Throughput" },
  { id: "latency", label: "Latency" },
  { id: "memory", label: "Memory" },
  { id: "startup", label: "Start and build" },
];

export const METRICS: Metric[] = [
  { id: "dyn", label: "Server-rendered page, 64 connections", unit: "req/s", better: "higher", group: "throughput" },
  { id: "dyn256", label: "Server-rendered page, 256 connections", unit: "req/s", better: "higher", group: "throughput" },
  { id: "stat", label: "Static page", unit: "req/s", better: "higher", group: "throughput" },
  { id: "p50", label: "Server-rendered p50", unit: "ms", better: "lower", group: "latency" },
  { id: "p99", label: "Server-rendered p99", unit: "ms", better: "lower", group: "latency" },
  { id: "p99_256", label: "p99 at 256 connections", unit: "ms", better: "lower", group: "latency" },
  { id: "sp50", label: "Static p50", unit: "ms", better: "lower", group: "latency" },
  { id: "idle", label: "Idle", unit: "MB", better: "lower", group: "memory" },
  { id: "load", label: "After 10 s at 64 connections", unit: "MB", better: "lower", group: "memory" },
  { id: "peak", label: "Peak at 256 connections", unit: "MB", better: "lower", group: "memory" },
  { id: "cool", label: "35 s after the load", unit: "MB", better: "lower", group: "memory" },
  { id: "start", label: "Start to first response", unit: "ms", better: "lower", group: "startup" },
  { id: "build", label: "Production build", unit: "s", better: "lower", group: "startup" },
];

export const RELEASES: Release[] = [
  {
    version: "0.0.7",
    date: "21 Dec 2026",
    next: "16.5.3",
    note: "Measured on another 4 vCPU machine with 8 GB of RAM, so compare the ratios with earlier releases rather than the absolute numbers.",
    values: { dyn: [1304, 328], dyn256: [1293, 396], stat: [38275, 1962], p50: [49, 196], p99: [62, 421], p99_256: [242, 4337], sp50: [1.6, 31], idle: [20, 95], load: [47, 276], peak: [56, 367], cool: [30, 154], start: [51, 494], build: [1.2, 5.7] },
  },
  {
    version: "0.0.6",
    date: "15 Dec 2026",
    next: "16.5.2",
    note: "Workers keep function source for Function.prototype.toString, which costs some dynamic throughput; function_source = false gives it back.",
    values: { dyn: [1189, 331], dyn256: [1178, 397], stat: [34755, 1877], p50: [53, 190], p99: [64, 397], p99_256: [255, 1992], sp50: [1.8, 32], idle: [19, 84], load: [45, 269], peak: [56, 318], cool: [30, 131], start: [59, 612], build: [1.3, 5.6] },
  },
  {
    version: "0.0.5",
    date: "14 Dec 2026",
    next: null,
    note: "Measured after the SSR leak fix, the elastic worker pool and bytecode loading, without a Next.js run.",
    values: { dyn: [1725, null], stat: [36658, null], p50: [37, null], p99: [44, null], idle: [16, null], load: [39, null], peak: [51, null], cool: [29, null], start: [70, null] },
  },
  {
    version: "0.0.1",
    date: "27 Nov 2026",
    next: "16.4.6",
    values: { dyn: [1977, 329], stat: [36352, 1711], p50: [32, 186], p99: [42, 450], sp50: [1.7, 34], idle: [19, 85], load: [49, 268], start: [73, 375], build: [1.1, 5.9] },
  },
];

/** The same binary under cgroup limits, from the 0.0.5 run. */
export const CONSTRAINED = [
  { memory: 64, cpu: "1 CPU", conns: 64, dyn: 491, p99: 151, stat: 16815, peak: 17, start: 90 },
  { memory: 32, cpu: "25 % of a CPU", conns: 32, dyn: 114, p99: 380, stat: 3875, peak: 13, start: 225 },
  { memory: 24, cpu: "10 % of a CPU", conns: 16, dyn: 44, p99: 496, stat: 1580, peak: 13, start: 501 },
];

export const DEPLOY = { volt: [["Server binary", 12], [".volt build output", 3.5]], next: [[".next build output", 29], ["node_modules", 464]] } as const;
