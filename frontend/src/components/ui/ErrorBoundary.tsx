import { Component, type ReactNode } from "react";
import { Button } from "./Button";
import { Card } from "./Card";
import styles from "./States.module.css";

/** Thrown when the code of a page could not be downloaded. */
export class PageLoadError extends Error {}

interface Props {
  children: ReactNode;
  /** When this value changes, the boundary shows its children again. */
  resetKey?: string;
}

/** Shows a reload message in place of children that crashed. Everything outside it keeps working. */
export class ErrorBoundary extends Component<Props, { error: Error | null }> {
  state = { error: null as Error | null };

  /** Stores the error so the next render shows the message. */
  static getDerivedStateFromError(error: Error) {
    return { error };
  }

  /** Clears the error after the reset key changed. */
  componentDidUpdate(previous: Props) {
    if (this.state.error && previous.resetKey !== this.props.resetKey) this.setState({ error: null });
  }

  /** Renders the children, or the message after a crash. */
  render() {
    const { error } = this.state;
    if (!error) return this.props.children;
    const offline = error instanceof PageLoadError;
    return (
      <Card className={styles.state} role="alert">
        <h2>{offline ? "This page could not be downloaded" : "This page stopped working"}</h2>
        <p>{offline ? "Check your connection, then reload." : "Your saved work is safe. Reload to carry on."}</p>
        <Button variant="primary" onClick={() => location.reload()}>Reload</Button>
      </Card>
    );
  }
}
