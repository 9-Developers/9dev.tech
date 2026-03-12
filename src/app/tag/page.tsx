"use client";

import { useQuery } from "convex/react";
import { type ReactNode } from "react";

import { Spinner } from "~/app/_components";
import { WordCloud } from "~/app/tag/_components";
import { api } from "~/convex/_generated/api";

export default function TagsPage(): ReactNode {
  const tags = useQuery(api.tags.getTags, {});

  if (tags === undefined) {
    return <Spinner />;
  }

  return (
    <>
      <h1>Tags</h1>

      <WordCloud tags={tags} />
    </>
  );
}
