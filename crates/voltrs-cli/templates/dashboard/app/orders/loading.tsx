/** Shown at once on client navigation while the Rust loader answers. */
export default function Loading() {
  return (
    <div className="space-y-3" aria-busy="true">
      <div className="h-8 w-40 animate-pulse rounded bg-muted" />
      {Array.from({ length: 6 }, (_, i) => (
        <div key={i} className="h-10 animate-pulse rounded bg-muted/60" />
      ))}
    </div>
  );
}
