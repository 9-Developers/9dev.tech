import Image from "next/image";
import Link from "next/link";
import { type ReactNode } from "react";

import { DiscordLogo, GitlabLogo } from "~/app/_components";

export default function HomePage(): ReactNode {
  return (
    <>
      <h1>About</h1>

      <p>
        Production ready open source software. /s
      </p>

      <p>
        All 9 Developers software is open source under the&nbsp;
        <Link href="https://opensource.org/license/bsd-3-clause">BSD 3-Clause</Link>
        &nbsp;license.
      </p>

      <hr />

      <div className="about">
        <div className="about-column">
          <h2 className="text-end">Projects</h2>

          <div className="projects">
            <Link className="project" href="/projects/9craft">
              <Image
                src="/images/9craft Logo.png"
                alt="9craft"
                style={{ objectFit: "contain" }}
                width={64}
                height={64}
              />

              <h3>9craft</h3>

              <span>
                A suite of Minecraft server (PaperMC) plugins.
              </span>
            </Link>

            <Link className="project" href="/projects/ixibot">
              <Image
                src="/images/Ixibot Logo.png"
                alt="Ixibot"
                style={{ objectFit: "contain" }}
                width={64}
                height={64}
              />

              <h3>Ixibot</h3>

              <span>
                A self-hosted bot for Twitch and Discord, YouTube, and Twitter.
              </span>
            </Link>
          </div>
        </div>

        <div className="about-column">
          <h2>Links</h2>

          <Link href="https://discord.gg/KTgshSbEUU" target="_blank">
            <DiscordLogo />
            <span>Discord</span>
          </Link>

          <Link href="https://gitlab.com/9developers" target="_blank">
            <GitlabLogo />
            <span>GitLab</span>
          </Link>
        </div>
      </div>
    </>
  );
}
