import { useState } from "react";
import { SnowTop } from "../../christmas/WorkshopDecor";
import { cls } from "../../shared/cls";
import { DEVICE_NAME } from "../../shared/platform";
import { languageLabel, MODEL_INFO, percent, sizeLabel, suggested, timeLeft, type ModelStatus } from "../../translate/models";
import type { TranslateModels } from "../../translate/useTranslateModels";

type Props = {
  translate: TranslateModels;
  /** Someone dropped a PDF on Translate without a model: the section asks for attention */
  asked: boolean;
};

/** Translate PDF, the one feature that is downloaded: its models are too large for the app */
export default function TranslateSection({ translate, asked }: Props) {
  const { models } = translate;
  if (models.length === 0) return null;
  const ready = models.some((m) => m.state === "ready");
  const several = models.filter((m) => m.state === "ready").length > 1;
  const best = suggested(models);
  return (
    <section className={cls("ws-card ws-translate", asked && !ready && "asked")} aria-label="Translate PDF">
      <SnowTop from={0} />
      <div className="ws-translate-head">
        <span className="ws-section-label">Translate PDF</span>
        <span className="ws-hint">
          {ready
            ? `Ready to use: Office, then PDF, then Translate. Runs on this ${DEVICE_NAME}, offline.`
            : `An optional download. Choose one; after that it runs on this ${DEVICE_NAME}, offline.`}
        </span>
      </div>
      {ready && translate.choices && (
        <label className="ws-translate-into">
          Translate into
          <select value={translate.choices.language} onChange={(e) => translate.choose({ language: e.target.value })}>
            {translate.choices.languages.map((l) => (
              <option key={l.code} value={l.code}>
                {languageLabel(l)}
              </option>
            ))}
          </select>
        </label>
      )}
      {models.map((m) => (
        <ModelRow
          key={m.id}
          model={m}
          rate={translate.rate(m.id)}
          suggested={!ready && m.id === best}
          used={several ? m.id === translate.choices?.model : null}
          onUse={() => translate.choose({ model: m.id })}
          onDownload={() => translate.download(m.id)}
          onStop={() => translate.stop(m.id)}
          onRemove={() => translate.remove(m.id)}
        />
      ))}
    </section>
  );
}

type RowProps = {
  model: ModelStatus;
  rate: number;
  suggested: boolean;
  /** With both downloaded, whether this one is used; null when there is no choice */
  used: boolean | null;
  onUse: () => void;
  onDownload: () => void;
  onStop: () => void;
  onRemove: () => void;
};

function ModelRow({ model, rate, suggested: best, used, onUse, onDownload, onStop, onRemove }: RowProps) {
  const { state, done, size, error } = model;
  const downloading = state === "downloading";
  const paused = state === "missing" && done > 0;
  const left = timeLeft(size, done, rate);
  return (
    <div className={cls("ws-model", state)}>
      <div className="ws-model-text">
        <span className="ws-model-name">
          {model.name}
          <span className="ws-model-size">{sizeLabel(size)}</span>
          {best && <span className="ws-model-tag">Recommended</span>}
          {state === "ready" && <span className="ws-model-tag ready">{used ? "In use" : "Downloaded"}</span>}
        </span>
        <span className="ws-model-info">{MODEL_INFO[model.id]}</span>
        {!model.fits && state !== "ready" && (
          <span className="ws-model-warn">
            Made for {model.memory} GB of memory; this {DEVICE_NAME} has less, so it may be very slow.
          </span>
        )}
        {(downloading || paused) && (
          <div className="ws-model-progress">
            <div className="ws-model-bar" role="progressbar" aria-valuenow={percent(done, size)} aria-label={`${model.name} download`}>
              <div className="ws-model-fill" style={{ width: `${percent(done, size)}%` }} />
            </div>
            <span className="ws-model-count">
              {sizeLabel(done)} of {sizeLabel(size)}
              {downloading && left && ` · ${left}`}
              {paused && " · paused"}
            </span>
          </div>
        )}
        {error && !downloading && <span className="ws-model-error">{error}</span>}
      </div>
      <div className="ws-model-actions">
        {downloading && (
          <button type="button" className="ws-btn ws-btn-ghost ws-btn-sm" onClick={onStop} title="What is downloaded is kept">
            Pause
          </button>
        )}
        {state === "missing" && (
          <button type="button" className={cls("ws-btn ws-btn-sm", best || paused ? "ws-btn-primary" : "ws-btn-ghost")} onClick={onDownload}>
            {error ? "Try again" : paused ? "Resume" : "Download"}
          </button>
        )}
        {state === "ready" && used === false && (
          <button type="button" className="ws-btn ws-btn-ghost ws-btn-sm" onClick={onUse}>
            Use this
          </button>
        )}
        {(state === "ready" || paused) && <RemoveButton size={state === "ready" ? size : done} onRemove={onRemove} />}
      </div>
    </div>
  );
}

/** Asks once more in place: a large download shouldn't go with one stray click */
function RemoveButton({ size, onRemove }: { size: number; onRemove: () => void }) {
  const [sure, setSure] = useState(false);
  return (
    <button
      type="button"
      className={cls("ws-btn ws-btn-ghost ws-btn-sm", sure && "ws-model-sure")}
      onClick={() => {
        if (sure) onRemove();
        setSure(!sure);
      }}
      onBlur={() => setSure(false)}
      onMouseLeave={() => setSure(false)}
      title={`Frees ${sizeLabel(size)}; it can be downloaded again`}
    >
      {sure ? `Free ${sizeLabel(size)}?` : "Remove"}
    </button>
  );
}
