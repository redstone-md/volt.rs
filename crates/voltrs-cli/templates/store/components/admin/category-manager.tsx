import type { Category, CategoryTree } from "@volt/api";
import { deleteCategory, saveCategory } from "@volt/api";
import { Pencil, Trash2 } from "lucide-react";
import { useState } from "react";
import { useAction } from "volt-rs/actions";

import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { NativeSelect } from "@/components/ui/native-select";
import { Textarea } from "@/components/ui/textarea";

import { FormError } from "./form-error";

/** The category tree with an editor beside it. Deleting a category moves its children up a level. */
export function CategoryManager({ tree, categories }: { tree: CategoryTree[]; categories: Category[] }) {
  const [editing, setEditing] = useState<Category | null>(null);
  const save = useAction(saveCategory, { refresh: true });
  const remove = useAction(deleteCategory, { refresh: true });
  const submit = async (event: React.FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const form = new FormData(event.currentTarget);
    const text = (name: string) => String(form.get(name) ?? "") || null;
    const saved = await save
      .run({
        id: editing?.id ?? null,
        parentId: text("parentId"),
        name: String(form.get("name")),
        slug: text("slug"),
        description: text("description"),
        image: text("image"),
        position: Number(form.get("position") || 0),
      })
      .catch(() => null);
    if (saved) setEditing(null);
  };
  const row = (node: CategoryTree, depth: number): React.ReactNode => (
    <li key={node.category.id}>
      <div className="flex items-center gap-2 rounded-md py-1.5 pr-1 hover:bg-muted/50" style={{ paddingLeft: `${0.5 + depth * 1.25}rem` }}>
        <span className="font-medium">{node.category.name}</span>
        <span className="text-xs text-muted-foreground">/{node.category.slug}</span>
        <Button variant="ghost" size="icon" className="ml-auto size-7" onClick={() => setEditing(node.category)} aria-label={`Edit ${node.category.name}`}>
          <Pencil />
        </Button>
        <Button variant="ghost" size="icon" className="size-7 text-destructive" disabled={remove.pending} onClick={() => remove.run({ id: node.category.id }).catch(() => null)} aria-label={`Delete ${node.category.name}`}>
          <Trash2 />
        </Button>
      </div>
      {node.children.length > 0 && <ul>{node.children.map((child) => row(child, depth + 1))}</ul>}
    </li>
  );
  return (
    <div className="grid gap-6 lg:grid-cols-[1fr_360px]">
      <Card>
        <CardContent>
          <ul className="text-sm">{tree.map((node) => row(node, 0))}</ul>
          {tree.length === 0 && <p className="py-6 text-center text-sm text-muted-foreground">No categories yet.</p>}
        </CardContent>
      </Card>
      <Card className="h-fit">
        <CardHeader>
          <CardTitle>{editing ? `Edit ${editing.name}` : "New category"}</CardTitle>
        </CardHeader>
        <CardContent>
          <form key={editing?.id ?? "new"} onSubmit={submit} className="space-y-4">
            <Label>
              Name
              <Input name="name" defaultValue={editing?.name} required />
            </Label>
            <Label>
              Parent
              <NativeSelect name="parentId" defaultValue={editing?.parentId ?? ""}>
                <option value="">Top level</option>
                {categories.filter((c) => c.id !== editing?.id).map((c) => (
                  <option key={c.id} value={c.id}>
                    {c.name}
                  </option>
                ))}
              </NativeSelect>
            </Label>
            <div className="grid grid-cols-[1fr_5rem] gap-2">
              <Label>
                URL slug
                <Input name="slug" defaultValue={editing?.slug} placeholder="From the name" />
              </Label>
              <Label>
                Order
                <Input name="position" type="number" defaultValue={editing?.position ?? 0} />
              </Label>
            </div>
            <Label>
              Image URL
              <Input name="image" defaultValue={editing?.image ?? ""} />
            </Label>
            <Label>
              Description
              <Textarea name="description" defaultValue={editing?.description} rows={3} />
            </Label>
            <FormError error={save.error ?? remove.error} />
            <div className="flex gap-2">
              <Button type="submit" disabled={save.pending}>
                {editing ? "Save" : "Add category"}
              </Button>
              {editing && (
                <Button type="button" variant="ghost" onClick={() => setEditing(null)}>
                  Cancel
                </Button>
              )}
            </div>
          </form>
        </CardContent>
      </Card>
    </div>
  );
}
