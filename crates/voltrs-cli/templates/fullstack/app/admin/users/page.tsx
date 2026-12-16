import { deleteUser, setUserRole, type PageProps } from "@volt/api";
import Form from "volt-rs/form";
import Link from "volt-rs/link";

import { PageHeader } from "@/components/app/page-header";
import { UserAvatar } from "@/components/app/user-avatar";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";

export const metadata = { title: "Users" };

const formatDate = (seconds: number) =>
  new Date(seconds * 1000).toLocaleDateString("en-US", { dateStyle: "medium", timeZone: "UTC" });

export default function UsersPage({ data }: PageProps<"/admin/users">) {
  const pageHref = (page: number) => `/admin/users?${new URLSearchParams({ q: data.query, page: String(page) })}`;
  return (
    <>
      <PageHeader title="Users" description={`${data.total} accounts`} />
      <form method="get" className="mb-4 flex max-w-sm gap-2">
        <Input name="q" defaultValue={data.query} placeholder="Search name or email" />
        <Button type="submit" variant="outline">
          Search
        </Button>
      </form>
      <div className="rounded-md border">
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>User</TableHead>
              <TableHead>Role</TableHead>
              <TableHead>Joined</TableHead>
              <TableHead className="text-right">Actions</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {data.users.map((user) => (
              <TableRow key={user.id}>
                <TableCell>
                  <div className="flex items-center gap-3">
                    <UserAvatar user={user} size="sm" />
                    <div>
                      <p className="font-medium">{user.name}</p>
                      <p className="text-xs text-muted-foreground">
                        {user.email}
                        {!user.emailVerified && " · unconfirmed"}
                      </p>
                    </div>
                  </div>
                </TableCell>
                <TableCell>
                  <Badge variant={user.role === "admin" ? "default" : "secondary"}>{user.role}</Badge>
                </TableCell>
                <TableCell className="text-muted-foreground">{formatDate(user.createdAt)}</TableCell>
                <TableCell>
                  {user.id !== data.viewer.id && (
                    <div className="flex justify-end gap-1">
                      <Form action={setUserRole}>
                        <input type="hidden" name="id" value={user.id} />
                        <input type="hidden" name="role" value={user.role === "admin" ? "member" : "admin"} />
                        <Button type="submit" variant="ghost" size="sm">
                          {user.role === "admin" ? "Make member" : "Make admin"}
                        </Button>
                      </Form>
                      <Form action={deleteUser}>
                        <input type="hidden" name="id" value={user.id} />
                        <Button type="submit" variant="ghost" size="sm" className="text-destructive">
                          Delete
                        </Button>
                      </Form>
                    </div>
                  )}
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </div>
      {data.pages > 1 && (
        <div className="mt-4 flex items-center justify-end gap-2 text-sm">
          <span className="text-muted-foreground">
            Page {data.page} of {data.pages}
          </span>
          {data.page > 1 && (
            <Button asChild variant="outline" size="sm">
              <Link href={pageHref(data.page - 1)}>Previous</Link>
            </Button>
          )}
          {data.page < data.pages && (
            <Button asChild variant="outline" size="sm">
              <Link href={pageHref(data.page + 1)}>Next</Link>
            </Button>
          )}
        </div>
      )}
    </>
  );
}
