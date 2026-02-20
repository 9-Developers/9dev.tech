import Link from "next/link";
import type { ReactNode } from "react";

import { DiscordLogo, GitlabLogo, ThemeSwitcher } from ".";

export function Settings(): ReactNode {
  return (
    <div className="settings">
      <Link href="https://discord.gg/KTgshSbEUU" target="_blank">
        <DiscordLogo />
      </Link>

      <Link href="https://gitlab.com/9developers" target="_blank">
        <GitlabLogo />
      </Link>

      <ThemeSwitcher />
    </div>
  );
}
