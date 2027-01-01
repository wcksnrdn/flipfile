import type { ReactNode } from "react";

/** Line icons of the Workshop's tabs and rooms, drawn in the text's colour */
const PATHS = {
  ring: (
    <>
      <circle cx="8" cy="8" r="6" />
      <circle cx="8" cy="8" r="2.2" />
      <path d="M8 2v3.8M13.2 11l-3.3-1.9M2.8 11l3.3-1.9" />
    </>
  ),
  profiles: (
    <>
      <rect x="2.2" y="5.2" width="11.6" height="8.3" rx="2" />
      <path d="M4.2 2.8h7.6" />
    </>
  ),
  look: (
    <>
      <path d="M8 2a6 6 0 1 0 0 12c1.2 0 1.6-.8 1.3-1.7-.4-1.200.3-2 1.500-2h1.400c1.100 0 1.800-.8 1.800-1.900C14 4.700 11.300 2 8 2Z" />
      <path d="M5 8.200h.01M6.700 5.200h.01M10 5.300h.01" strokeWidth="2" />
    </>
  ),
  translate: (
    <>
      <path d="M2 4h7M5.500 2.500V4M7.800 4c-.5 2.500-2.600 4.700-5.300 5.700M3.600 6.300c.9 1.500 2.300 2.700 4 3.300" />
      <path d="m8.300 13.500 2.900-6.500 2.800 6.500M9.200 11.600h4" />
    </>
  ),
  Lobby: (
    <>
      <rect x="2.500" y="2.500" width="4.500" height="4.500" rx="1.300" />
      <rect x="9" y="2.500" width="4.500" height="4.500" rx="1.300" />
      <rect x="2.500" y="9" width="4.500" height="4.500" rx="1.300" />
      <rect x="9" y="9" width="4.500" height="4.500" rx="1.300" />
    </>
  ),
  Photo: (
    <>
      <rect x="2" y="3" width="12" height="10" rx="2" />
      <circle cx="5.500" cy="6.300" r="1.100" />
      <path d="m2.500 11.700 3.200-2.900 2 1.700 2.700-3 3.400 3.500" />
    </>
  ),
  Office: (
    <>
      <path d="M4 2h5l3.500 3.500V12.500a1.500 1.500 0 0 1-1.500 1.500H4.500A1.500 1.500 0 0 1 3 12.500V3.500A1.500 1.500 0 0 1 4.500 2" />
      <path d="M5.500 8.300h5M5.500 11h3.500" />
    </>
  ),
  Video: (
    <>
      <rect x="1.800" y="4" width="8.700" height="8" rx="2" />
      <path d="m10.500 7.300 3.700-2v5.400l-3.700-2" />
    </>
  ),
  Music: (
    <>
      <path d="M6 12V3.800l7-1.300v8" />
      <circle cx="4.300" cy="12" r="1.700" />
      <circle cx="11.300" cy="10.500" r="1.700" />
    </>
  ),
  Files: (
    <>
      <path d="M2.500 5.500h11v6.500a1.500 1.500 0 0 1-1.500 1.500H4a1.500 1.500 0 0 1-1.500-1.500ZM2 2.700h12v2.800H2Z" />
      <path d="M6.500 8.300h3" />
    </>
  ),
  search: (
    <>
      <circle cx="7" cy="7" r="4.500" />
      <path d="m10.500 10.500 3 3" />
    </>
  ),
  plus: <path d="M8 3.500v9M3.500 8h9" />,
  check: <path d="m3.500 8.500 3 3 6-7" />,
} satisfies Record<string, ReactNode>;

export type IconName = keyof typeof PATHS;

export default function Icon({ name, size = 14 }: { name: IconName; size?: number }) {
  return (
    <svg
      className="ws-icon"
      width={size}
      height={size}
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.4"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      {PATHS[name]}
    </svg>
  );
}
