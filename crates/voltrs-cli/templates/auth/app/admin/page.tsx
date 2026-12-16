import type { PageProps } from "@volt/api";

export const metadata = { title: "Admin" };

export default function AdminPage({ data }: PageProps<"/admin">) {
  return (
    <div className="space-y-6">
      <section className="space-y-1">
        <h1 className="text-3xl font-bold tracking-tight">Accounts</h1>
        <p className="text-muted-foreground">Only admins get here: the loader runs the `admin` guard after `signed_in`.</p>
      </section>
      <table className="w-full text-left text-sm">
        <thead className="border-b text-muted-foreground">
          <tr>
            <th className="py-2 font-medium">Name</th>
            <th className="py-2 font-medium">Email</th>
            <th className="py-2 font-medium">Role</th>
          </tr>
        </thead>
        <tbody className="divide-y">
          {data.users.map((user) => (
            <tr key={user.id}>
              <td className="py-2">{user.name}</td>
              <td className="py-2">{user.email}</td>
              <td className="py-2">{user.admin ? "admin" : "member"}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
