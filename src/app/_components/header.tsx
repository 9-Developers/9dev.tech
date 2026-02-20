"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import type { ReactNode } from "react";

import { Settings } from ".";

export function Header(): ReactNode {
  const pathname = usePathname();

  return (
    <header>
      <Link href="/">
        <h1>9 Developers</h1>
      </Link>

      <nav>
        <Link
          className={pathname.startsWith("/blog") ? "active" : ""}
          href="/blog"
        >
          <div>
            Blog
          </div>
        </Link>
        <Link href="https://forum.9dev.tech">
          <div>
            Forum
          </div>
        </Link>
        <Link
          className={pathname.startsWith("/projects") ? "active" : ""}
          href="/projects"
        >
          <div>
            Projects
          </div>
        </Link>
      </nav>

      <Settings />
    </header>
  );
}
