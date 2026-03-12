import { v } from "convex/values";

import type { Doc } from "~/convex/_generated/dataModel";
import { query } from "~/convex/_generated/server";

/**
 * Get author by slug.
 */
export const getAuthor = query({
  args: {
    slug: v.string(),
  },
  handler: async (context, { slug }) => {
    const author: Doc<"dev_authors"> | null = await context.db
      .query("dev_authors")
      .withIndex("by_slug", (q) => q.eq("slug", slug))
      .first();

    if (!author) {
      return author;
    }

    const dbLinks: Doc<"dev_author_links">[] = await context.db
      .query("dev_author_links")
      .withIndex("by_author", (q) => q.eq("authorId", author._id))
      .collect();
    const links = await Promise.all(
      dbLinks.map(async (link) => {
        const icon: Doc<"dev_icons"> | null = await context.db.get(
          "dev_icons",
          link.iconId,
        );
        const name: string = link.name
          ? `${icon!.name}: ${link.name}`
          : icon!.name;

        return {
          ...link,
          icon: icon!.icon,
          name,
        };
      }),
    );

    return {
      ...author,
      links,
    };
  },
});
