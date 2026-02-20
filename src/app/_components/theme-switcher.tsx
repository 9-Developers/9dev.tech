import { useTheme } from "next-themes";
import { type ReactNode } from "react";

export function ThemeSwitcher(): ReactNode {
  const { theme, setTheme } = useTheme();

  return (
    <select
      name="theme"
      value={theme}
      onChange={(event) => setTheme(event.target.value)}
    >
      <option value="system">
        <span aria-hidden="true">💻</span>
        &nbsp;System
      </option>

      <option value="latte">
        <span aria-hidden="true">🌻</span>
        &nbsp;Latte (Light)
      </option>

      <option value="frappe">
        <span aria-hidden="true">🪴</span>
        &nbsp;Frappé
      </option>

      <option value="macchiato">
        <span aria-hidden="true">🌺</span>
        &nbsp;Macchiato
      </option>

      <option value="mocha">
        <span aria-hidden="true">🌿</span>
        &nbsp;Mocha (Dark)
      </option>
    </select>
  );
}
