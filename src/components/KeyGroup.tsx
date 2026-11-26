import type { VisibleItem } from "../hooks/useKeyEvents";
import { Keycap } from "./Keycap";

export function KeyGroup({ item }: { item: VisibleItem }) {
  if (item.kind === "word" && item.word) {
    return (
      <div className={item.leaving ? "key-group leaving" : "key-group"}>
        <span className="word" title={item.word}>
          {item.word}
        </span>
      </div>
    );
  }

  return (
    <div className={item.leaving ? "key-group leaving" : "key-group"}>
      <div className="keys">
        {item.keys.map((key, index) => (
          <Keycap
            key={`${item.id}-${index}-${key.id}`}
            id={key.id}
            text={key.text}
            caption={key.caption}
            wide={key.wide}
            held={key.held}
            compact={key.compact}
          />
        ))}
      </div>
      {item.count > 1 && <span className="count">×{item.count}</span>}
    </div>
  );
}
