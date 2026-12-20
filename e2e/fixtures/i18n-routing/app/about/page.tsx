import type { PageProps } from "@volt/api";
import type { MetadataProps } from "volt-rs";
import { useLocale } from "volt-rs/navigation";

export function generateMetadata({ locale }: MetadataProps) {
  return { title: locale === "de" ? "Über uns" : "About" };
}

export default function About({ data }: PageProps<"/about">) {
  return (
    <main>
      <h1>{data.greeting}</h1>
      <p id="loader-locale">{data.locale}</p>
      <p id="locale">{useLocale()}</p>
    </main>
  );
}
