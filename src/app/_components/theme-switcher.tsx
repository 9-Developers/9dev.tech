import { useTheme } from "next-themes";
import { type ReactNode } from "react";

import {
  AngleDownIcon,
  ThemeAutoIcon,
  ThemeFrappeIcon,
  ThemeLatteIcon,
  ThemeMacchiatoIcon,
  ThemeMochaIcon,
} from "~/app/_components";

function getSummary(theme?: Readonly<string>): ReactNode {
  let icon: ReactNode;
  let label: string;

  if ("latte" === theme) {
    icon = <ThemeLatteIcon />;
    label = "Latte (Light)";
  } else if ("frappe" === theme) {
    icon = <ThemeFrappeIcon />;
    label = "Frappé";
  } else if ("macchiato" === theme) {
    icon = <ThemeMacchiatoIcon />;
    label = "Macchiato";
  } else if ("mocha" === theme) {
    icon = <ThemeMochaIcon />;
    label = "Mocha (Dark)";
  } else {
    icon = <ThemeAutoIcon />;
    label = "System";
  }

  return (
    <>
      {icon}
      <span>{label}</span>
    </>
  );
}

export function ThemeSwitcher(): ReactNode {
  const { theme, setTheme } = useTheme();

  return (
    <details>
      <summary>
        {getSummary(theme)}
        <AngleDownIcon className="expand-icon" />
      </summary>

      <ul>
        <li onClick={() => setTheme("system")}>{getSummary("system")}</li>
        <li onClick={() => setTheme("latte")}>{getSummary("latte")}</li>
        <li onClick={() => setTheme("frappe")}>{getSummary("frappe")}</li>
        <li onClick={() => setTheme("macchiato")}>{getSummary("macchiato")}</li>
        <li onClick={() => setTheme("mocha")}>{getSummary("mocha")}</li>
      </ul>
    </details>
  );
}
