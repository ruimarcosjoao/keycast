import { createFileRoute } from "@tanstack/react-router";
import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState, type FormEvent } from "react";
import { useSettings } from "../hooks/useSettings";
import { useTheme } from "../hooks/useTheme";
import { t } from "../lib/i18n";
import type { CaptureStatus, Settings } from "../lib/types";

export const Route = createFileRoute("/settings")({ component: SettingsPage });

function SettingsPage() {
  const { settings, save } = useSettings();
  const [draft, setDraft] = useState<Settings>(settings);
  const [status, setStatus] = useState<CaptureStatus | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [saved, setSaved] = useState(false);
  const [busy, setBusy] = useState(false);

  useTheme(draft.theme);

  useEffect(() => {
    setDraft(settings);
  }, [settings]);

  const refreshStatus = useCallback(() => {
    invoke<CaptureStatus>("capture_status")
      .then(setStatus)
      .catch(() => setStatus(null));
  }, []);

  useEffect(() => {
    refreshStatus();
  }, [refreshStatus, settings.enabled]);

  useEffect(() => {
    if (!saved) return;
    const timer = window.setTimeout(() => setSaved(false), 1800);
    return () => window.clearTimeout(timer);
  }, [saved]);

  const set = <K extends keyof Settings>(key: K, value: Settings[K]) => {
    setDraft((current) => ({ ...current, [key]: value }));
  };

  const submit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    setBusy(true);
    setError(null);
    try {
      await save(draft);
      setSaved(true);
      refreshStatus();
    } catch (reason) {
      const message = String(reason);
      setError(
        message.includes("shortcut") ? t.settings.shortcutError : message,
      );
    } finally {
      setBusy(false);
    }
  };

  const openPrivacy = (pane: "accessibility" | "input") => {
    void invoke("open_privacy", { pane }).catch(() => {});
  };

  const macos = status?.platform === "macos";

  return (
    <main className="h-screen overflow-y-auto bg-neutral-50 px-6 py-7 text-neutral-900 dark:bg-neutral-950 dark:text-neutral-100">
      <div className="mx-auto w-full max-w-md">
        <header className="mb-6">
          <div className="flex items-center justify-between gap-3">
            <h1 className="text-xl font-semibold tracking-tight">{t.settings.title}</h1>
            <span className={status?.enabled ? "badge badge-on" : "badge"}>
              {status?.enabled ? t.settings.captureOn : t.settings.captureOff}
            </span>
          </div>
          <p className="mt-1 text-sm text-neutral-500 dark:text-neutral-400">{t.settings.subtitle}</p>
        </header>

        {status?.wayland && (
          <div className="notice notice-warn mb-4">
            <strong>{t.settings.waylandTitle}</strong>
            <p>{t.settings.waylandBody}</p>
          </div>
        )}

        {macos && !status?.accessibility && (
          <div className="notice notice-warn mb-4">
            <strong>{t.settings.accessibilityTitle}</strong>
            <p>{t.settings.accessibilityBody}</p>
            <button type="button" className="btn mt-2" onClick={() => openPrivacy("accessibility")}>
              {t.settings.openSystemSettings}
            </button>
          </div>
        )}

        {macos && !status?.inputMonitoring && (
          <div className="notice notice-warn mb-4">
            <strong>{t.settings.inputTitle}</strong>
            <p>{t.settings.inputBody}</p>
            <button type="button" className="btn mt-2" onClick={() => openPrivacy("input")}>
              {t.settings.openSystemSettings}
            </button>
          </div>
        )}

        {status?.error && !status.wayland && (
          <div className="notice notice-warn mb-4">{t.settings.captureError}</div>
        )}

        <form className="space-y-6" onSubmit={submit}>
          <section className="space-y-4">
            <h2 className="section-title">{t.settings.appearance}</h2>

            <label className="row">
              <span className="label">{t.settings.position}</span>
              <select
                className="select"
                value={draft.position}
                onChange={(event) => set("position", event.target.value as Settings["position"])}
              >
                <option value="bottom-left">{t.settings.bottomLeft}</option>
                <option value="bottom-right">{t.settings.bottomRight}</option>
              </select>
            </label>

            <label className="row">
              <span className="label">{t.settings.mode}</span>
              <select
                className="select"
                value={draft.mode}
                onChange={(event) => set("mode", event.target.value as Settings["mode"])}
              >
                <option value="keys">{t.settings.keys}</option>
                <option value="combos">{t.settings.combos}</option>
                <option value="both">{t.settings.both}</option>
              </select>
            </label>

            <label className="row">
              <span className="label">{t.settings.theme}</span>
              <select
                className="select"
                value={draft.theme}
                onChange={(event) => set("theme", event.target.value as Settings["theme"])}
              >
                <option value="light">{t.settings.light}</option>
                <option value="dark">{t.settings.dark}</option>
                <option value="system">{t.settings.system}</option>
              </select>
            </label>

            <label className="row">
              <span className="label">{t.settings.scale}</span>
              <span className="value">{draft.scale}%</span>
              <input
                className="range"
                type="range"
                min={80}
                max={160}
                step={5}
                value={draft.scale}
                onChange={(event) => set("scale", Number(event.target.value))}
              />
            </label>

            <label className="row">
              <span className="label">{t.settings.opacity}</span>
              <span className="value">{Math.round(draft.opacity * 100)}%</span>
              <input
                className="range"
                type="range"
                min={0.35}
                max={1}
                step={0.01}
                value={draft.opacity}
                onChange={(event) => set("opacity", Number(event.target.value))}
              />
            </label>

          </section>

          <section className="space-y-4">
            <h2 className="section-title">{t.settings.behavior}</h2>

            <label className="row">
              <span className="label">{t.settings.duration}</span>
              <input
                className="input input-narrow"
                type="number"
                min={300}
                max={5000}
                step={100}
                value={draft.durationMs}
                onChange={(event) => set("durationMs", Number(event.target.value))}
              />
            </label>

            <label className="row">
              <span className="label">{t.settings.maxKeys}</span>
              <input
                className="input input-narrow"
                type="number"
                min={1}
                max={12}
                value={draft.maxKeys}
                onChange={(event) => set("maxKeys", Number(event.target.value))}
              />
            </label>

            <label className="row">
              <span className="label">{t.settings.margin}</span>
              <input
                className="input input-narrow"
                type="number"
                min={0}
                max={200}
                value={draft.margin}
                onChange={(event) => set("margin", Number(event.target.value))}
              />
            </label>

            <label className="row">
              <span className="label">{t.settings.hidePlain}</span>
              <input
                type="checkbox"
                className="checkbox"
                checked={draft.hidePlain}
                onChange={(event) => set("hidePlain", event.target.checked)}
              />
            </label>

            <div>
              <label className="row">
                <span className="label">{t.settings.wordMode}</span>
                <input
                  type="checkbox"
                  className="checkbox"
                  checked={draft.wordMode}
                  onChange={(event) => set("wordMode", event.target.checked)}
                />
              </label>
              <span className="hint">{t.settings.wordModeHint}</span>
            </div>

            <label className="block">
              <span className="label">{t.settings.pauseShortcut}</span>
              <input
                className="input mt-1 w-full"
                type="text"
                value={draft.pauseShortcut}
                onChange={(event) => set("pauseShortcut", event.target.value)}
              />
              <span className="hint">{t.settings.shortcutHint}</span>
            </label>
          </section>

          <section className="space-y-4">
            <h2 className="section-title">{t.settings.systemSection}</h2>

            <label className="row">
              <span className="label">{t.settings.monitor}</span>
              <select
                className="select"
                value={draft.monitor}
                onChange={(event) => set("monitor", event.target.value as Settings["monitor"])}
              >
                <option value="cursor">{t.settings.cursor}</option>
                <option value="primary">{t.settings.primary}</option>
              </select>
            </label>

            <label className="row">
              <span className="label">{t.settings.autostart}</span>
              <input
                type="checkbox"
                className="checkbox"
                checked={draft.autostart}
                onChange={(event) => set("autostart", event.target.checked)}
              />
            </label>
          </section>

          {error && <div className="notice notice-error">{error}</div>}

          <div className="flex items-center gap-3">
            <button type="submit" className="btn btn-primary" disabled={busy}>
              {t.settings.save}
            </button>
            {saved && <span className="text-sm text-emerald-600 dark:text-emerald-400">{t.settings.saved}</span>}
          </div>
        </form>

        <section className="mt-8 space-y-3 border-t border-neutral-200 pt-5 dark:border-neutral-800">
          <h2 className="section-title">{t.training.section}</h2>
          <p className="text-sm text-neutral-600 dark:text-neutral-400">{t.training.subtitle}</p>
          <button type="button" className="btn" onClick={() => void invoke("open_training")}>
            {t.training.open}
          </button>
        </section>

        <section className="mt-8 space-y-3 border-t border-neutral-200 pt-5 text-sm dark:border-neutral-800">
          <h2 className="section-title">{t.settings.privacy}</h2>
          <label className="row">
            <span className="label">{t.settings.passwordGuard}</span>
            <input
              type="checkbox"
              className="checkbox"
              checked={draft.passwordGuard}
              onChange={(event) => set("passwordGuard", event.target.checked)}
            />
          </label>
          <p className="hint">{t.settings.passwordGuardHint}</p>
          <p className="text-neutral-600 dark:text-neutral-400">{t.settings.privacyBody}</p>
          <div className="notice">
            <strong>{t.settings.passwordTitle}</strong>
            <p>{t.settings.passwordBody}</p>
          </div>
        </section>

        <section className="mt-6 space-y-2 text-xs text-neutral-500 dark:text-neutral-500">
          <h2 className="section-title">{t.settings.limitations}</h2>
          {status?.platform === "windows" && <p>{t.settings.windowsNote}</p>}
          {status?.platform === "linux" && <p>{t.settings.linuxNote}</p>}
          {macos && <p>{t.settings.macNote}</p>}
        </section>
      </div>
    </main>
  );
}
