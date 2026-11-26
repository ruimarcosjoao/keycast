import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useState } from "react";
import { DEFAULTS, type Settings } from "../lib/types";

export function useSettings() {
  const [settings, setSettings] = useState<Settings>(DEFAULTS);

  useEffect(() => {
    let active = true;
    invoke<Settings>("get_settings")
      .then((value) => {
        if (active) setSettings(value);
      })
      .catch(() => {});
    const unlisten = listen<Settings>("settings-changed", (event) => setSettings(event.payload));
    return () => {
      active = false;
      void unlisten.then((off) => off());
    };
  }, []);

  const save = useCallback(async (next: Settings) => {
    const saved = await invoke<Settings>("set_settings", { next });
    setSettings(saved);
    return saved;
  }, []);

  return { settings, save };
}
