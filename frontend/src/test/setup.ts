import "@testing-library/jest-dom/vitest";
import { cleanup } from "@testing-library/react";
import { afterEach } from "vitest";

afterEach(cleanup);

// jsdom has no top layer, so these stand-ins only track whether a popover or dialog is open.
const open = new WeakSet<Element>();
const matches = Element.prototype.matches;
Element.prototype.matches = function (this: Element, selector: string) {
  return selector === ":popover-open" ? open.has(this) : matches.call(this, selector);
} as typeof matches;
HTMLElement.prototype.showPopover = function () {
  open.add(this);
  this.style.display = "block";
};
HTMLElement.prototype.hidePopover = function () {
  open.delete(this);
  this.style.display = "";
};
HTMLDialogElement.prototype.showModal = function () { this.open = true; };
