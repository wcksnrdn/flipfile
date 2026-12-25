import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useTauriEvent } from "../shared/tauri";
import { setTranslateSupport } from "../workshop/workshop";
import { nextSpeed, setTranslateTarget, systemLanguage, type Choices, type ModelStatus, type Speed } from "./models";

const errorText = (e: unknown) => (typeof e === "string" ? e : e instanceof Error ? e.message : "Something went wrong");

/** The translation models: which are here, and downloads as they go on, also while the
 *  Workshop is closed (src-tauri/src/translate/models.rs) */
export function useTranslateModels() {
  const [models, setModels] = useState<ModelStatus[]>([]);
  const [supported, setSupported] = useState(true);
  // What a click could not do (no disk space); the backend tells the rest
  const [refused, setRefused] = useState<Record<string, string>>({});
  const [speeds, setSpeeds] = useState<Record<string, Speed>>({});
  const measured = useRef<Record<string, Speed>>({});

  const update = useCallback((list: ModelStatus[]) => {
    const now = Date.now();
    measured.current = Object.fromEntries(
      list.filter((m) => m.state === "downloading").map((m) => [m.id, nextSpeed(measured.current[m.id], m.done, now)])
    );
    setSpeeds(measured.current);
    // (an empty list: the engine can't run on this computer)
    setTranslateSupport(list.length > 0);
    setSupported(list.length > 0);
    setModels(list);
  }, []);

  useEffect(() => {
    invoke<ModelStatus[]>("translate_models").then(update).catch(() => {});
  }, [update]);
  useTauriEvent<ModelStatus[]>("translate-models", update);

  const [choices, setChoices] = useState<Choices | null>(null);
  const choose = useCallback((change: { language?: string; model?: string }) => {
    invoke<Choices>("translate_choose", { system: systemLanguage(navigator.language), ...change })
      .then((c) => {
        setTranslateTarget(c.languages.find((l) => l.code === c.language)?.name ?? null);
        setChoices(c);
      })
      .catch(() => {});
  }, []);
  // (again when a model arrives or goes: it decides which one is used)
  const ready = models.filter((m) => m.state === "ready").map((m) => m.id).join();
  useEffect(() => choose({}), [choose, ready]);

  const act = (command: string, id: string) => {
    setRefused(({ [id]: _, ...rest }) => rest);
    invoke(command, { id }).catch((e) => setRefused((prev) => ({ ...prev, [id]: errorText(e) })));
  };

  return {
    supported,
    models: models.map((m) => ({ ...m, error: refused[m.id] ?? m.error })),
    choices,
    choose,
    rate: (id: string) => speeds[id]?.rate ?? 0,
    download: (id: string) => act("translate_download", id),
    stop: (id: string) => act("translate_stop", id),
    remove: (id: string) => act("translate_remove", id),
  };
}

export type TranslateModels = ReturnType<typeof useTranslateModels>;
