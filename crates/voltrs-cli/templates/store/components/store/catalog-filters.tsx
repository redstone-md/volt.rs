import Form from "volt-rs/form";
import { usePathname, useSearchParams } from "volt-rs/navigation";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { NativeSelect } from "@/components/ui/native-select";

const sorts = [
  { value: "", label: "Newest" },
  { value: "price_asc", label: "Price: low to high" },
  { value: "price_desc", label: "Price: high to low" },
  { value: "title", label: "Name" },
];

/** Filters as a GET form: they live in the query string, so filtered pages can be shared and work without JavaScript. */
export function CatalogFilters({ brands }: { brands: string[] }) {
  const params = useSearchParams();
  const pathname = usePathname();
  const selected = new Set((params.get("brand") ?? "").split(",").filter(Boolean));
  return (
    <Form action={pathname} className="space-y-5 text-sm">
      {params.get("q") && <input type="hidden" name="q" value={params.get("q") ?? ""} />}
      <Label>
        Sort by
        <NativeSelect name="sort" defaultValue={params.get("sort") ?? ""}>
          {sorts.map((sort) => (
            <option key={sort.value} value={sort.value}>
              {sort.label}
            </option>
          ))}
        </NativeSelect>
      </Label>
      <fieldset className="space-y-2">
        <legend className="mb-2 font-medium">Price</legend>
        <div className="flex items-center gap-2">
          <Input name="min" type="number" min={0} step="1" placeholder="Min" defaultValue={params.get("min") ?? ""} />
          <span className="text-muted-foreground">–</span>
          <Input name="max" type="number" min={0} step="1" placeholder="Max" defaultValue={params.get("max") ?? ""} />
        </div>
      </fieldset>
      {brands.length > 0 && (
        <fieldset className="space-y-2">
          <legend className="mb-2 font-medium">Brand</legend>
          {/* Checked brands are joined into one `brand` parameter by the hidden input below. */}
          {brands.map((brand) => (
            <label key={brand} className="flex items-center gap-2 text-muted-foreground">
              <input type="checkbox" name="brand" value={brand} defaultChecked={selected.has(brand)} className="size-4 accent-primary" />
              {brand}
            </label>
          ))}
        </fieldset>
      )}
      <label className="flex items-center gap-2">
        <input type="checkbox" name="stock" value="1" defaultChecked={params.get("stock") === "1"} className="size-4 accent-primary" />
        In stock only
      </label>
      <Button type="submit" className="w-full">
        Apply
      </Button>
    </Form>
  );
}
