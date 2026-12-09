import Image from "next/image";
import Link from "next/link";
import { type ReactNode } from "react";

import { DownloadIcon, ForgejoIcon, WebsiteIcon } from "~/app/_components";

export default function NineCraftPage(): ReactNode {
  return (
    <>
      <h1>9craft</h1>

      <Image
        className="mb-4"
        src="/images/project/9craft.webp"
        alt="9craft logo"
        style={{ objectFit: "contain" }}
        width={192}
        height={192}
      />

      <p>
        <strong className="text-ctp-red">
          9craft is still in development!
        </strong>
      </p>

      <div className="links">
        <Link
          className="link"
          href="https://git.9dev.tech/9-Developers/Yggdrasil/releases"
          target="_blank"
        >
          <DownloadIcon />
          <span>Downloads</span>
        </Link>

        <Link className="link" href="https://www.9craft.tech" target="_blank">
          <WebsiteIcon />
          <span>Website (not live yet)</span>
        </Link>

        <Link
          className="link"
          href="https://git.9dev.tech/9-Developers/Yggdrasil"
          target="_blank"
        >
          <ForgejoIcon />
          <span>Code</span>
        </Link>
      </div>

      <h2>About</h2>

      <p>A suite of Minecraft server (PaperMC) plugins.</p>

      <h3>9craft map</h3>

      <p>
        A Minecraft server (PaperMC) plugin that provides world maps. Inspired
        by Dynmap.
      </p>

      <h3>9craft web server</h3>

      <p>
        A Minecraft server (PaperMC) plugin that provides a web server other
        plugins can integrate with. It can host websites, APIs, and websockets.
      </p>
    </>
  );
}
