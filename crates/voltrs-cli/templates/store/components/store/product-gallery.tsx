import { useState } from "react";

import { cn } from "@/lib/utils";

/** Main image with thumbnails; the first image renders on the server, so there is no layout shift. */
export function ProductGallery({ images, title }: { images: string[]; title: string }) {
  const [active, setActive] = useState(0);
  if (images.length === 0) return <div className="aspect-[4/5] rounded-3xl bg-muted" />;
  return (
    <div className="space-y-3">
      <div className="aspect-[4/5] overflow-hidden rounded-3xl bg-muted">
        <img src={images[active]} alt={title} className="size-full object-cover" />
      </div>
      {images.length > 1 && (
        <div className="flex gap-3">
          {images.map((image, index) => (
            <button
              key={image}
              type="button"
              onClick={() => setActive(index)}
              aria-label={`Image ${index + 1}`}
              className={cn("aspect-square w-20 overflow-hidden rounded-xl border-2 border-transparent", index === active && "border-primary")}
            >
              <img src={image} alt="" className="size-full object-cover" />
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
