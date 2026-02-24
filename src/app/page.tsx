import Link from "next/link";
import { type ReactNode } from "react";

import { DiscordIcon, GitLabIcon } from "~/components";

import { Project } from "./_components";

export default function HomePage(): ReactNode {
  return (
    <>
      <h1>About</h1>

      <p>Production ready open source software. /s</p>

      <p>
        All 9 Developers software is open source under the&nbsp;
        <Link
          href="https://opensource.org/license/bsd-3-clause"
          target="_blank"
        >
          BSD 3-Clause
        </Link>
        &nbsp;license.
      </p>

      <hr />

      <div className="about no-link-format">
        <div className="about-column">
          <h2 className="text-end">Projects</h2>

          <div className="about-projects">
            <Project
              description="A suite of Minecraft server (PaperMC) plugins."
              name="9craft"
              slug="9craft"
            />
            <Project
              description="A self-hosted bot for Twitch and Discord, YouTube, and Twitter."
              name="Ixibot"
              slug="ixibot"
            />
            <Project
              description="Valorant agent and weapon randomizer."
              name="Valorant Randomizer"
              slug="valorant-randomizer"
            />
          </div>
        </div>

        <div className="about-column">
          <h2>Links</h2>

          <Link href="https://discord.gg/KTgshSbEUU" target="_blank">
            <DiscordIcon />
            <span>Discord</span>
          </Link>

          <Link href="https://gitlab.com/9developers" target="_blank">
            <GitLabIcon />
            <span>GitLab</span>
          </Link>
        </div>
      </div>
    </>
  );
}
