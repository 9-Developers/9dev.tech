"use client";

import { usePaginatedQuery } from "convex/react";
import { type ReactNode } from "react";

import { Preview } from "~/app/blog/_components";
import { Spinner } from "~/components";
import { api } from "~/convex/_generated/api";

const PAGE_SIZE = 8;

export default function BlogPage(): ReactNode {
  const { isLoading, loadMore, results, status } = usePaginatedQuery(
    api.posts.getPosts,
    {},
    { initialNumItems: PAGE_SIZE },
  );

  if (isLoading) {
    return <Spinner />;
  } else if (!results || results.length === 0) {
    return <p>Nothing here...</p>;
  }

  return (
    <>
      <h1>Blog posts</h1>

      <div className="content-grid">
        {results.map((post) => (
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
