import { type ReactNode } from "react";

import { Preview } from "~/app/_components";
import type { Post } from "~/convex/posts";

export const PAGE_SIZE = 8;

export function Posts({
  loadMore,
  posts,
  status,
}: Readonly<{
  loadMore: (numItems: number) => void;
  posts: Post[];
  status: "CanLoadMore" | "LoadingFirstPage" | "LoadingMore" | "Exhausted";
}>): ReactNode {
  return (
    <>
      <div className="content-grid">
        {posts.map((post) => (
          <Preview
            key={post._id}
            authors={post.authors}
            preview={post.preview}
            publishedAt={post.publishedAt}
            slug={post.slug}
            tags={post.tags}
            title={post.title}
            updatedAt={post.updatedAt}
          />
        ))}
      </div>

      {"CanLoadMore" === status && (
        <button onClick={() => loadMore(PAGE_SIZE)}>Load More</button>
      )}
    </>
  );
}
