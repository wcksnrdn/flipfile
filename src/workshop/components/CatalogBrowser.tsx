import { useState } from "react";
import { SnowTop } from "../../christmas/WorkshopDecor";
import { labelOf, type RingId } from "../../rings/dropTarget";
import { cls } from "../../shared/cls";
import type { PressChip } from "../hooks/useChipPress";
import { categoryForRing, filterCatalog } from "../slots";
import { CATALOG_CATEGORIES, MAX_RING_SLOTS, type CatalogCategory, type CatalogEntry } from "../workshop";
import Icon from "./icons";

// How many show before "Show more"
const PAGE = 24;
// Enough for one row at any width; the row cuts off the rest (.ws-catalog-grid.one-row)
const ROW = 8;

type Category = "all" | CatalogCategory;

type Props = {
  ring: RingId;
  ringName: string;
  slots: string[];
  /** Puts the ring's own formats back; absent while it has them */
  onReset?: () => void;
  onPressChip: PressChip;
};

/**
 * Every format and tool. It starts on the kind the ring is about; All shows one row of each
 * kind, and a search looks through everything. Mounted anew for each ring (its key).
 */
export default function CatalogBrowser({ ring, ringName, slots, onReset, onPressChip }: Props) {
  const [category, setCategory] = useState<Category>(() => categoryForRing(ring));
  const [query, setQuery] = useState("");
  const [showAll, setShowAll] = useState(false);
  const full = slots.length >= MAX_RING_SLOTS;
  const searching = query.trim() !== "";
  const open = (next: Category) => {
    setCategory(next);
    setQuery("");
    setShowAll(false);
  };
  const chips = (items: CatalogEntry[]) =>
    items.map((item) => <Chip key={item.id} item={item} inRing={slots.includes(item.id)} onPress={onPressChip} />);

  const items = filterCatalog(ring, searching ? "all" : category, query);
  const shown = showAll ? items : items.slice(0, PAGE);
  const rest = items.length - shown.length;

  return (
    <section className="ws-card ws-catalog" aria-label="Formats and tools">
      <SnowTop from={310} />
      <div className="ws-card-head">
        <span className="ws-section-label">
          {ringName}
          <span className="ws-count" title={full ? "Take one off, or drag a format onto a slice to replace it" : undefined}>
            {full ? `${slots.length} slices, full` : `${slots.length} of ${MAX_RING_SLOTS} slices`}
          </span>
        </span>
        {onReset && (
          <button type="button" className="ws-btn ws-btn-ghost ws-btn-sm" onClick={onReset} title="Put this ring's own formats back">
            Reset
          </button>
        )}
        <label className="ws-search">
          <Icon name="search" size={13} />
          <input
            type="search"
            placeholder="Search all formats"
            value={query}
            onChange={(e) => {
              setQuery(e.target.value);
              setShowAll(false);
            }}
          />
        </label>
      </div>

      <div className="ws-cat-tabs" role="group" aria-label="Kind">
        {CATALOG_CATEGORIES.map((c) => {
          const active = !searching && category === c.id;
          return (
            <button key={c.id} type="button" className={cls("ws-cat-tab", active && "active")} aria-pressed={active} onClick={() => open(c.id)}>
              {c.label}
            </button>
          );
        })}
      </div>

      {/* A new list starts at its top */}
      <div className="ws-catalog-list" key={searching ? "search" : category}>
        {category === "all" && !searching ? (
          CATALOG_CATEGORIES.map((c) => {
            if (c.id === "all") return null;
            const group = filterCatalog(ring, c.id, "");
            return (
              <div key={c.id} className="ws-catalog-group">
                <div className="ws-catalog-group-head">
                  <span>{c.label}</span>
                  <button type="button" className="ws-link" onClick={() => open(c.id)} aria-label={`See all in ${c.label}`}>
                    See all {group.length} ›
                  </button>
                </div>
                <div className="ws-catalog-grid one-row">{chips(group.slice(0, ROW))}</div>
              </div>
            );
          })
        ) : (
          <>
            <div className="ws-catalog-grid">{chips(shown)}</div>
            {items.length === 0 && <p className="ws-empty">Nothing matches “{query.trim()}”.</p>}
            {rest > 0 && (
              <button type="button" className="ws-more" onClick={() => setShowAll(true)}>
                Show {rest} more
              </button>
            )}
          </>
        )}
      </div>
    </section>
  );
}

/** A name that stands on its own in the list, where "Text 2×" or "Tools" would not */
function nameOf(item: CatalogEntry): { name: string; note?: string } {
  if (item.nav) return { name: item.title.replace(/^Open | Ring$/g, "") };
  const full = labelOf(item.id);
  return full && full !== item.label ? { name: full } : { name: item.label, note: item.sub };
}

function Chip({ item, inRing, onPress }: { item: CatalogEntry; inRing: boolean; onPress: PressChip }) {
  const { name, note } = nameOf(item);
  return (
    <div
      className={cls("ws-cat-chip", inRing && "selected", item.disabled && "disabled")}
      onPointerDown={(e) => onPress(e, item, null)}
      title={
        inRing ? `${item.title}. Click to take it off the ring.` : `${item.title}. Click to add it, or drag it onto a slice.`
      }
    >
      <span className="ws-cat-chip-label">
        {name}
        {note && <small>{note}</small>}
      </span>
      <span className="ws-cat-chip-action">
        <Icon name={inRing ? "check" : "plus"} size={11} />
      </span>
    </div>
  );
}
