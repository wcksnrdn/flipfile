import { useState } from "react";
import { SnowTop } from "../../christmas/WorkshopDecor";
import { cls } from "../../shared/cls";
import { entrySlots, getCatalogItem, type WorkspaceConfig, type WorkspacesState } from "../workshop";
import Icon from "./icons";
import MiniRing from "./MiniRing";

const MAX_NAME_LENGTH = 22;
// Slices named on a profile's card
const NAMED = 3;

type Mode = WorkspaceConfig["mode"];

const MODES: { id: Mode; title: string; desc: string; slices: number }[] = [
  { id: "rooms", title: "Rooms", desc: "Photo, Office, Video and more, each with its own rings", slices: 5 },
  { id: "direct", title: "One ring", desc: "Your formats right away, with no room to enter first", slices: 8 },
];

function describe(ws: WorkspaceConfig): string {
  const slots = entrySlots(ws);
  // (two slices can share a label: Word, and Word from a scan)
  const named = [...new Set(slots.flatMap((id) => getCatalogItem(id)?.label ?? []))].slice(0, NAMED);
  const more = slots.length - named.length;
  return named.join(", ") + (more > 0 ? ` +${more}` : "");
}

type Props = {
  state: WorkspacesState;
  active: WorkspaceConfig;
  onSelect: (id: string) => void;
  onCreate: (name: string) => void;
  onDelete: (id: string) => void;
  onSetMode: (mode: Mode) => void;
};

/** The saved ring layouts, each with a picture of its ring, and how the active one opens */
export default function ProfilesPage({ state, active, onSelect, onCreate, onDelete, onSetMode }: Props) {
  return (
    <>
      <section className="ws-card" aria-label="Profiles">
        <SnowTop from={0} />
        <div className="ws-card-head">
          <span className="ws-section-label">Profiles</span>
          <span className="ws-hint">A ring layout for each kind of work</span>
        </div>
        <div className="ws-profiles">
          {state.workspaces.map((ws) => (
            <div key={ws.id} className={cls("ws-profile", ws.id === active.id && "active")}>
              <button type="button" className="ws-profile-pick" aria-pressed={ws.id === active.id} title={ws.name} onClick={() => onSelect(ws.id)}>
                <MiniRing slices={entrySlots(ws).length} size={46} />
                <span className="ws-profile-text">
                  <span className="ws-profile-name">{ws.name}</span>
                  <span className="ws-profile-desc">{describe(ws)}</span>
                </span>
              </button>
              {!ws.builtin && state.workspaces.length > 1 && (
                <button
                  type="button"
                  className="ws-profile-del"
                  onClick={() => onDelete(ws.id)}
                  title="Delete profile"
                  aria-label={`Delete ${ws.name}`}
                >
                  ×
                </button>
              )}
            </div>
          ))}
          <NewProfile onCreate={onCreate} />
        </div>
      </section>

      <section className="ws-card" aria-label="How it opens">
        <SnowTop from={310} />
        <div className="ws-card-head">
          <span className="ws-section-label">How it opens</span>
          <span className="ws-hint">{active.name}</span>
        </div>
        <div className="ws-modes">
          {MODES.map((m) => (
            <button
              key={m.id}
              type="button"
              className={cls("ws-mode", active.mode === m.id && "active")}
              aria-pressed={active.mode === m.id}
              onClick={() => onSetMode(m.id)}
            >
              <MiniRing slices={m.slices} size={40} />
              <span className="ws-profile-text">
                <span className="ws-profile-name">{m.title}</span>
                <span className="ws-mode-desc">{m.desc}</span>
              </span>
            </button>
          ))}
        </div>
      </section>
    </>
  );
}

/** The last card: becomes a name field when clicked */
function NewProfile({ onCreate }: { onCreate: (name: string) => void }) {
  const [name, setName] = useState<string | null>(null);
  if (name === null) {
    return (
      <button type="button" className="ws-profile-new" onClick={() => setName("")}>
        <Icon name="plus" size={16} />
        New profile
      </button>
    );
  }
  const submit = () => {
    const trimmed = name.trim();
    if (!trimmed) return;
    onCreate(trimmed);
    setName(null);
  };
  return (
    <div className="ws-profile-new editing">
      <input
        type="text"
        className="ws-new-input"
        placeholder="Name"
        aria-label="Profile name"
        value={name}
        autoFocus
        maxLength={MAX_NAME_LENGTH}
        onChange={(e) => setName(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Enter") submit();
          if (e.key === "Escape") {
            // Only the field closes, not the whole Workshop
            e.stopPropagation();
            setName(null);
          }
        }}
      />
      <span className="ws-new-actions">
        <button type="button" className="ws-btn ws-btn-primary ws-btn-sm" onClick={submit} disabled={!name.trim()}>
          Save
        </button>
        <button type="button" className="ws-btn ws-btn-ghost ws-btn-sm" onClick={() => setName(null)}>
          Cancel
        </button>
      </span>
    </div>
  );
}
