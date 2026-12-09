import Image from "next/image";
import { type ReactNode } from "react";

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

      <h2>About</h2>

      <p>A self-hosted bot for Twitch and Discord, YouTube, and Twitter.</p>
    </>
  );
}
