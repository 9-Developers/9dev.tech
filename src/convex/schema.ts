import { defineSchema, defineTable } from "convex/server";
import { v } from "convex/values";

export default defineSchema({
  dev_authors: defineTable({
    about: v.string(),
    links: v.array(
      v.object({
        link: v.string(),
        linkId: v.id("dev_links"),
      }),
    ),
    name: v.string(),
    picture: v.string(),
    slug: v.string(),
  }).index("dev_author_by_slug", ["slug"]),
  dev_links: defineTable({
    icon: v.string(),
    name: v.string(),
  }),
  dev_posts: defineTable({
    authors: v.array(v.id("dev_authors")),
    body: v.string(),
    preview: v.string(),
    publishedAt: v.union(v.null(), v.number()),
    slug: v.string(),
    title: v.string(),
    updatedAt: v.union(v.null(), v.number()),
  })
    .index("dev_post_by_slug", ["slug"])
    .index("dev_post_by_publishedAt", ["publishedAt"]),
  dev_post_tags: defineTable({
    postId: v.id("dev_posts"),
    tagId: v.id("dev_tags"),
  })
    .index("dev_postId", ["postId"])
    .index("dev_tagId", ["tagId"]),
  dev_tags: defineTable({
    name: v.string(),
    slug: v.string(),
  }).index("dev_tag_by_slug", ["slug"]),
});
