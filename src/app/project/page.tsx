import { type ReactNode } from "react";

import { Project } from "~/app/_components";

export default function ProjectPage(): ReactNode {
  return (
    <>
      <h1>Projects</h1>

      <div className="content-grid">
        <Project
          className="content-cell no-link-format"
          description="A suite of Minecraft server (PaperMC) plugins."
          name="9craft"
          slug="9craft"
        />
        <Project
          className="content-cell no-link-format"
          description="A self-hosted bot for Twitch and Discord, YouTube, and Twitter."
          name="Ixibot"
          slug="ixibot"
        />
        <Project
          className="content-cell no-link-format"
          description="Valorant agent and weapon randomizer."
          name="Valorant Randomizer"
          slug="valorant-randomizer"
        />
      </div>
    </>
  );
}
