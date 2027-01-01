import type { CSSProperties, KeyboardEvent } from "react";
import { cls } from "../../shared/cls";
import Icon from "./icons";

export type TabId = "ring" | "profiles" | "look" | "translate";
export type Tab = { id: TabId; label: string; /** Something in it waits for the user */ dot?: boolean };

export const tabButtonId = (id: TabId) => `ws-tab-${id}`;

type Props = { tabs: Tab[]; current: TabId; onSelect: (id: TabId) => void };

/** The Workshop's pages; the arrow keys move between them */
export default function WorkshopTabs({ tabs, current, onSelect }: Props) {
  const index = tabs.findIndex((t) => t.id === current);
  const onKeyDown = (e: KeyboardEvent) => {
    const step = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : 0;
    if (!step) return;
    e.preventDefault();
    const next = tabs[(index + step + tabs.length) % tabs.length].id;
    onSelect(next);
    document.getElementById(tabButtonId(next))?.focus();
  };
  return (
    <div
      className="ws-tabs"
      role="tablist"
      aria-label="Ring Workshop"
      style={{ "--tabs": tabs.length, "--tab": index } as CSSProperties}
      onKeyDown={onKeyDown}
    >
      <span className="ws-tab-thumb" aria-hidden="true" />
      {tabs.map((t) => (
        <button
          key={t.id}
          id={tabButtonId(t.id)}
          type="button"
          role="tab"
          aria-selected={t.id === current}
          tabIndex={t.id === current ? 0 : -1}
          className={cls("ws-tab", t.id === current && "active")}
          onClick={() => onSelect(t.id)}
        >
          <Icon name={t.id} />
          {t.label}
          {t.dot && <span className="ws-tab-dot" />}
        </button>
      ))}
    </div>
  );
}
