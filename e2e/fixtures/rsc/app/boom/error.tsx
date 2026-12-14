"use client";

export default function BoomError({ reset }: { error: Error; reset: () => void }) {
  return <button id="boom-error" onClick={reset}>caught</button>;
}
