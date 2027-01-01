// How long to point at a slice that opens another ring (a room, "Back") before it opens
// (Hold before a room opens, on the Ring Workshop's Look page; the wait itself: hooks/useRoomDwell.ts)

export const ROOM_DWELL_MIN = 200;
export const ROOM_DWELL_MAX = 1500;
export const ROOM_DWELL_STEP = 50;
export const DEFAULT_ROOM_DWELL = 500;

const STORAGE_KEY = "flipfile.room-dwell.v1";

/** A stored wait in ms; anything missing or out of range is the default */
export function parseRoomDwell(raw: string | null): number {
  const ms = raw === null ? NaN : Number(raw);
  return Number.isInteger(ms) && ms >= ROOM_DWELL_MIN && ms <= ROOM_DWELL_MAX ? ms : DEFAULT_ROOM_DWELL;
}

/** "0.5 s", "0.25 s" */
export const formatRoomDwell = (ms: number) => `${ms / 1000} s`;

export function loadRoomDwell(): number {
  try {
    return parseRoomDwell(localStorage.getItem(STORAGE_KEY));
  } catch {
    return DEFAULT_ROOM_DWELL;
  }
}

export function saveRoomDwell(ms: number) {
  try {
    localStorage.setItem(STORAGE_KEY, String(ms));
  } catch {
    // Not remembered this time: the default comes back next time
  }
}
