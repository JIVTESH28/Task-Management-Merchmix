import { lazy, type ComponentType } from "react";
import { PageLoadError } from "@/components/ui";

/** Loads a page's code when it is first opened. A failed download becomes a PageLoadError. */
export const lazyPage = (load: () => Promise<{ default: ComponentType }>) =>
  lazy(() => load().catch(() => {
    throw new PageLoadError("The page could not be downloaded.");
  }));
