import Image from "next/image";
import Link from "next/link";
import { type ReactNode } from "react";

import { ForgejoIcon, WebsiteIcon } from "~/app/_components";

export default function ValorantRandomizerPage(): ReactNode {
  return (
    <>
      <h1>Valorant Randomizer</h1>

      <Image
        className="mb-4"
        src="/images/project/Valorant Randomizer.webp"
        alt="9craft logo"
        style={{ objectFit: "contain" }}
        width={192}
        height={192}
      />

      <div className="links">
        <Link className="link" href="https://www.limpdick.io" target="_blank">
          <WebsiteIcon />
          <span>Website</span>
        </Link>

        <Link
          className="link"
          href="https://git.9dev.tech/9-Developers/Valorant-Randomizer"
          target="_blank"
        >
          <ForgejoIcon />
          <span>Code</span>
        </Link>
      </div>

      <h2>About</h2>

      <p>Valorant agent and weapon randomizer.</p>
    </>
  );
}
