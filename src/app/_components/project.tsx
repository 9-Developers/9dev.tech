import Image from "next/image";
import Link from "next/link";
import { type ReactNode } from "react";

export function Project({
  className,
  description,
  name,
  slug,
}: Readonly<{
  className?: string;
  description: string;
  name: string;
  slug: string;
}>): ReactNode {
  return (
    <Link
      className={className ? className + " project" : "project"}
      href={`/project/${slug}`}
    >
      <div>
        <Image
          src={`/images/project/${name}.webp`}
          alt={name}
          style={{ objectFit: "contain" }}
          width={64}
          height={64}
        />
      </div>

      <h3>{name}</h3>

      <span>{description}</span>
    </Link>
  );
}
