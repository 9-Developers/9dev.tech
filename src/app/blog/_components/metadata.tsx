import Link from "next/link";
import type { ReactNode } from "react";

import type { Doc } from "~/convex/_generated/dataModel";

export function Metadata({
  authors,
  publishedAt,
  tags,
  updatedAt,
}: Readonly<{
  authors: (Doc<"dev_authors"> | null)[];
  publishedAt: number | null;
  tags: (Doc<"dev_tags"> | null)[];
  updatedAt: number | null;
}>): ReactNode {
  const publishedLocaleString = !!publishedAt
    ? new Date(publishedAt).toLocaleString()
    : null;
  const updatedLocaleString = !!updatedAt
    ? new Date(updatedAt).toLocaleString()
    : null;

  return (
    <div className="metadata">
      <div>Authors:</div>

      <div>
        {authors.map((author, index) => [
          index > 0 && ", ",
          <Link key={author?._id} href={`/author/${author?.slug}`}>
            {author?.name}
          </Link>,
        ])}
      </div>

      {!!publishedLocaleString && (
        <>
          <div>Published at:</div>
          <div>{publishedLocaleString}</div>
        </>
      )}

      {!!updatedLocaleString &&
        updatedLocaleString !== publishedLocaleString && (
          <>
            <div>Updated at:</div>
            <div>{updatedLocaleString}</div>
          </>
        )}

      {tags.length > 0 && (
        <>
          <div>Tags:</div>
          <div>
            {tags.map((tag, index) => [
              index > 0 && ", ",
              <Link key={tag?._id} href={`/tag/${tag?.slug}`}>
                {tag?.name}
              </Link>,
            ])}
          </div>
        </>
      )}
    </div>
  );
}
