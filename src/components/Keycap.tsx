import type { CSSProperties } from "react";

type Props = {
  text: string;
  wide?: number;
  held?: boolean;
};

export function Keycap({ text, wide = 1, held = false }: Props) {
  return (
    <span className="keycap" data-held={held} style={{ "--wide": wide } as CSSProperties}>
      {text}
    </span>
  );
}
