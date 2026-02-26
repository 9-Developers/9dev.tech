import Link from "next/link";
import { type ReactNode } from "react";

import { getIcon } from "~/functions";

export function SocialLink({
  href,
  icon,
  name,
}: Readonly<{
  href?: string;
  icon: string;
  name?: string;
}>): ReactNode {
  if (href) {
    return (
      <Link className="link" href={href} target="_blank">
        {getIcon(icon)}
        <span>{name}</span>
      </Link>
    );
  } else {
    return (
      <div className="link">
        {getIcon(icon)}
        <span>{name}</span>
      </div>
    );
  }
}
