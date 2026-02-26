import Image from "next/image";
import Link from "next/link";
import { type ReactNode } from "react";

import { DownloadIcon, GitLabIcon, WebsiteIcon } from "~/components";

export default function ValorantRandomizerPage(): ReactNode {
  return (
    <>
      <h1>Valorant Randomizer</h1>

      <div className="links">
        <Link className="link" href="https://www.limpdick.io" target="_blank">
          <WebsiteIcon />
          <span>Website</span>
        </Link>

        <Link
          className="link"
          href="https://gitlab.com/9developers/valorant-randomizer"
          target="_blank"
        >
          <GitLabIcon />
          <span>Code</span>
        </Link>
      </div>

      <Image
        className="mb-4"
        src="/images/project/Valorant Randomizer.webp"
        alt="9craft logo"
        style={{ objectFit: "contain" }}
        width={192}
        height={192}
      />

      <h2>About</h2>

      <p>Valorant agent and weapon randomizer.</p>
    </>
  );
}
