import { v } from "convex/values";

import type { Doc } from "~/convex/_generated/dataModel";
import { query } from "~/convex/_generated/server";

export const getPost = query({
  args: {
    slug: v.string(),
  },
  handler: async (context, { slug }) => {
    const post: Doc<"dev_posts"> | null = await context.db
      .query("dev_posts")
      .withIndex("dev_post_by_slug", (q) => q.eq("slug", slug))
      .first();

    if (!post) {
      return post;
    }

    const authors: (Doc<"dev_authors"> | null)[] = await Promise.all(
      post.authors.map((authorId) => context.db.get("dev_authors", authorId)),
    );
    const postTags: Doc<"dev_post_tags">[] = await context.db
      .query("dev_post_tags")
      .withIndex("dev_postId", (q) => q.eq("postId", post._id))
      .collect();
    const tags: (Doc<"dev_tags"> | null)[] = await Promise.all(
      postTags.map((postTag) => context.db.get("dev_tags", postTag.tagId)),
    );

    return {
      ...post,
      authors,
      tags,
    };
  },
});

export const getPosts = query({
  args: { limit: v.number() },
  handler: async (context, { limit }) => {
    const posts: Doc<"dev_posts">[] = await context.db
      .query("dev_posts")
      .withIndex("dev_post_by_publishedAt", (q) => q.gt("publishedAt", null))
      .order("desc")
      .take(limit);

    return Promise.all(
      posts.map(async (post) => {
        const authors: (Doc<"dev_authors"> | null)[] = await Promise.all(
          post.authors.map((authorId) =>
            context.db.get("dev_authors", authorId),
          ),
        );
        const postTags: Doc<"dev_post_tags">[] = await context.db
          .query("dev_post_tags")
          .withIndex("dev_postId", (q) => q.eq("postId", post._id))
          .collect();
        const tags: (Doc<"dev_tags"> | null)[] = await Promise.all(
          postTags.map((postTag) => context.db.get("dev_tags", postTag.tagId)),
        );

        return {
          ...post,
          authors,
          tags,
        };
      }),
    );
  },
});
