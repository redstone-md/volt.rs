import { connection } from "next/server";

export const revalidate = 3600;

export async function generateMetadata() {
  // Reading the request, even in metadata, keeps this otherwise cached page rendering per request.
  await connection();
  return { title: "Fresh" };
}

export default function FreshPage() {
  return <p id="nonce">{Math.random().toString(36).slice(2)}</p>;
}
