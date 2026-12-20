"use client";
import { useState } from "react";

// An overlay that Back closes, built on an entry the page pushes itself.
export default function Overlay() {
  const [open, setOpen] = useState(false);
  return (
    <main style={{ paddingTop: "200vh", minHeight: "400vh" }}>
      <button
        type="button"
        id="open"
        onClick={() => {
          history.pushState({ overlay: true }, "", "#overlay");
          setOpen(true);
        }}
      >
        Open
      </button>
      {open && <p id="overlay">Overlay</p>}
    </main>
  );
}
