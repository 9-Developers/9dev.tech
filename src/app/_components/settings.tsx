import Link from "next/link";
import { type ReactNode } from "react";

import { DiscordIcon, ForgejoIcon, ThemeSwitcher } from "~/app/_components";

export function Settings(): ReactNode {
  return (
    <div className="settings">
      <Link href="https://discord.gg/KTgshSbEUU" target="_blank">
        <DiscordIcon />
      </Link>

      <Link href="https://git.9dev.tech/9-Developers" target="_blank">
        <ForgejoIcon />
      </Link>

      <ThemeSwitcher />
    </div>
  );
}
