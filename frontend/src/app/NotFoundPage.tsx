import { Link } from "react-router";
import { EmptyState } from "@/components/ui";

/** Shown for an address that does not exist. */
export function NotFoundPage() {
  return (
    <EmptyState
      title="This page does not exist" text="The link may be old or mistyped."
      action={<Link to="/">Go to the start page</Link>}
    />
  );
}
