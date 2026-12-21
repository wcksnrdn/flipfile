import React, { Suspense, lazy } from "react";
import ReactDOM from "react-dom/client";
import { getCurrentWindow } from "@tauri-apps/api/window";
import App from "./app/App";
import { IS_MAC, IS_WINDOWS } from "./shared/platform";
import { loadUiSize } from "./shared/uiSize";
// Poppins, bundled locally (Latin subset only) so the app looks the same offline
import "@fontsource/poppins/latin-400.css";
import "@fontsource/poppins/latin-500.css";
import "@fontsource/poppins/latin-600.css";

// The summary panel is a second window running this same page (src-tauri/src/summary/window.rs);
// its code only loads there
const SummaryPanel = lazy(() => import("./summary/SummaryPanel"));
const isSummaryPanel = getCurrentWindow().label === "summary";
// The notification bubble likewise (src-tauri/src/toast.rs)
const ToastBubble = lazy(() => import("./toast/ToastBubble"));
const isToast = getCurrentWindow().label === "toast";

// The styles' cue for what is behind the transparent window: native glass on a Mac,
// the bare desktop elsewhere (src/app/styles/base.css)
document.documentElement.dataset.os = IS_MAC ? "mac" : IS_WINDOWS ? "windows" : "linux";

const render = () =>
  ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
    <React.StrictMode>
      {isSummaryPanel ? (
        <Suspense fallback={null}>
          <SummaryPanel />
        </Suspense>
      ) : isToast ? (
        <Suspense fallback={null}>
          <ToastBubble />
        </Suspense>
      ) : (
        <App />
      )}
    </React.StrictMode>,
  );

// The circle's window opens at the ring size (src-tauri/src/ui_size.rs): draw the circle
// at that size from the first frame, so it and its glass never start out at 100%
if (isSummaryPanel || isToast) render();
else loadUiSize().catch(() => {}).finally(render);
