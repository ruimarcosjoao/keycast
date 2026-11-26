import type { VisibleItem } from "../hooks/useKeyEvents";
import { Keycap } from "./Keycap";

export function KeyGroup({ item }: { item: VisibleItem }) {
  return (
    <div className={item.leaving ? "key-group leaving" : "key-group"}>
      <div className="keys">
        {item.keys.map((key, index) => (
          <Keycap key={`${item.id}-${index}-${key.id}`} text={key.text} wide={key.wide} held={key.held} />
        ))}
      </div>
      {item.count > 1 && <span className="count">×{item.count}</span>}
    </div>
  );
}
