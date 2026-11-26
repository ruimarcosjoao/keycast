import type { CSSProperties } from "react";
import type { VisibleItem } from "../hooks/useKeyEvents";
import type { DisplayKey, Settings } from "../lib/types";
import { Keycap } from "./Keycap";
import { KeyGroup } from "./KeyGroup";

type Props = {
  items: VisibleItem[];
  held: DisplayKey[];
  settings: Settings;
};

export function KeyOverlay({ items, held, settings }: Props) {
  if (items.length === 0 && held.length === 0) return null;

  return (
    <div className={`dock ${settings.position === "bottom-right" ? "right" : "left"}`}>
      <div className="stage" style={{ "--scale": settings.scale / 100 } as CSSProperties}>
        <div className="cluster" style={{ opacity: settings.opacity }}>
          {held.length > 0 && (
            <div className="key-group held-row">
              {held.map((key) => (
                <Keycap key={key.id} text={key.text} wide={key.wide} held />
              ))}
            </div>
          )}
          {items.map((item) => (
            <KeyGroup key={item.id} item={item} />
          ))}
        </div>
      </div>
    </div>
  );
}
