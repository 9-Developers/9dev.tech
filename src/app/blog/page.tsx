"use client";

import { usePaginatedQuery } from "convex/react";
import { type ReactNode } from "react";

import { PAGE_SIZE, Posts, Spinner } from "~/app/_components";
import { api } from "~/convex/_generated/api";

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

      <Posts loadMore={loadMore} posts={results} status={status} />
    </>
  );
}
