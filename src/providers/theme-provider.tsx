"use client";

import { ThemeProvider } from "next-themes";
import { type ReactNode, useSyncExternalStore } from "react";

const subscribe = () => () => undefined;

export function Provider({
  children,
}: Readonly<{ children: ReactNode }>): ReactNode {
  // false during SSR and hydration, true once mounted on the client
  const mounted = useSyncExternalStore(
    subscribe,
    () => true,
    () => false,
  );

  if (mounted) {
    return (
      <ThemeProvider
        attribute="class"
        themes={["latte", "frappe", "macchiato", "mocha", "light", "dark"]}
      >
        {children}
      </ThemeProvider>
    );
  } else {
    return <>{children}</>;
  }
}
