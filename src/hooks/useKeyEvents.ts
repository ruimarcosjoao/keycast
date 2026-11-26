import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import type { DisplayKey, HistoryItem, OverlayState } from "../lib/types";

export type VisibleItem = HistoryItem & { leaving?: boolean };

const FADE_MS = 140;
const TICK_MS = 80;

export function useKeyEvents(durationMs: number) {
  const [items, setItems] = useState<VisibleItem[]>([]);
  const [held, setHeld] = useState<DisplayKey[]>([]);

  useEffect(() => {
    const unlisten = listen<OverlayState>("overlay-state", (event) => {
      setHeld(event.payload.held);
      setItems((previous) => {
        const next = new Map(previous.map((item) => [item.id, item]));
        for (const incoming of event.payload.items) {
          const old = next.get(incoming.id);
          next.set(incoming.id, { ...incoming, leaving: old?.leaving ?? false });
        }
        return [...next.values()].sort((a, b) => a.timestamp - b.timestamp);
      });
    });
    return () => {
      void unlisten.then((off) => off());
    };
  }, []);

  useEffect(() => {
    if (items.length === 0) return;
    const timer = window.setInterval(() => {
      const now = Date.now();
      setItems((previous) => {
        let changed = false;
        const next = previous.flatMap((item) => {
          if (item.keys.some((key) => key.held)) return [item];
          const age = now - item.timestamp;
          if (age >= durationMs + FADE_MS) {
            changed = true;
            return [];
          }
          if (age >= durationMs && !item.leaving) {
            changed = true;
            return [{ ...item, leaving: true }];
          }
          return [item];
        });
        return changed ? next : previous;
      });
    }, TICK_MS);
    return () => window.clearInterval(timer);
  }, [durationMs, items.length]);

  return { items, held };
}
