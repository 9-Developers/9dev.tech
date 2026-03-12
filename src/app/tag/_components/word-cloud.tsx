import { type FunctionReturnType } from "convex/server";
import Link from "next/link";
import { type ReactNode } from "react";

import { type api } from "~/convex/_generated/api";

/**
 * Get font color for tag in the cloud.
 *
 * @param index Tag index.
 * @returns RGB color code for tag.
 */
function getFontColor(index: Readonly<number>): string {
  const remainder = index % 12;

  if (remainder === 0) {
    return "text-ctp-pink";
  } else if (remainder === 1) {
    return "text-ctp-mauve";
  } else if (remainder === 2) {
    return "text-ctp-red";
  } else if (remainder === 3) {
    return "text-ctp-maroon";
  } else if (remainder === 4) {
    return "text-ctp-peach";
  } else if (remainder === 5) {
    return "text-ctp-yellow";
  } else if (remainder === 6) {
    return "text-ctp-green";
  } else if (remainder === 7) {
    return "text-ctp-teal";
  } else if (remainder === 8) {
    return "text-ctp-sky";
  } else if (remainder === 9) {
    return "text-ctp-sapphire";
  } else if (remainder === 10) {
    return "text-ctp-blue";
  } else {
    return "text-ctp-lavender";
  }
}

/**
 * Get font size for a tag in the cloud.
 *
 * @param tag Post tag with text (name) and value (count).
 * @param maxCount Maximum tag value (count).
 * @returns Font size in pixels.
 */
function getFontSize(
  count: Readonly<number>,
  maxCount: Readonly<number>,
): string {
  if (count >= maxCount * 0.95) {
    return "text-5xl";
  } else if (count >= maxCount * 0.75) {
    return "text-4xl";
  } else if (count >= maxCount * 0.5) {
    return "text-3xl";
  } else if (count >= maxCount * 0.25) {
    return "text-xl";
  } else {
    return "";
  }
}

export function WordCloud({
  tags,
}: Readonly<{
  tags: FunctionReturnType<typeof api.tags.getTags>;
}>): ReactNode {
  const maxCount = tags.reduce(
    (max, current) => Math.max(max, current.count),
    0,
  );

  return (
    <div className="tags">
      {tags.map((tag, index) => (
        <div className="tag" key={tag._id}>
          <Link
            className={[
              getFontSize(tag.count, maxCount),
              getFontColor(index),
            ].join(" ")}
            href={`/tag/${tag.slug}`}
          >
            {tag.name} ({tag.count})
          </Link>
        </div>
      ))}
    </div>
  );
}
