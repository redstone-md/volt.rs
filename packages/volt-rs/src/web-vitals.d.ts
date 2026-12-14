import type { Metric } from "web-vitals";

export type { Metric };

/** Calls `reportWebVitals` with each Core Web Vital of the page (`CLS`, `FCP`, `INP`, `LCP`, `TTFB`). */
export function useReportWebVitals(reportWebVitals: (metric: Metric) => void): void;
