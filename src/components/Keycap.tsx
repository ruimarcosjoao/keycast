import type { CSSProperties } from "react";

type Props = {
  id?: string;
  text: string;
  caption?: string | null;
  wide?: number;
  held?: boolean;
  compact?: boolean;
  expected?: boolean;
};

export function Keycap({
  id,
  text,
  caption,
  wide = 1,
  held = false,
  compact = false,
  expected = false,
}: Props) {
  const twoLines = Boolean(caption);
  return (
    <span
      className={twoLines ? "keycap keycap-mod" : "keycap"}
      data-held={held}
      data-compact={compact}
      data-expected={expected}
      data-command={id === "meta" || id === "MetaLeft" || id === "MetaRight"}
      style={{ "--wide": wide } as CSSProperties}
    >
      {twoLines ? (
        <>
          <span className="sym">{text}</span>
          <span className="lbl">{caption}</span>
        </>
      ) : (
        text
      )}
    </span>
  );
}
