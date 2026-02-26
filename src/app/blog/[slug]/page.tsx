"use client";

import { useQuery } from "convex/react";
import { notFound, useParams } from "next/navigation";
import { type ReactNode } from "react";
import Markdown from "react-markdown";
import rehypeRaw from "rehype-raw";

import { Metadata } from "~/app/blog/_components";
import { Spinner } from "~/components";
import { api } from "~/convex/_generated/api";

export default function BlogPostPage(): ReactNode {
  const { slug } = useParams<{ slug: string }>();
  const post = useQuery(api.tasks.getPost, { slug });

  if (post === undefined) {
    return <Spinner />;
  } else if (post === null) {
    return notFound();
  }

  return (
    <>
      <h1>{post.title}</h1>

      <Markdown rehypePlugins={[rehypeRaw]}>{post.body}</Markdown>

      <Metadata
        authors={post.authors}
        publishedAt={post.publishedAt}
        tags={post.tags}
        updatedAt={post.updatedAt}
      />
    </>
  );
}
