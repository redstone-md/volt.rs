import { likePost } from "@volt/api";
import { Heart } from "lucide-react";
import { useEffect, useState } from "react";

import { Button } from "@/components/ui/button";

/** Like counter for a prerendered post: the count is fetched after hydration, so the page stays static. */
export function LikeButton({ slug }: { slug: string }) {
  const [count, setCount] = useState<number | null>(null);
  const [pending, setPending] = useState(false);

  useEffect(() => {
    fetch(`/api/likes/${slug}`)
      .then((response) => response.json())
      .then((likes: { count: number }) => setCount(likes.count))
      .catch(() => setCount(null));
  }, [slug]);

  async function like() {
    setPending(true);
    try {
      setCount((await likePost({ slug })).count);
    } finally {
      setPending(false);
    }
  }

  return (
    <Button variant="outline" size="sm" onClick={like} disabled={pending}>
      <Heart /> {count ?? "…"}
    </Button>
  );
}
