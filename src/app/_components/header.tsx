"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import { type ReactNode } from "react";

import { Settings } from ".";

export function Header(): ReactNode {
  const pathname = usePathname();

  return (
    <header className="no-link-format">
      <Link href="/">
        <h1>9 Developers</h1>
      </Link>

      <nav>
        <Link
          className={pathname.startsWith("/blog") ? "active" : ""}
          href="/blog"
        >
          <div>Blog</div>
        </Link>
        <Link href="https://forum.9dev.tech">
          <div>Forum</div>
        </Link>
        <Link
          className={pathname.startsWith("/project") ? "active" : ""}
          href="/project"
        >
          <div>Projects</div>
        </Link>
      </nav>

      <Settings />
    </header>
  );
}
