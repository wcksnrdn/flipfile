import { useEffect, useRef, useState, type MouseEvent, type PointerEvent as ReactPointerEvent, type ReactNode } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { cls } from "../shared/cls";
import { useEditorDrop } from "../editor/hooks/useEditorDrop";
import { useEditorShortcuts } from "../editor/hooks/useEditorShortcuts";
import { photoName, type PhotoRequest } from "../editor/hooks/usePhoto";
import { moveItem } from "./order";
import "./pages.css";

/** One page in the card: which page of the PDF, turned how far, and whether it stays */
type Page = { index: number; turn: number; removed: boolean; picture: ImageData };

type Props = {
  request: PhotoRequest;
  leaving: boolean;
  /** Another file was dropped on the card */
  onOpen: (path: string) => void;
  sizes: ReactNode;
  onSaved: (output: string) => void;
  onClose: () => void;
  /** The corner grip */
  children?: ReactNode;
};

/** The pages' pictures as pages_open sends them (src-tauri/src/convert/pages.rs) */
function readPages(bytes: ArrayBuffer): Page[] {
  const view = new DataView(bytes);
  const count = view.getUint32(0, true);
  let at = 4 + 8 * count;
  return Array.from({ length: count }, (_, index) => {
    const [width, height] = [view.getUint32(4 + 8 * index, true), view.getUint32(8 + 8 * index, true)];
    const picture = new ImageData(new Uint8ClampedArray(bytes, at, width * height * 4), width, height);
    at += width * height * 4;
    return { index, turn: 0, removed: false, picture };
  });
}

/** Pressing the header (not its controls) moves the borderless window */
const dragWindow = (e: MouseEvent) => {
  if (e.button === 0 && !(e.target as HTMLElement).closest("button, input")) getCurrentWindow().startDragging();
};

/**
 * Office > PDF Tools > Pages: a PDF's pages in a card beside the circle, to put in another
 * order (drag), turn, or leave out; saved as a new PDF next to the original.
 */
