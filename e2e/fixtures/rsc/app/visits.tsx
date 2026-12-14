"use client";
import { useState } from "react";

/** Keeps its count across navigations while the layout stays mounted. */
export default function Visits() {
  const [count, setCount] = useState(0);
  return (
    <button id="visits" onClick={() => setCount((c) => c + 1)}>
      visits {count}
    </button>
  );
}
