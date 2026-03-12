"use client";

import { useQuery } from "convex/react";
import Image from "next/image";
import { notFound, useParams } from "next/navigation";
import { type ReactNode } from "react";
import Markdown from "react-markdown";
import rehypeRaw from "rehype-raw";

import { Spinner } from "~/app/_components";
import { SocialLink } from "~/app/author/[slug]/_components";
import { api } from "~/convex/_generated/api";

export default function AuthorPage(): ReactNode {
  const { slug } = useParams<{ slug: string }>();
  const author = useQuery(api.authors.getAuthor, { slug });

  if (author === undefined) {
    return <Spinner />;
  } else if (author === null) {
    return notFound();
  }

  return (
    <>
      <div className="author-name">
        <Image
          src={`/images/profile/${author.picture}`}
          alt="9craft logo"
          style={{ objectFit: "contain" }}
          width={192}
          height={192}
        />

        <h1>{author.name}</h1>
      </div>

      <h2>About</h2>

      <div className="author-about">
        <Markdown rehypePlugins={[rehypeRaw]}>{author.about}</Markdown>
      </div>

      <h2>Links</h2>

      <div className="links">
        {author.links.map((link) => (
          <SocialLink
            key={link._id}
            href={link.href}
            icon={link.icon}
            name={link.name}
          />
        ))}
      </div>
    </>
  );
}
