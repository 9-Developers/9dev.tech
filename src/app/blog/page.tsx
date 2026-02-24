"use client";

import { useQuery } from "convex/react";
import { type ReactNode, useState } from "react";

import { Preview } from "~/app/blog/_components";
import { Spinner } from "~/components";
import { api } from "~/convex/_generated/api";

const PAGE_SIZE = 8;

export default function BlogPage(): ReactNode {
  const [postCount, setPostCount] = useState(PAGE_SIZE);
  const posts = useQuery(api.tasks.getPosts, { limit: postCount });

  if (posts === undefined) {
    return <Spinner />;
  } else if (posts === null || posts.length === 0) {
    return <p>Nothing here...</p>;
  }

  return (
    <>
      <h1>Blog posts</h1>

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
        {posts.length === postCount && (
          <button onClick={() => setPostCount(postCount + PAGE_SIZE)}>
            Load More
          </button>
        )}
      </div>
    </>
  );
}
