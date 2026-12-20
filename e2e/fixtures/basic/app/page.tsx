import Link from "volt-rs/link";

// Never set by the tests: reads as `undefined` in the browser instead of throwing.
const banner = process.env.VOLT_PUBLIC_UNSET;

export default function Home() {
  return (
    <main>
      <h1>Home</h1>
      <p id="banner">{banner ?? "no banner"}</p>
      <Link href="/second">Second</Link>
    </main>
  );
}
