import type { PageProps } from "@volt/api";
import { useEffect, useState } from "react";

import { ApiKeys } from "@/components/admin/api-keys";
import { PageHeader } from "@/components/admin/page-header";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";

export const metadata = { title: "Data exchange" };

const endpoints = [
  ["PUT", "/api/exchange/v1/categories", "[{ externalId, parentExternalId, name, slug }]"],
  ["PUT", "/api/exchange/v1/products", "[{ externalId, categoryExternalId, title, brand, images, status, variants: [{ sku, price }] }]"],
  ["PUT", "/api/exchange/v1/warehouses", "[{ externalId, code, name, address, priority }]"],
  ["PUT", "/api/exchange/v1/stock", "[{ sku, warehouse, onHand }]"],
  ["PUT", "/api/exchange/v1/prices", "[{ sku, price, compareAtPrice }]"],
  ["GET", "/api/exchange/v1/orders?since=<unix>", "Orders changed since a time"],
];

export default function Exchange({ data }: PageProps<"/admin/exchange">) {
  // Read after hydration, so the server and the first client render agree.
  const [origin, setOrigin] = useState("https://your-store");
  useEffect(() => setOrigin(window.location.origin), []);
  return (
    <div className="space-y-6">
      <PageHeader title="Data exchange" description="Fill the catalog, prices and stock from an ERP, 1C, a supplier feed or a script." />
      <Card>
        <CardHeader>
          <CardTitle>API keys</CardTitle>
          <CardDescription>Send a key as `Authorization: Bearer vsk_…`, or as the password of HTTP basic auth.</CardDescription>
        </CardHeader>
        <CardContent>
          <ApiKeys keys={data.keys} />
        </CardContent>
      </Card>
      <div className="grid gap-6 xl:grid-cols-2">
        <Card>
          <CardHeader>
            <CardTitle>JSON API</CardTitle>
            <CardDescription>Upserts by external id or SKU, up to 1,000 records a request. Prices are in minor units.</CardDescription>
          </CardHeader>
          <CardContent className="space-y-2 text-sm">
            {endpoints.map(([method, path, body]) => (
              <div key={path} className="rounded-md border p-3">
                <p className="font-mono text-xs">
                  <span className="font-semibold">{method}</span> {path}
                </p>
                <p className="mt-1 font-mono text-xs text-muted-foreground">{body}</p>
              </div>
            ))}
          </CardContent>
        </Card>
        <Card>
          <CardHeader>
            <CardTitle>1C:Enterprise (CommerceML 2)</CardTitle>
            <CardDescription>Set this address in the 1C exchange settings, with any user name and an API key as the password.</CardDescription>
          </CardHeader>
          <CardContent className="space-y-3 text-sm">
            <code className="block rounded-md bg-muted px-3 py-2 font-mono text-xs">{origin}/api/exchange/1c</code>
            <p className="text-muted-foreground">
              import.xml creates groups and products, offers.xml sets warehouses, prices and stock per warehouse. Orders are sent back to 1C with
              type=sale&amp;mode=query.
            </p>
          </CardContent>
        </Card>
      </div>
    </div>
  );
}
