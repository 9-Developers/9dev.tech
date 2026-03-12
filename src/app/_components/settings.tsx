import Link from "next/link";
import { type ReactNode } from "react";

import { DiscordIcon, GitLabIcon, ThemeSwitcher } from "~/app/_components";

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
