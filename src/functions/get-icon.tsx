import { type ReactNode } from "react";

import {
  AnilistIcon,
  BlueskyIcon,
  DiscordIcon,
  DownloadIcon,
  EmailIcon,
  FacebookIcon,
  ForgejoIcon,
  GitHubIcon,
  GitLabIcon,
  InstagramIcon,
  LinkedInIcon,
  MastadonIcon,
  SignalIcon,
  SpotifyIcon,
  ThreadsIcon,
  TwitchIcon,
  WebsiteIcon,
  XIcon,
  YouTubeIcon,
} from "~/app/_components";

export function getIcon(iconName?: Readonly<string>): ReactNode {
  if ("anilist" === iconName) {
    return <AnilistIcon />;
  } else if ("bluesky" === iconName) {
    return <BlueskyIcon />;
  } else if ("discord" === iconName) {
    return <DiscordIcon />;
  } else if ("download" === iconName) {
    return <DownloadIcon />;
  } else if ("email" === iconName) {
    return <EmailIcon />;
  } else if ("facebook" === iconName) {
    return <FacebookIcon />;
  } else if ("forgejo" === iconName) {
    return <ForgejoIcon />;
  } else if ("github" === iconName) {
    return <GitHubIcon />;
  } else if ("gitlab" === iconName) {
    return <GitLabIcon />;
  } else if ("instagram" === iconName) {
    return <InstagramIcon />;
  } else if ("linkedin" === iconName) {
    return <LinkedInIcon />;
  } else if ("mastadon" === iconName) {
    return <MastadonIcon />;
  } else if ("signal" === iconName) {
    return <SignalIcon />;
  } else if ("spotify" === iconName) {
    return <SpotifyIcon />;
  } else if ("threads" === iconName) {
    return <ThreadsIcon />;
  } else if ("twitch" === iconName) {
    return <TwitchIcon />;
  } else if ("website" === iconName) {
    return <WebsiteIcon />;
  } else if ("x" === iconName) {
    return <XIcon />;
  } else if ("youtube" === iconName) {
    return <YouTubeIcon />;
  }

  return null;
}
