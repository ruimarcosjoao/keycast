import { createFileRoute } from "@tanstack/react-router";
import { KeyOverlay } from "../components/KeyOverlay";
import { useKeyEvents } from "../hooks/useKeyEvents";
import { useSettings } from "../hooks/useSettings";
import { useTheme } from "../hooks/useTheme";

export const Route = createFileRoute("/overlay")({ component: OverlayPage });

function OverlayPage() {
  const { settings } = useSettings();
  useTheme(settings.theme);
  const { items, held } = useKeyEvents(settings.durationMs);
  return <KeyOverlay items={items} held={held} settings={settings} />;
}
