import type { RingId } from "../../rings/dropTarget";
import { cls } from "../../shared/cls";
import { EDITABLE_RINGS, RING_GROUPS, groupOf } from "../workshop";
import Icon from "./icons";

type Props = { editing: RingId; onSelect: (ring: RingId) => void };

/** Which room is being edited */
export function RoomPicker({ editing, onSelect }: Props) {
  const group = groupOf(editing);
  return (
    <div className="ws-room-row" role="group" aria-label="Room">
      {RING_GROUPS.map((g) => (
        <button
          key={g}
          type="button"
          className={cls("ws-room", g === group && "active")}
          aria-pressed={g === group}
          onClick={() => onSelect(EDITABLE_RINGS.find((r) => r.group === g)!.id)}
        >
          <Icon name={g} size={15} />
          {g}
        </button>
      ))}
    </div>
  );
}

/** Which ring of that room; nothing where there is only one */
export function RoomRings({ editing, onSelect }: Props) {
  const group = groupOf(editing);
  const rings = EDITABLE_RINGS.filter((r) => r.group === group);
  if (rings.length < 2) return null;
  return (
    <div className="ws-ring-tabs" role="group" aria-label={`Rings in ${group}`}>
      {rings.map((r) => (
        <button
          key={r.id}
          type="button"
          className={cls("ws-ring-tab", editing === r.id && "active")}
          aria-pressed={editing === r.id}
          onClick={() => onSelect(r.id)}
        >
          {r.label}
        </button>
      ))}
    </div>
  );
}
