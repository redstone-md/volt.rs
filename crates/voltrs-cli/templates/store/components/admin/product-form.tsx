import type { Category, Product } from "@volt/api";
import { deleteProduct, saveProduct } from "@volt/api";
import { useState } from "react";
import { useAction } from "volt-rs/actions";
import { useRouter } from "volt-rs/navigation";

import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { NativeSelect } from "@/components/ui/native-select";
import { Textarea } from "@/components/ui/textarea";

import { FormError } from "./form-error";
import { VariantRows, fromDraft, toDraft, type VariantDraft } from "./variant-rows";

/** `name: value` lines to attributes and back, so specifications are edited as plain text. */
const parseAttributes = (text: string) =>
  text
    .split("\n")
    .map((line) => line.split(":"))
    .filter(([name, ...rest]) => name.trim() && rest.length > 0)
    .map(([name, ...rest]) => ({ name: name.trim(), value: rest.join(":").trim() }));

export function ProductForm({ product, categories }: { product: Product | null; categories: Category[] }) {
  const router = useRouter();
  const save = useAction(saveProduct);
  const remove = useAction(deleteProduct);
  const [variants, setVariants] = useState<VariantDraft[]>(
    product?.variants.map(toDraft) ?? [{ sku: "", title: "", price: "0.00", compareAtPrice: "" }],
  );
  const submit = async (event: React.FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const form = new FormData(event.currentTarget);
    const text = (name: string) => String(form.get(name) ?? "");
    const saved = await save
      .run({
        id: product?.id ?? null,
        title: text("title"),
        slug: text("slug") || null,
        description: text("description"),
        brand: text("brand"),
        categoryId: text("categoryId") || null,
        status: text("status"),
        images: text("images").split("\n"),
        attributes: parseAttributes(text("attributes")),
        variants: variants.map(fromDraft),
      })
      .catch(() => null);
    if (saved && !product) router.push(`/admin/products/${saved.id}`);
    else if (saved) router.refresh();
  };
  return (
    <form onSubmit={submit} className="grid gap-6 xl:grid-cols-[1fr_320px]">
      <div className="space-y-6">
        <Card>
          <CardHeader>
            <CardTitle>Details</CardTitle>
          </CardHeader>
          <CardContent className="grid gap-4 sm:grid-cols-2">
            <Label className="sm:col-span-2">
              Title
              <Input name="title" defaultValue={product?.title} required />
            </Label>
            <Label>
              Brand
              <Input name="brand" defaultValue={product?.brand} />
            </Label>
            <Label>
              URL slug
              <Input name="slug" defaultValue={product?.slug} placeholder="Generated from the title" />
            </Label>
            <Label className="sm:col-span-2">
              Description
              <Textarea name="description" defaultValue={product?.description} rows={5} />
            </Label>
          </CardContent>
        </Card>
        <Card>
          <CardHeader>
            <CardTitle>Variants and prices</CardTitle>
          </CardHeader>
          <CardContent>
            <VariantRows variants={variants} onChange={setVariants} />
          </CardContent>
        </Card>
        <Card>
          <CardHeader>
            <CardTitle>Media and specifications</CardTitle>
          </CardHeader>
          <CardContent className="grid gap-4 sm:grid-cols-2">
            <Label>
              Image URLs, one per line
              <Textarea name="images" defaultValue={product?.images.join("\n")} rows={4} />
            </Label>
            <Label>
              Specifications, one “name: value” per line
              <Textarea name="attributes" defaultValue={product?.attributes.map((a) => `${a.name}: ${a.value}`).join("\n")} rows={4} />
            </Label>
          </CardContent>
        </Card>
      </div>
      <div className="space-y-6">
        <Card>
          <CardContent className="space-y-4">
            <Label>
              Status
              <NativeSelect name="status" defaultValue={product?.status ?? "draft"}>
                <option value="draft">Draft</option>
                <option value="active">Active</option>
                <option value="archived">Archived</option>
              </NativeSelect>
            </Label>
            <Label>
              Category
              <NativeSelect name="categoryId" defaultValue={product?.categoryId ?? ""}>
                <option value="">None</option>
                {categories.map((category) => (
                  <option key={category.id} value={category.id}>
                    {category.name}
                  </option>
                ))}
              </NativeSelect>
            </Label>
            <FormError error={save.error ?? remove.error} />
            <Button type="submit" className="w-full" disabled={save.pending}>
              {save.pending ? "Saving…" : product ? "Save changes" : "Create product"}
            </Button>
            {product && (
              <Button type="button" variant="ghost" className="w-full text-destructive" disabled={remove.pending} onClick={() => remove.run({ id: product.id }).catch(() => null)}>
                Delete product
              </Button>
            )}
          </CardContent>
        </Card>
      </div>
    </form>
  );
}
