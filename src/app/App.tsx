import { useCallback, useState, type CSSProperties } from "react";
import { invoke } from "@tauri-apps/api/core";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { CORE_OPEN_SCALE, CORE_SIZE, STAGE_SIZE } from "../rings/dropTarget";
import { DEBUG_DROP, DebugOverlay } from "../debug/DebugOverlay";
import EditorPanel from "../editor/EditorPanel";
import PasswordDialog, { type PasswordRequest } from "../password/PasswordDialog";
import { photoName } from "../editor/hooks/usePhoto";
import { useTranslateModels } from "../translate/useTranslateModels";
import UpdateDialog from "../update/UpdateDialog";
import WorkshopPanel from "../workshop/WorkshopPanel";
import { PDF_PAGES, PDF_TRANSLATE, PHOTO_EDITOR } from "../workshop/workshop";
import SantaHat from "../christmas/SantaHat";
import { ChristmasContext, isChristmas } from "../christmas/season";
import ChipDragGhost from "./components/ChipDragGhost";
import CoreDisc from "./components/CoreDisc";
import RingSvg from "./components/RingSvg";
import { useAltPresets } from "./hooks/useAltPresets";
import { useAiSupport, useSettingsSummary } from "./hooks/useBackendSettings";
import { useBackgroundStatus } from "./hooks/useBackgroundStatus";
import { useChipDrag } from "./hooks/useChipDrag";
import { useClipboardPaste } from "./hooks/useClipboardPaste";
import { useCompressEstimates } from "./hooks/useCompressEstimates";
import { useConversion } from "./hooks/useConversion";
import { useCoreAnchor } from "./hooks/useCoreAnchor";
import { useCoreGestures } from "./hooks/useCoreGestures";
import { useEditor } from "./hooks/useEditor";
import { useFileDrop } from "./hooks/useFileDrop";
import { useKeyboardShortcuts } from "./hooks/useKeyboardShortcuts";
import { useNativeGlass } from "./hooks/useNativeGlass";
import { useLook } from "./hooks/useLook";
import { useRingNavigation } from "./hooks/useRingNavigation";
import { useRingPointer } from "./hooks/useRingPointer";
import { useRoomDwellTime } from "./hooks/useRoomDwell";
import { useRingSelection } from "./hooks/useRingSelection";
import { useScaleFactor } from "./hooks/useScaleFactor";
import { useStatus } from "./hooks/useStatus";
import { useUiSize } from "./hooks/useUiSize";
import { useUpdater } from "./hooks/useUpdater";
import { useWorkshop } from "./hooks/useWorkshop";
import { useWorkspaces } from "./hooks/useWorkspaces";
import { STATUS_CLEAR_MS } from "./lib/constants";
import { coreText } from "./lib/coreText";
import { GLASS_OPEN, sendGlass } from "./lib/glass";
import type { Execute } from "./lib/types";
import "./styles/index.css";
import "../christmas/christmas.css";

const STAGE_STYLE = {
  "--stage": `${STAGE_SIZE}px`,
  "--core": `${CORE_SIZE}px`,
  "--core-open-scale": CORE_OPEN_SCALE,
} as CSSProperties;

