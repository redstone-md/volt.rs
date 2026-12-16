/** The blog template's Open Graph card, drawn with CSS at any width (the real one is 1200×630 from ImageResponse). */
export function OgCard({ eyebrow, title, footer, accent = "#facc15", from = "#0a0a0a", to = "#422006" }: { eyebrow: string; title: string; footer: string; accent?: string; from?: string; to?: string }) {
  return (
    <div className="@container aspect-[1200/630] w-full overflow-hidden rounded-lg shadow-xl" role="img" aria-label={`Share image: ${title}`}>
      <div
        className="flex h-full flex-col justify-between p-[6cqw] text-[#fafafa]"
        style={{ background: `linear-gradient(135deg, ${from} 0%, #1c1917 60%, ${to} 100%)` }}
      >
        <div className="text-[2.3cqw] tracking-[0.17cqw] uppercase" style={{ color: accent }}>{eyebrow}</div>
        <div className="text-[6cqw] leading-[1.1] font-bold">{title || "Untitled"}</div>
        <div className="text-[2.3cqw] text-[#a8a29e]">{footer}</div>
      </div>
    </div>
  );
}
