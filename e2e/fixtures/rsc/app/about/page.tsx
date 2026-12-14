export async function generateMetadata() {
  return { title: "About from the server" };
}

import { ActionError } from "volt-rs/actions";

export default async function About() {
  const error = new ActionError({ message: "x", status: 409 });
  return (
    <>
      <h1 id="about">About {["a", "b"].join("+")}</h1>
      <p id="action-error">{`${error.name} ${error.status}`}</p>
    </>
  );
}
