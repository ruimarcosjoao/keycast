import { createFileRoute } from "@tanstack/react-router";
import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import { VirtualKeyboard } from "../components/VirtualKeyboard";
import { useSettings } from "../hooks/useSettings";
import { useTheme } from "../hooks/useTheme";
import { t } from "../lib/i18n";
import {
  TEXT_LIMIT_MS,
  TRAINING_TEXT,
  charToCode,
  computeStats,
  formatTime,
} from "../lib/training";
import type { CaptureStatus } from "../lib/types";

export const Route = createFileRoute("/training")({ component: TrainingPage });

function TrainingPage() {
  const { settings } = useSettings();
  useTheme(settings.theme);

  const [platform, setPlatform] = useState<CaptureStatus["platform"]>("linux");
  const [text, setText] = useState(TRAINING_TEXT);
  const [draft, setDraft] = useState(TRAINING_TEXT);
  const [editorOpen, setEditorOpen] = useState(false);
  const [index, setIndex] = useState(0);
  const [errors, setErrors] = useState(0);
  const [startedAt, setStartedAt] = useState<number | null>(null);
  const [elapsed, setElapsed] = useState(0);
  const [finished, setFinished] = useState(false);
  const [completed, setCompleted] = useState(false);
  const [pressed, setPressed] = useState<Set<string>>(new Set());
  const [wrong, setWrong] = useState(false);
  const wrongTimer = useRef<number | null>(null);

  useEffect(() => {
    invoke<CaptureStatus>("capture_status")
      .then((status) => setPlatform(status.platform))
      .catch(() => {});
  }, []);

  useEffect(() => {
    if (startedAt === null || finished) return;
    const timer = window.setInterval(() => {
      const ms = Date.now() - startedAt;
      if (ms >= TEXT_LIMIT_MS) {
        setElapsed(TEXT_LIMIT_MS);
        setFinished(true);
        setCompleted(false);
      } else {
        setElapsed(ms);
      }
    }, 100);
    return () => window.clearInterval(timer);
  }, [startedAt, finished]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const target = event.target as HTMLElement | null;
      if (target && (target.tagName === "TEXTAREA" || target.tagName === "INPUT")) return;
      setPressed((previous) => {
        const next = new Set(previous);
        next.add(event.code);
        return next;
      });
      if (finished || event.repeat) return;
      if (event.key === "Tab" || event.key === " " || event.key === "Backspace") {
        event.preventDefault();
      }
      if (event.key === "Backspace") {
        setIndex((current) => Math.max(0, current - 1));
        return;
      }
      if (event.key.length !== 1) return;

      const started = startedAt ?? Date.now();
      if (startedAt === null) setStartedAt(started);
      const expected = text[index];
      const typed = event.key;
      const matches =
        typed === expected ||
        (expected >= "a" && expected <= "z" && typed.toLowerCase() === expected);

      if (matches) {
        const next = index + 1;
        setIndex(next);
        setWrong(false);
        if (next >= text.length) {
          setElapsed(started ? Date.now() - started : 0);
          setFinished(true);
          setCompleted(true);
        }
      } else {
        setErrors((value) => value + 1);
        setWrong(true);
        if (wrongTimer.current) window.clearTimeout(wrongTimer.current);
        wrongTimer.current = window.setTimeout(() => setWrong(false), 220);
      }
    };

    const onKeyUp = (event: KeyboardEvent) => {
      setPressed((previous) => {
        const next = new Set(previous);
        next.delete(event.code);
        return next;
      });
    };

    window.addEventListener("keydown", onKeyDown);
    window.addEventListener("keyup", onKeyUp);
    return () => {
      window.removeEventListener("keydown", onKeyDown);
      window.removeEventListener("keyup", onKeyUp);
    };
  }, [finished, index, startedAt, text]);

  const stats = computeStats(index, errors, elapsed);
  const expectedCode = finished ? null : charToCode(text[index]);

  const restart = () => {
    setIndex(0);
    setErrors(0);
    setStartedAt(null);
    setElapsed(0);
    setFinished(false);
    setCompleted(false);
    setWrong(false);
    setPressed(new Set());
  };

  const openEditor = () => {
    setDraft(text);
    setEditorOpen(true);
  };

  const applyText = () => {
    const normalized = draft.replace(/\s+/g, " ").trim();
    setText(normalized || TRAINING_TEXT);
    setEditorOpen(false);
    restart();
  };

  return (
    <main className="training-page h-screen overflow-y-auto">
      <div className="mx-auto max-w-6xl">
        <header className="training-header">
          <div>
            <h1 className="training-title">{t.training.title}</h1>
            <p className="training-subtitle">{t.training.subtitle}</p>
            <div className="training-actions">
              <button type="button" className="btn" onClick={openEditor}>
                {t.training.changeText}
              </button>
              <button type="button" className="btn" onClick={restart}>
                {t.training.restart}
              </button>
            </div>
          </div>
          <div className="training-stats">
            <span>
              <strong>{formatTime(elapsed)}</strong>
              {t.training.time}
            </span>
            <span>
              <strong>{stats.wpm}</strong>
              {t.training.wpm}
            </span>
            <span>
              <strong>{stats.accuracy}%</strong>
              {t.training.accuracy}
            </span>
            <span>
              <strong>{errors}</strong>
              {t.training.errors}
            </span>
          </div>
        </header>

        {editorOpen && (
          <div className="training-editor">
            <textarea
              autoFocus
              value={draft}
              aria-label={t.training.textLabel}
              placeholder={t.training.textPlaceholder}
              onChange={(event) => setDraft(event.target.value)}
            />
            <div className="training-editor-actions">
              <button type="button" className="btn btn-primary" onClick={applyText}>
                {t.training.useText}
              </button>
              <button type="button" className="btn" onClick={() => setEditorOpen(false)}>
                {t.training.cancel}
              </button>
            </div>
          </div>
        )}

        <p className="training-text max-w-6xl">
          {text.split("").map((char, position) => {
            const classes = ["training-char"];
            if (position < index) classes.push("done");
            else if (position === index && !finished) classes.push("current");
            else classes.push("todo");
            if (position === index && wrong) classes.push("wrong");
            return (
              <span key={position} className={classes.join(" ")}>
                {char === " " ? "\u00A0" : char}
              </span>
            );
          })}
        </p>

        {!startedAt && !finished && <p className="training-hint">{t.training.hint}</p>}

        {finished && (
          <div className="training-summary">
            <div>
              <h2>{completed ? t.training.complete : t.training.timeUp}</h2>
              <p>{t.training.summary}</p>
            </div>
            <div className="summary-grid">
              <span>
                <strong>{stats.wpm}</strong>
                {t.training.wpm}
              </span>
              <span>
                <strong>{stats.accuracy}%</strong>
                {t.training.accuracy}
              </span>
              <span>
                <strong>{index}</strong>
                {t.training.chars}
              </span>
              <span>
                <strong>{errors}</strong>
                {t.training.errors}
              </span>
            </div>
            <button type="button" className="btn btn-primary" onClick={restart}>
              {t.training.restart}
            </button>
          </div>
        )}

        <VirtualKeyboard platform={platform} pressed={pressed} expected={expectedCode} />
      </div>
    </main>
  );
}
