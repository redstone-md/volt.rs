import type { PageProps } from "@volt/api";

export default function WhoAmIPage({ data }: PageProps<"/whoami">) {
  return (
    <main>
      <h1 id="who">{data.user ?? "anonymous"}</h1>
      <p id="who-query">{data.query ?? "none"}</p>
    </main>
  );
}