export default function App() {
  // Backend state and services
  const { status, ...statusActions } = useStatus();
  const updater = useUpdater();
  const aiSupported = useAiSupport();
  const settingsSummary = useSettingsSummary();
  const scale = useScaleFactor();
  useBackgroundStatus(statusActions);

  // The rings and what is in hand
  const { coreRef, coreCenter } = useCoreAnchor();
  const workspaces = useWorkspaces();
  const translate = useTranslateModels();
  const nav = useRingNavigation(workspaces.active, aiSupported, translate.supported);
  const [roomDwell, setRoomDwell] = useRoomDwellTime();
  const selection = useRingSelection({ nav, coreCenter, scale, roomDwell });
  const workshop = useWorkshop({ workspaces, nav, clearHover: () => selection.setHovered(null) });
  const editor = useEditor();
  // A PDF was dropped on Translate before any model was downloaded
  const [translateAsked, setTranslateAsked] = useState(false);
  const onTranslateSeen = useCallback(() => setTranslateAsked(false), []);
  const { chipDrag, startChipDrag } = useChipDrag({
    workspace: workspaces.active,
    ringToEdit: workshop.ringToEdit,
    nav,
    coreCenter,
    setHovered: selection.setHovered,
    setSlots: workspaces.setSlots,
  });

  // The ring is open while dragging files in, choosing a format for a paste, or editing in the Workshop.
  const open = selection.dragging || selection.picking !== null || workshop.open;
  const aiming = open && !workshop.open;

  const nativeGlass = useNativeGlass({ coreCenter, open, panelOpen: workshop.open || editor.open });
  const [look, setLook] = useLook();
  const christmas = isChristmas(look.theme);
  const [uiSize, setUiSize] = useUiSize();
  const { estimates, sliceSub } = useCompressEstimates({
    enabled: aiming,
    ring: nav.built.rings[nav.ringId],
    getPaths: selection.getPaths,
  });

  // Input: drag & drop, paste-and-click, Option/Alt, keyboard, the core itself
  // Locking an archive, or opening a locked one, asks for a password first
  const [passwordRequest, setPasswordRequest] = useState<PasswordRequest | null>(null);
  const convert = useConversion(statusActions, setPasswordRequest);
  // The Edit slice opens the photo in the Photo Editor, and Pages a PDF's pages in the
  // same card; every other one converts
  const execute: Execute = (paths, format, toDownloads, preset) => {
    // Translate is downloaded in the Workshop first
    if (format === PDF_TRANSLATE && !translate.models.some((m) => m.state === "ready")) {
      setTranslateAsked(true);
      if (!workshop.open) workshop.toggle(true);
      return;
    }
    if (format !== PHOTO_EDITOR && format !== PDF_PAGES) return convert(paths, format, toDownloads, preset);
    if (workshop.open) workshop.toggle(false, true);
    editor.openPhoto(paths[0], toDownloads);
  };
  const paste = useClipboardPaste(selection, statusActions);
  // While the Photo Editor is open, a photo dropped on the window opens in it instead
  useFileDrop({ selection, scale, execute, enabled: !editor.open });
  useAltPresets({ enabled: aiming, nav, selection });
  useKeyboardShortcuts({
    onQuit: () => invoke("quit_app"),
    // The Photo Editor has its own shortcuts (src/editor/hooks/useEditorShortcuts.ts)
    onToggleWorkshop: () => {
      if (!editor.open) workshop.toggle();
    },
    onPaste: () => {
      if (!editor.open && !selection.dragging && status?.tone !== "busy") paste();
    },
    onEscape: () => {
      if (editor.open) return;
      if (workshop.open) workshop.toggle(false);
      // A running conversion stops (src-tauri/src/convert/process.rs)
      else if (!open && status?.tone === "busy" && !status.ai) {
        statusActions.update((s) => (s?.tone === "busy" ? { ...s, title: "Stopping" } : s));
        invoke("cancel_conversion").catch(() => {});
      } else selection.closeRing();
    },
  });
  const pointer = useRingPointer({
    coreRef,
    coreCenter,
    nav,
    selection,
    workshop,
    workspace: workspaces.active,
    chipDragging: chipDrag !== null,
    execute,
  });
  const coreGestures = useCoreGestures({
    onClick: () => {
      const first = status?.outputs?.[0];
      // Clicking the center cancels a paste, like dropping on it
      if (selection.picking) selection.closeRing();
      else if (status?.ai) invoke("summary_show").catch(() => {});
      else if (first) revealItemInDir(first).catch(() => {});
    },
    onContextMenu: () => {
      if (!editor.open) workshop.toggle();
    },
  });

  const text = coreText({
    open,
    dragging: selection.dragging,
    picking: selection.picking,
    workshopOpen: workshop.open,
    chipDrag,
    ringId: nav.ringId,
    rings: nav.built.rings,
    hovered: selection.hovered,
    waiting: selection.waiting,
    preset: selection.preset,
    estimates,
    fileCount: selection.fileCount,
    mergeable: selection.mergeable,
    settingsSummary,
    activeWorkspace: workspaces.active,
    status,
    editing: editor.request && photoName(editor.request.path),
  });
  const busy = !open && status?.tone === "busy";
  const aiBusy = busy && !!status?.ai;

  return (
    <main
      className={[
        selection.picking && selection.hovered && "pick-ready",
        // (kept until the panel has left and the window has shrunk)
        (workshop.open || workshop.panel !== "hidden") && "workshop-open",
        editor.open && "editor-open",
      ]
        .filter(Boolean)
        .join(" ")}
      onMouseMove={pointer.onMouseMove}
      onClick={pointer.onClick}
    >
      <div className="stage-box" style={STAGE_STYLE}>
        <div className={`stage ${open ? "open" : ""} ${nativeGlass ? "native" : ""}`}>
          <RingSvg
            rings={nav.ringList}
            paths={nav.built.paths}
            current={nav.ringId}
            hovered={selection.hovered}
            waiting={selection.waiting?.id ?? null}
            preset={selection.preset}
            subOf={sliceSub}
            snowy={christmas}
          />
          <CoreDisc
            coreRef={coreRef}
            text={text}
            open={open}
            tone={!open && status ? status.tone : ""}
            waiting={selection.waiting?.id ?? null}
            roomDwell={roomDwell}
            busy={busy}
            aiBusy={aiBusy}
            progress={busy ? status?.progress : undefined}
            clickable={!open && (!!status?.outputs?.length || !!status?.ai)}
            chipOnCore={chipDrag?.targetSlice === "core"}
            gestures={coreGestures}
            onOpenWorkshop={() => workshop.toggle(true)}
            snowGlobe={christmas}
          />
          {christmas && <SantaHat />}
        </div>
      </div>

      {workshop.panel !== "hidden" && (
        <ChristmasContext value={christmas}>
          <WorkshopPanel
            leaving={workshop.panel === "leaving"}
            state={workspaces.state}
            activeWorkspace={workspaces.active}
            editingRing={workshop.editingRing}
            {...workshop.panelHandlers}
            onStartChipDrag={startChipDrag}
            onWindowResized={() => sendGlass(coreCenter(), GLASS_OPEN).catch(() => {})}
            onCheckUpdate={updater.checkNow}
            onClose={() => workshop.toggle(false)}
            native={nativeGlass}
            look={nativeGlass ? { value: look, onChange: setLook } : undefined}
            size={uiSize}
            onSize={setUiSize}
            roomDwell={roomDwell}
            onRoomDwell={setRoomDwell}
            translate={translate}
            translateAsked={translateAsked}
            onTranslateSeen={onTranslateSeen}
          />
        </ChristmasContext>
      )}

      {editor.request && editor.panel !== "hidden" && (
        <EditorPanel
          request={editor.request}
          leaving={editor.panel === "leaving"}
          onOpen={(path) => editor.openPhoto(path, false)}
          onWindowResized={editor.onWindowResized}
          // The circle beside the editor says so; clicking it shows the file
          onSaved={(output) =>
            statusActions.show({ title: "Saved", hint: photoName(output), tone: "ok", outputs: [output] }, STATUS_CLEAR_MS.result)
          }
          onClose={editor.close}
        />
      )}

      {chipDrag && <ChipDragGhost drag={chipDrag} />}

      <UpdateDialog {...updater.dialogProps} />

      {passwordRequest && (
        <PasswordDialog
          key={passwordRequest.id}
          request={passwordRequest}
          onDone={() => {
            setPasswordRequest(null);
            if (status?.title === "Password") statusActions.show(null);
          }}
        />
      )}

      {DEBUG_DROP && <DebugOverlay info={selection.debugInfo} />}
    </main>
  );
}
