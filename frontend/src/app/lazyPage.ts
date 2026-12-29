import { lazy, type ComponentType } from "react";
import { PageLoadError } from "@/components/ui";

/** Wraps a page whose code loads on first use. `preload` fetches it early. A failed download becomes a PageLoadError. */
export function lazyPage(load: () => Promise<{ default: ComponentType }>) {
  const Page = lazy(() => load().catch(() => {
    throw new PageLoadError("The page could not be downloaded.");
  }));
  /** Starts the download and ignores a failure, which shows when the page opens. */
  const preload = () => void load().catch(() => undefined);
  return Object.assign(Page, { preload });
}
