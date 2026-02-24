import { type ReactNode } from "react";

export default function NotFoundPage(): ReactNode {
  return (
    <div className="flex grow items-center justify-center text-center">
      <div>
        <h1>404</h1>

        <p>This page could not be found</p>
      </div>
    </div>
  );
}
