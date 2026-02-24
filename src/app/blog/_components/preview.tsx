import Link from "next/link";
import { type ReactNode } from "react";
import Markdown from "react-markdown";
import rehypeRaw from "rehype-raw";

import { Metadata } from "~/app/blog/_components";
import { type Doc } from "~/convex/_generated/dataModel";

export function Preview({
  authors,
  preview,
  publishedAt,
  slug,
  tags,
  title,
  updatedAt,
}: Readonly<{
  authors: (Doc<"dev_authors"> | null)[];
  preview: string;
  publishedAt: number | null;
  slug: string;
  tags: (Doc<"dev_tags"> | null)[];
  title: string;
  updatedAt: number | null;
}>): ReactNode {
  return (
    <div className="content-cell flex-col">
      <Link href={`/blog/${slug}`}>
        <h3>{title}</h3>
      </Link>

      <Markdown rehypePlugins={[rehypeRaw]}>{preview}</Markdown>

      <Metadata
        authors={authors}
        publishedAt={publishedAt}
        tags={tags}
        updatedAt={updatedAt}
      />
    </div>
  );
}
