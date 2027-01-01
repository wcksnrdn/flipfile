import { useEffect, useRef, useState } from "react";
import { usePanelGlass } from "../app/hooks/usePanelGlass";
import { useChristmas } from "../christmas/season";
import { WorkshopDecor } from "../christmas/WorkshopDecor";
import type { Look } from "../app/lib/look";
import type { UiSize } from "../shared/uiSize";
import type { RingId } from "../rings/dropTarget";
import { cls } from "../shared/cls";
import type { TranslateModels } from "../translate/useTranslateModels";
import CatalogBrowser from "./components/CatalogBrowser";
import ProfilesPage from "./components/ProfilesPage";
import RingLook from "./components/RingLook";
import { RoomPicker, RoomRings } from "./components/RoomPicker";
import SlotWorkbench from "./components/SlotWorkbench";
import TranslateSection from "./components/TranslateSection";
import WorkshopHeader from "./components/WorkshopHeader";
import WorkshopTabs, { tabButtonId, type Tab, type TabId } from "./components/WorkshopTabs";
import { useChipPress } from "./hooks/useChipPress";
import { useWindowResize } from "./hooks/useWindowResize";
import { isDefaultLayout, removeSlot, toggleSlot } from "./slots";
import {
  editableRing,
  getSlotsForRing,
  ringName,
  type CatalogEntry,
  type WorkspaceConfig,
  type WorkspacesState,
} from "./workshop";
import "./styles/index.css";

type Props = {
  state: WorkspacesState;
  activeWorkspace: WorkspaceConfig;
  editingRing: RingId;
  onSelectWorkspace: (id: string) => void;
  onCreateWorkspace: (name: string) => void;
  onDeleteWorkspace: (id: string) => void;
  onSetMode: (mode: WorkspaceConfig["mode"]) => void;
  onSelectEditingRing: (ringId: RingId) => void;
  onUpdateSlots: (ringId: RingId, slots: string[]) => void;
  onResetRing: (ringId: RingId) => void;
  onStartChipDrag: (item: CatalogEntry, fromSlotIndex: number | null, clientX: number, clientY: number) => void;
  onWindowResized: () => void;
  onCheckUpdate?: () => void;
  onClose: () => void;
  /** Native glass is behind the circle (macOS): the card gets its own and a lighter tint */
  native?: boolean;
  /** The glass look; only where the ring has native glass (macOS) */
  look?: { value: Look; onChange: (look: Look) => void };
  /** The interface size (every platform) */
  size: UiSize;
  onSize: (size: UiSize) => void;
  /** How long to point at a room before it opens, in ms */
  roomDwell: number;
  onRoomDwell: (ms: number) => void;
  /** Translate PDF's models, and whether a drop asked for them */
  translate: TranslateModels;
  translateAsked: boolean;
  /** Its page is open: the ask is dealt with */
  onTranslateSeen: () => void;
  /** On its way out, before the window shrinks (panel-out in styles/motion.css) */
  leaving?: boolean;
};

/** The Ring Workshop, beside the circle, in pages: the ring and its catalog, profiles, the look, and Translate */
export default function WorkshopPanel({
  state,
  activeWorkspace,
  editingRing,
  onSelectWorkspace,
  onCreateWorkspace,
  onDeleteWorkspace,
  onSetMode,
  onSelectEditingRing,
  onUpdateSlots,
  onResetRing,
  onStartChipDrag,
  onWindowResized,
  onCheckUpdate,
  onClose,
  native = false,
  look,
  size,
  onSize,
  roomDwell,
  onRoomDwell,
  translate,
  translateAsked,
  onTranslateSeen,
  leaving = false,
}: Props) {
  const christmas = useChristmas();
  const cardRef = useRef<HTMLElement>(null);
  usePanelGlass(cardRef, native);
  const ring = editableRing(activeWorkspace.mode, editingRing);
  const slots = getSlotsForRing(activeWorkspace, ring);
  const resize = useWindowResize(onWindowResized);

  const updateSlots = (next: string[] | null) => next && onUpdateSlots(ring, next);
  const pressChip = useChipPress({
    onDragStart: onStartChipDrag,
    onClick: (item) => updateSlots(toggleSlot(slots, item.id)),
  });

  const rooms = activeWorkspace.mode === "rooms";
  const [tab, setTab] = useState<TabId>("ring");
  // A drop on Translate without a model opens its page (also when the Workshop already is open)
  const [asked, setAsked] = useState(false);
  if (translateAsked && !(asked && tab === "translate")) {
    setAsked(true);
    setTab("translate");
  }
  useEffect(() => {
    if (translateAsked) onTranslateSeen();
  }, [translateAsked, onTranslateSeen]);

  const { models } = translate;
  const tabs: Tab[] = [
    { id: "ring", label: "Ring" },
    { id: "profiles", label: "Profiles" },
    { id: "look", label: "Look" },
  ];
  // Only where the translation engine runs
  if (models.length > 0) {
    tabs.push({ id: "translate", label: "Translate", dot: models.some((m) => m.state === "downloading") });
  }
  const page = tabs.some((t) => t.id === tab) ? tab : "ring";

  return (
    <section ref={cardRef} className={cls("workshop glass", native && "native", leaving && "leaving")} aria-label="Ring Workshop">
      {christmas && <WorkshopDecor />}
      <WorkshopHeader
        profile={activeWorkspace.name}
        onProfile={() => setTab("profiles")}
        sizePreset={resize.preset}
        onSizePreset={resize.applyPreset}
        onCheckUpdate={onCheckUpdate}
        onClose={onClose}
      />
      <WorkshopTabs tabs={tabs} current={page} onSelect={setTab} />

      {/* Each page fits the card; what doesn't on a small one scrolls (the catalog by itself) */}
      <div key={page} className="ws-page" role="tabpanel" aria-labelledby={tabButtonId(page)}>
        {page === "ring" && (
          <>
            {rooms && <RoomPicker editing={editingRing} onSelect={onSelectEditingRing} />}
            <SlotWorkbench slots={slots} onRemove={(index) => updateSlots(removeSlot(slots, index))} onPressChip={pressChip}>
              {rooms && <RoomRings editing={editingRing} onSelect={onSelectEditingRing} />}
            </SlotWorkbench>
            <CatalogBrowser
              key={ring}
              ring={ring}
              ringName={rooms ? ringName(editingRing) : activeWorkspace.name}
              slots={slots}
              onReset={isDefaultLayout(ring, slots) ? undefined : () => onResetRing(ring)}
              onPressChip={pressChip}
            />
          </>
        )}
        {page === "profiles" && (
          <ProfilesPage
            state={state}
            active={activeWorkspace}
            onSelect={onSelectWorkspace}
            onCreate={onCreateWorkspace}
            onDelete={onDeleteWorkspace}
            onSetMode={onSetMode}
          />
        )}
        {page === "look" && (
          <RingLook look={look} size={size} onSize={onSize} roomDwell={roomDwell} onRoomDwell={onRoomDwell} />
        )}
        {page === "translate" && <TranslateSection translate={translate} asked={asked} />}
      </div>

      <div className="ws-resize-grip" onPointerDown={resize.onGripDown} title="Drag corner to resize window">
        <svg width="14" height="14" viewBox="0 0 14 14" aria-hidden="true">
          <path d="M12 3L3 12M12 7L7 12M12 11L11 12" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" />
        </svg>
      </div>
    </section>
  );
}
