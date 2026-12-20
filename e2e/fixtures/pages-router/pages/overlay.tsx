import { useRouter } from "next/router";
import { useState } from "react";

// A tab kept in the query string by a shallow push, and an entry the page pushes itself on top of it, the way an
// overlay that Back closes does.
export default function Overlay() {
  const router = useRouter();
  const [open, setOpen] = useState(false);
  return (
    <main style={{ paddingTop: "200vh", minHeight: "400vh" }}>
      <button type="button" id="tab" onClick={() => router.push("/overlay?tab=2", undefined, { shallow: true, scroll: false })}>
        Tab {String(router.query.tab ?? "1")}
      </button>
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
