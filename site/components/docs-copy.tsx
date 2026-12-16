"use client";

import { useEffect } from "react";

/** Adds a Copy button to every code block of the rendered guide, which arrives as HTML. */
export function CodeCopy({ page }: { page?: string }) {
  useEffect(() => {
    const blocks = [...document.querySelectorAll<HTMLPreElement>(".prose pre")];
    const added = blocks.map((pre) => {
      const button = document.createElement("button");
      button.type = "button";
      button.textContent = "Copy";
      button.className = "docs-copy";
      button.addEventListener("click", async () => {
        try {
          await navigator.clipboard.writeText((pre.querySelector("code") ?? pre).textContent ?? "");
          button.textContent = "Copied";
          setTimeout(() => (button.textContent = "Copy"), 1500);
        } catch {
          button.textContent = "Copy failed";
        }
      });
      pre.classList.add("docs-pre");
      pre.append(button);
      return button;
    });
    return () => added.forEach((b) => b.remove());
  }, [page]);
  return null;
}
