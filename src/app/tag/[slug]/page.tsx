"use client";

import { useQuery } from "convex/react";
import { notFound, useParams } from "next/navigation";
import { type ReactNode } from "react";

import { Spinner } from "~/app/_components";
import { TagPosts } from "~/app/tag/[slug]/_components";
import { api } from "~/convex/_generated/api";

export default function TagPage(): ReactNode {
  const { slug } = useParams<{ slug: string }>();
  const tag = useQuery(api.tags.getTag, { slug });

  if (tag === undefined) {
    return <Spinner />;
  } else if (tag === null) {
    return notFound();
  }

  return (
    <>
      <h1>Tag: {tag.name}</h1>

      <TagPosts tagId={tag._id} />
    </>
  );
}
