import { useTheme } from "next-themes";
import { type ReactNode } from "react";

export default function ThemeSwitcher(): ReactNode {
  const { theme, setTheme } = useTheme();

  return (
    <select name="theme" value={theme} onChange={(event) => setTheme(event.target.value)}>
      <option value="system">
        󰃡 &nbsp;System
      </option>

      <option value="latte">
        🌻 Latte
      </option>

      <option value="frappe">
        🪴 Frappé
      </option>

      <option value="macchiato">
        🌺 Macchiato
      </option>

      <option value="mocha">
        🌿 Mocha
      </option>
    </select>
  );
}
