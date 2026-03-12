import Image from "next/image";
import Link from "next/link";
import { type ReactNode } from "react";

import { DownloadIcon, GitLabIcon } from "~/app/_components";

export default function IxibotPage(): ReactNode {
  return (
    <>
      <h1>Ixibot</h1>

      <Image
        className="mb-4"
        src="/images/project/Ixibot.webp"
        alt="9craft logo"
        style={{ objectFit: "contain" }}
        width={192}
        height={192}
      />

      <p>
        <strong className="text-ctp-red">
          Ixibot is still in development!
        </strong>
      </p>

      <div className="links">
        <Link
          className="link"
          href="https://gitlab.com/9developers/ixibot/-/releases"
          target="_blank"
        >
          <DownloadIcon />
          <span>Downloads</span>
        </Link>

        <Link
          className="link"
          href="https://gitlab.com/9developers/ixibot"
          target="_blank"
        >
          <GitLabIcon />
          <span>Code</span>
        </Link>
      </div>

      <h2>About</h2>

      <p>A self-hosted bot for Twitch and Discord, YouTube, and Twitter.</p>
    </>
  );
}
