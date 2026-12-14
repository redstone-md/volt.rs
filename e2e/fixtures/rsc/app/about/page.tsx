export async function generateMetadata() {
  return { title: "About from the server" };
}

export default async function About() {
  return <h1 id="about">About {["a", "b"].join("+")}</h1>;
}
