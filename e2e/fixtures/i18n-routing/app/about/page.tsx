import type { MetadataProps, PageProps } from "@volt/api";
import { useLocale } from "volt-rs/navigation";

export function generateMetadata({ locale }: MetadataProps<"/about">) {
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
