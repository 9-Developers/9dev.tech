"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import type { ReactNode } from "react";

import ThemeSwitcher from "./theme-switcher";

export function Header(): ReactNode {
  const pathname = usePathname();

  return (
    <header>
      <h1>
        <Link href="/">9 Developers</Link>
      </h1>

      <nav>
        <Link
          className={pathname.startsWith("/blog") ? "active" : ""}
          href="/blog"
        >
          Blog
        </Link>
        <Link href="https://forum.9dev.tech">
          Forum
        </Link>
        <Link
          className={pathname.startsWith("/projects") ? "active" : ""}
          href="/projects"
        >
          Projects
        </Link>
        <ThemeSwitcher />
      </nav>
    </header>
  );
}
