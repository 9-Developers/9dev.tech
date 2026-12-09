import Image from "next/image";
import Link from "next/link";
import { type ReactNode } from "react";

import { DownloadIcon, ForgejoIcon } from "~/app/_components";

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
          href="https://git.9dev.tech/9-Developers/Hermod/releases"
          target="_blank"
        >
          <DownloadIcon />
          <span>Downloads</span>
        </Link>

        <Link
          className="link"
          href="https://git.9dev.tech/9-Developers/Hermod"
          target="_blank"
        >
          <ForgejoIcon />
          <span>Code</span>
        </Link>
      </div>

      <h2>About</h2>

      <p>A self-hosted bot for Twitch and Discord, YouTube, and Twitter.</p>
    </>
  );
}
