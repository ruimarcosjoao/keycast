export type Position = "bottom-left" | "bottom-right";
export type Mode = "keys" | "combos" | "both";
export type Theme = "light" | "dark" | "system";
export type Monitor = "cursor" | "primary";

export type Settings = {
  enabled: boolean;
  position: Position;
  mode: Mode;
  hidePlain: boolean;
  wordMode: boolean;
  passwordGuard: boolean;
  durationMs: number;
  maxKeys: number;
  scale: number;
  opacity: number;
  theme: Theme;
  margin: number;
  autostart: boolean;
  pauseShortcut: string;
  monitor: Monitor;
};

export type DisplayKey = {
  id: string;
  text: string;
  caption: string | null;
  wide: number;
  held: boolean;
  compact: boolean;
};

export type HistoryItem = {
  id: number;
  keys: DisplayKey[];
  count: number;
  kind: "single" | "combo" | "word";
  timestamp: number;
  word: string | null;
};

export type OverlayState = {
  items: HistoryItem[];
  held: DisplayKey[];
};

export type CaptureStatus = {
  platform: "macos" | "windows" | "linux";
  wayland: boolean;
  accessibility: boolean;
  inputMonitoring: boolean;
  enabled: boolean;
  error: string | null;
};

export const DEFAULTS: Settings = {
  enabled: true,
  position: "bottom-left",
  mode: "both",
  hidePlain: false,
  wordMode: false,
  passwordGuard: true,
  durationMs: 1500,
  maxKeys: 5,
  scale: 100,
  opacity: 0.92,
  theme: "system",
  margin: 24,
  autostart: false,
  pauseShortcut: "Ctrl+Alt+K",
  monitor: "cursor",
};
