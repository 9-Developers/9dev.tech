import { v } from "convex/values";

import { query } from "~/convex/_generated/server";

export const getTag = query({
  args: {
    slug: v.string(),
  },
  handler: async (context, { slug }) => {
    return await context.db
      .query("dev_tags")
      .withIndex("by_slug", (q) => q.eq("slug", slug))
      .first();
  },
});

export const getTags = query({
  args: {},
  handler: async (context) => {
    return await Promise.all(
      (
        await context.db
          .query("dev_tags")
          .withIndex("by_name")
          .order("asc")
          .collect()
      ).map(async (tag) => {
        const count: number = (
          await context.db
            .query("dev_post_tags")
            .withIndex("by_tag", (q) => q.eq("tagId", tag._id))
            .collect()
        ).length;

        return {
          ...tag,
          count,
        };
      }),
    );
  },
});
