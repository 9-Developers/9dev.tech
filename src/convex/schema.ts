import { defineSchema, defineTable } from "convex/server";
import { v } from "convex/values";

export default defineSchema({
  dev_authors: defineTable({
    about: v.string(),
    name: v.string(),
    picture: v.string(),
    slug: v.string(),
  }).index("by_slug", ["slug"]),
  dev_author_links: defineTable({
    authorId: v.id("dev_authors"),
    iconId: v.id("dev_icons"),
    href: v.optional(v.string()),
    name: v.optional(v.string()),
  }).index("by_author", ["authorId"]),
  dev_icons: defineTable({
    icon: v.string(),
    name: v.string(),
  }),
  dev_posts: defineTable({
    authors: v.array(v.id("dev_authors")),
    body: v.string(),
    isPublished: v.boolean(),
    preview: v.string(),
    publishedAt: v.optional(v.number()),
    slug: v.string(),
    title: v.string(),
    updatedAt: v.optional(v.number()),
  })
    .index("by_slug", ["slug"])
    .index("by_published", ["isPublished", "publishedAt"]),
  dev_post_tags: defineTable({
    postId: v.id("dev_posts"),
    tagId: v.id("dev_tags"),
  })
    .index("by_post", ["postId"])
    .index("by_tag", ["tagId"]),
  dev_tags: defineTable({
    name: v.string(),
    slug: v.string(),
  })
    .index("by_name", ["name"])
    .index("by_slug", ["slug"]),
});