export default function PagesPanel({ request, leaving, onOpen, sizes, onSaved, onClose, children }: Props) {
  const [pages, setPages] = useState<Page[] | null>(null);
  const [error, setError] = useState<string>();
  const [saving, setSaving] = useState(false);
  const [dragging, setDragging] = useState<number | null>(null);
  const dropping = useEditorDrop(onOpen);
  const name = photoName(request.path);

  useEffect(() => {
    let current = true;
    invoke<ArrayBuffer>("pages_open", { path: request.path }).then(
      (bytes) => current && setPages(readPages(bytes)),
      (e) => current && setError(String(e))
    );
    return () => {
      current = false;
    };
  }, [request]);

  const kept = pages?.filter((p) => !p.removed) ?? [];
  const changed = !!pages && pages.some((p, i) => p.index !== i || p.turn !== 0 || p.removed);

  const save = async () => {
    if (!pages || !changed || kept.length === 0 || saving) return;
    setSaving(true);
    try {
      const output = await invoke<string>("pages_save", { path: request.path, pages: kept.map(({ index, turn }) => ({ index, turn })) });
      onSaved(output);
    } catch (e) {
      setError(String(e));
    } finally {
      setSaving(false);
    }
  };
  useEditorShortcuts({ onEscape: onClose, onSave: () => void save() });

  const update = (slot: number, change: (page: Page) => Page) =>
    setPages((all) => all && all.map((page, i) => (i === slot ? change(page) : page)));

  // Dragging a page: it takes the place of the page under the pointer as it moves
  const startDrag = (slot: number, e: ReactPointerEvent) => {
    if (e.button !== 0 || (e.target as HTMLElement).closest("button")) return;
    e.preventDefault();
    let from = slot;
    setDragging(from);
    const move = (ev: PointerEvent) => {
      const over = document.elementFromPoint(ev.clientX, ev.clientY)?.closest<HTMLElement>("[data-slot]");
      const to = over ? Number(over.dataset.slot) : NaN;
      if (Number.isInteger(to) && to !== from) {
        const at = from;
        setPages((all) => all && moveItem(all, at, to));
        from = to;
        setDragging(to);
      }
    };
    const end = () => {
      setDragging(null);
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", end);
      window.removeEventListener("pointercancel", end);
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", end);
    window.addEventListener("pointercancel", end);
  };

  const left = pages ? pages.length - kept.length : 0;
  const detail = pages
    ? `${pages.length} ${pages.length === 1 ? "page" : "pages"}${left ? ` · ${left} left out` : ""}`
    : error
      ? "Could not be opened"
      : "Opening…";

  return (
    <section className={cls("workshop glass ed pg", leaving && "leaving")} aria-label="Pages">
      <header className="ws-header ed-header" onMouseDown={dragWindow}>
        <div className="ws-title-group ed-title-group">
          <div className="ws-title-row">
            <h2 className="ws-title">Pages</h2>
            <span className="ws-badge-pill ed-file" title={name}>
              <span className="ed-file-name">{name}</span>
            </span>
          </div>
          <span className="ws-subtitle ed-detail">{detail}</span>
        </div>
        <div className="ws-header-actions">
          {sizes}
          <button type="button" className="ws-btn ws-btn-ghost" onClick={onClose} title="Close (Esc)">
            Done
          </button>
          <button
            type="button"
            className="ws-btn ws-btn-primary"
            onClick={() => void save()}
            disabled={!changed || kept.length === 0 || saving}
            title="Save as a new PDF next to the original (⌘S / Ctrl+S)"
          >
            {saving ? "Saving…" : "Save"}
          </button>
        </div>
      </header>

      <div className={cls("pg-body", dropping && "dropping")}>
        {pages ? (
          <>
            <p className="pg-hint">Drag pages into another order · ↻ turns a page · × leaves it out</p>
            {error && <p className="pg-error">{error}</p>}
            <div className="pg-grid">
              {pages.map((page, slot) => (
                <div
                  key={page.index}
                  data-slot={slot}
                  className={cls("pg-card", page.removed && "removed", dragging === slot && "dragging")}
                  onPointerDown={(e) => startDrag(slot, e)}
                >
                  <div className="pg-thumb">
                    <Thumbnail picture={page.picture} turn={page.turn} />
                  </div>
                  <div className="pg-bar">
                    <span className="pg-number">{page.index + 1}</span>
                    <button
                      type="button"
                      className="pg-tool"
                      onClick={() => update(slot, (p) => ({ ...p, turn: (p.turn + 90) % 360 }))}
                      title="Turn a quarter clockwise"
                      aria-label={`Turn page ${page.index + 1}`}
                      disabled={page.removed}
                    >
                      ↻
                    </button>
                    <button
                      type="button"
                      className="pg-tool"
                      onClick={() => update(slot, (p) => ({ ...p, removed: !p.removed }))}
                      title={page.removed ? "Keep this page" : "Leave this page out"}
                      aria-label={page.removed ? `Keep page ${page.index + 1}` : `Leave out page ${page.index + 1}`}
                      aria-pressed={page.removed}
                    >
                      {page.removed ? "↺" : "×"}
                    </button>
                  </div>
                </div>
              ))}
            </div>
          </>
        ) : (
          <div className="pg-empty">
            {error ? (
              <>
                <span className="ed-empty-title">This PDF could not be opened</span>
                <span className="ed-empty-hint">{error}</span>
                <span className="ed-empty-hint">Drop another PDF here to arrange its pages.</span>
              </>
            ) : (
              <>
                <span className="ed-spinner" aria-hidden="true" />
                <span className="ed-empty-hint">Opening {name}…</span>
              </>
            )}
          </div>
        )}
      </div>
      {children}
    </section>
  );
}

/** A page's picture, turned as it will be saved, fitted in its box */
function Thumbnail({ picture, turn }: { picture: ImageData; turn: number }) {
  const ref = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const canvas = ref.current;
    if (!canvas) return;
    canvas.width = picture.width;
    canvas.height = picture.height;
    canvas.getContext("2d")?.putImageData(picture, 0, 0);
  }, [picture]);
  // Turned sideways, it is fitted the other way round (pg-canvas.sideways)
  return (
    <canvas
      ref={ref}
      className={cls("pg-canvas", turn % 180 !== 0 && "sideways")}
      style={{ transform: `rotate(${turn}deg)` }}
      aria-hidden="true"
    />
  );
}
