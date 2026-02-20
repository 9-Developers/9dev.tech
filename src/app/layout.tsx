import "~/styles/globals.css";

import { Analytics } from "@vercel/analytics/next";
import { type Metadata } from "next";
import { type ReactNode } from "react";

import { Header } from "~/app/_components/header";
import { ThemeProvider } from "~/providers";

export const metadata: Metadata = {
  title: "9 Developers",
  description: "9 Developers software",
  icons: [{ rel: "icon", url: "/favicon.ico" }],
};

export default function RootLayout({
  children,
}: Readonly<{ children: ReactNode }>): ReactNode {
  return (
    <html lang="en">
      <body>
        <ThemeProvider>
          <Header />

          <main>{children}</main>
        </ThemeProvider>

        <Analytics />
      </body>
    </html>
  );
}
