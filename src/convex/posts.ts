import { paginationOptsValidator, type PaginationResult } from "convex/server";
import { v } from "convex/values";

import type { Doc } from "~/convex/_generated/dataModel";
import { type DatabaseReader, query } from "~/convex/_generated/server";

/**
 * Get blog post data (authors and tags).
 *
 * @param {DatabaseReader} db Convex database reader.
 * @param {Doc<"dev_posts">} post Blog post to get data for.
 * @returns Blog post with data.
 */
async function getPostData(
  db: Readonly<DatabaseReader>,
  post: Readonly<Doc<"dev_posts">>,
) {
  const authors: Doc<"dev_authors">[] = await Promise.all(
    post.authors.map((authorId) => db.get("dev_authors", authorId)),
  ).then((authors) => authors.filter((author) => !!author));
  const postTags: Doc<"dev_post_tags">[] = await db
    .query("dev_post_tags")
    .withIndex("by_post", (q) => q.eq("postId", post._id))
    .collect();
  const tags: Doc<"dev_tags">[] = await Promise.all(
    postTags.map((postTag) => db.get("dev_tags", postTag.tagId)),
  ).then((tags) => tags.filter((tag) => !!tag));

  return {
    ...post,
    authors,
    tags,
  };
}

/**
 * Get blog post by slug.
 */
export const getPost = query({
  args: {
    slug: v.string(),
  },
  handler: async (context, { slug }) => {
    const post: Doc<"dev_posts"> | null = await context.db
      .query("dev_posts")
      .withIndex("by_slug", (q) => q.eq("slug", slug))
      .first();

    if (!post?.isPublished) {
      return null;
    }

    return await getPostData(context.db, post);
  },
});

/*
 * Get blog posts.
 */
export const getPosts = query({
  args: {
    paginationOpts: paginationOptsValidator,
  },
  handler: async (context, { paginationOpts }) => {
    const results: PaginationResult<Doc<"dev_posts">> = await context.db
      .query("dev_posts")
      .withIndex("by_published", (q) => q.eq("isPublished", true))
      .order("desc")
      .paginate(paginationOpts);
    const page = await Promise.all(
      results.page.map((post) => getPostData(context.db, post)),
    );

    return {
      ...results,
      page,
    };
  },
});
