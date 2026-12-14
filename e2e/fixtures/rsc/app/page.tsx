import { headers } from "next/headers";
import { Counter } from "./counter";

// Only the server holds this text: the page is a Server Component, so its code never reaches the browser.
const SECRET = "server-only-7f3a";

async function load() {
  await new Promise((resolve) => setTimeout(resolve, 5));
  return { start: 41 };
}

export default async function Home() {
  const { start } = await load();
  const agent = (await headers()).get("x-test") ?? "none";
  return (
    <>
      <h1 className="server-styled">Home</h1>
      <p id="secret">{SECRET.length}</p>
      <p id="header">header {agent}</p>
      <Counter start={start} />
    </>
  );
}
