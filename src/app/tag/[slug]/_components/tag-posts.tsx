"use client";

import { usePaginatedQuery } from "convex/react";
import { type ReactNode } from "react";

import { PAGE_SIZE, Posts, Spinner } from "~/app/_components";
import { api } from "~/convex/_generated/api";
import { type Id } from "~/convex/_generated/dataModel";

export function TagPosts({
  tagId,
}: Readonly<{ tagId: Id<"dev_tags"> }>): ReactNode {
  const { isLoading, loadMore, results, status } = usePaginatedQuery(
    api.posts.getPostsByTag,
    { tagId },
    { initialNumItems: PAGE_SIZE },
  );

  if (isLoading) {
    return <Spinner />;
  } else if (!results || results.length === 0) {
    return <p>Nothing here...</p>;
  }

  return (
    <>
      <Posts loadMore={loadMore} posts={results} status={status} />
    </>
  );
}
