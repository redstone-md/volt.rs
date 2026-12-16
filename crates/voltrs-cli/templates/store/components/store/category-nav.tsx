import type { CategoryTree } from "@volt/api";
import Link from "volt-rs/link";

import { cn } from "@/lib/utils";

/** The category tree as nested links; the active branch is highlighted. */
export function CategoryNav({ tree, active }: { tree: CategoryTree[]; active?: string }) {
  return (
    <ul className="space-y-1 text-sm">
      <li>
        <Link href="/catalog" className={cn("block rounded-md px-2 py-1 hover:bg-muted", !active && "bg-muted font-medium")}>
          All products
        </Link>
      </li>
      {tree.map((node) => (
        <Branch key={node.category.id} node={node} active={active} depth={0} />
      ))}
    </ul>
  );
}

function Branch({ node, active, depth }: { node: CategoryTree; active?: string; depth: number }) {
  const selected = node.category.slug === active;
  return (
    <li>
      <Link
        href={`/catalog/${node.category.slug}`}
        className={cn("block rounded-md px-2 py-1 text-muted-foreground hover:bg-muted hover:text-foreground", selected && "bg-muted font-medium text-foreground")}
        style={{ paddingLeft: `${0.5 + depth * 0.75}rem` }}
      >
        {node.category.name}
      </Link>
      {node.children.length > 0 && (
        <ul className="space-y-1">
          {node.children.map((child) => (
            <Branch key={child.category.id} node={child} active={active} depth={depth + 1} />
          ))}
        </ul>
      )}
    </li>
  );
}
