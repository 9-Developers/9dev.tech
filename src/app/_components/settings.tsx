import Link from "next/link";
import { type ReactNode } from "react";

import { DiscordIcon, GitLabIcon } from "~/components";

import { ThemeSwitcher } from ".";

export function Settings(): ReactNode {
  return (
    <div className="settings">
      <Link href="https://discord.gg/KTgshSbEUU" target="_blank">
        <DiscordIcon />
      </Link>

      <Link href="https://gitlab.com/9developers" target="_blank">
        <GitLabIcon />
      </Link>

      <ThemeSwitcher />
    </div>
  );
}
