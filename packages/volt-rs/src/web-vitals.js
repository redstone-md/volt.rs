"use client";
import { useEffect, useRef } from "react";
import { onCLS, onFCP, onINP, onLCP, onTTFB } from "web-vitals";

// `web-vitals` listeners cannot be removed, so one set is registered per page load and fans out.
const callbacks = new Set();
let listening = false;

function listen() {
  if (listening) return;
  listening = true;
  const report = (metric) => {
    for (const callback of callbacks) callback(metric);
  };
  for (const subscribe of [onCLS, onFCP, onINP, onLCP, onTTFB]) subscribe(report);
}

/** Calls `reportWebVitals` with each Core Web Vital of the page (`CLS`, `FCP`, `INP`, `LCP`, `TTFB`). */
export function useReportWebVitals(reportWebVitals) {
  const latest = useRef(reportWebVitals);
  latest.current = reportWebVitals;
  useEffect(() => {
    const callback = (metric) => latest.current(metric);
    callbacks.add(callback);
    listen();
    return () => callbacks.delete(callback);
  }, []);
}
