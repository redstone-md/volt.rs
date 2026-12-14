"use client";
// The `children` a Server Component layout or template receives: the subtree its segment wraps, which the
// tree builds in the browser and in the server render (`[build] rsc = true`).
import { useContext } from "react";
import { OutletContext } from "./contexts.js";

export function Outlet() {
  return useContext(OutletContext);
}
