const PATHS = {
  list: "M9 6h12M9 12h12M9 18h12M4 6h.01M4 12h.01M4 18h.01",
  check: "M5 12l5 5 9-10",
  bell: "M6 9a6 6 0 0112 0c0 6 2 7 2 7H4s2-1 2-7M10 20h4",
  plus: "M12 5v14M5 12h14",
  down: "M6 9l6 6 6-6",
  board: "M4 4h4v16H4zM10 4h4v10h-4zM16 4h4v13h-4z",
  chart: "M4 20V10M10 20V4M16 20v-7M21 20H3",
  calendar: "M4 6h16v15H4zM4 10h16M8 3v5M16 3v5",
  roadmap: "M3 6h9M7 12h10M12 18h9",
  gauge: "M4 18a9 9 0 1116 0M12 15l4-5",
  people: "M9 11a4 4 0 100-8 4 4 0 000 8zM2 21a7 7 0 0114 0M16 3.5a4 4 0 010 7M18 14.5a7 7 0 014 6.5",
  grip: "M9 6h.01M15 6h.01M9 12h.01M15 12h.01M9 18h.01M15 18h.01",
  edit: "M4 20h4L19 9l-4-4L4 16zM13 7l4 4",
  close: "M6 6l12 12M18 6L6 18",
  exit: "M9 4H5v16h4M15 8l4 4-4 4M19 12H9",
} as const;

export type IconName = keyof typeof PATHS;

/** Draws a decorative line icon in the current text colour. */
export function Icon({ name, size = 18 }: { name: IconName; size?: number }) {
  return (
    <svg
      width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor"
      strokeWidth={2} strokeLinecap="round" strokeLinejoin="round" aria-hidden="true" style={{ flex: "none" }}
    >
      <path d={PATHS[name]} />
    </svg>
  );
}
