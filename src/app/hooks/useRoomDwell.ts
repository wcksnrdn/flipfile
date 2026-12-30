import { useCallback, useEffect, useEffectEvent, useRef, useState } from "react";
import type { Item, RingId } from "../../rings/dropTarget";
import { loadRoomDwell, saveRoomDwell } from "../lib/roomDwell";

type Wait = { item: Item; target: RingId };

/**
 * A slice that opens another ring (a room, "Back") waits until it has been pointed at for a
 * moment, so passing over it on the way to another slice doesn't swap the ring.
 * useRoomDwellTimer opens it when the wait is over.
 */
export function useRoomDwell() {
  /** The slice being waited on, shown as a filling ring around the core */
  const [wait, setWait] = useState<Wait | null>(null);
  // The same, readable at once: a timer can still fire between a cancel and its render
  const current = useRef<Wait | null>(null);

  const change = useCallback((next: Wait | null) => {
    current.current = next;
    setWait(next);
  }, []);

  const start = useCallback((item: Item, target: RingId) => change({ item, target }), [change]);
  const cancel = useCallback(() => change(null), [change]);

  /** Ends the wait and returns the ring to open, if one was still being waited on */
  const take = useCallback(() => {
    const target = current.current?.target ?? null;
    change(null);
    return target;
  }, [change]);
  const isCurrent = useCallback((w: Wait) => current.current === w, []);

  return { wait, start, cancel, take, isCurrent };
}

/** How long the wait is, in ms (Ring Workshop), remembered as it changes */
export function useRoomDwellTime() {
  const [ms, setMs] = useState(loadRoomDwell);
  const change = (next: number) => {
    setMs(next);
    saveRoomDwell(next);
  };
  return [ms, change] as const;
}

/** Calls onDone once a slice has been waited on for `ms` */
export function useRoomDwellTimer({ wait, isCurrent }: ReturnType<typeof useRoomDwell>, ms: number, onDone: () => void) {
  const done = useEffectEvent((finished: Wait) => {
    if (isCurrent(finished)) onDone();
  });

  useEffect(() => {
    if (!wait) return;
    const timer = window.setTimeout(() => done(wait), ms);
    return () => window.clearTimeout(timer);
  }, [wait, ms]);
}
