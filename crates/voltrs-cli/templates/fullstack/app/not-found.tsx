import Link from "volt-rs/link";

import FuzzyText from "@/components/FuzzyText";
import { Button } from "@/components/ui/button";

export const metadata = { title: "Not found", robots: { index: false } };

export default function NotFound() {
  return (
    <div className="flex min-h-screen flex-col items-center justify-center gap-6 px-6 text-center">
      <div aria-hidden="true">
        <FuzzyText fontSize="clamp(4rem, 14vw, 10rem)" baseIntensity={0.15} hoverIntensity={0.4} color="#c4b5fd">
          404
        </FuzzyText>
      </div>
      <h1 className="text-xl font-medium">This page could not be found</h1>
      <Button asChild variant="outline">
        <Link href="/">Go home</Link>
      </Button>
    </div>
  );
}
