import { Keycap } from "./Keycap";

type Platform = "macos" | "windows" | "linux";

type KeyDef = {
  code: string;
  text: string;
  caption?: string | null;
  wide?: number;
  compact?: boolean;
};

function layout(platform: Platform): KeyDef[][] {
  const mac = platform === "macos";
  const meta = platform === "windows" ? "Win" : "Super";

  const special = (
    code: string,
    macText: string,
    macCaption: string,
    native: string,
    extra: Partial<KeyDef> = {},
  ): KeyDef => ({ code, text: mac ? macText : native, caption: mac ? macCaption : null, ...extra });
  const letter = (code: string, text: string): KeyDef => ({ code, text });

  return [
    [
      special("Escape", "⎋", "esc", "Esc"),
      letter("Backquote", "`"),
      letter("Digit1", "1"),
      letter("Digit2", "2"),
      letter("Digit3", "3"),
      letter("Digit4", "4"),
      letter("Digit5", "5"),
      letter("Digit6", "6"),
      letter("Digit7", "7"),
      letter("Digit8", "8"),
      letter("Digit9", "9"),
      letter("Digit0", "0"),
      letter("Minus", "-"),
      letter("Equal", "="),
      special("Backspace", "⌫", "delete", "Backspace", { wide: 2 }),
    ],
    [
      special("Tab", "⇥", "tab", "Tab", { wide: 2 }),
      letter("KeyQ", "Q"),
      letter("KeyW", "W"),
      letter("KeyE", "E"),
      letter("KeyR", "R"),
      letter("KeyT", "T"),
      letter("KeyY", "Y"),
      letter("KeyU", "U"),
      letter("KeyI", "I"),
      letter("KeyO", "O"),
      letter("KeyP", "P"),
      letter("BracketLeft", "["),
      letter("BracketRight", "]"),
      letter("Backslash", "\\"),
    ],
    [
      special("CapsLock", "⇪", "caps lock", "Caps", { wide: 2 }),
      letter("KeyA", "A"),
      letter("KeyS", "S"),
      letter("KeyD", "D"),
      letter("KeyF", "F"),
      letter("KeyG", "G"),
      letter("KeyH", "H"),
      letter("KeyJ", "J"),
      letter("KeyK", "K"),
      letter("KeyL", "L"),
      letter("Semicolon", ";"),
      letter("Quote", "'"),
      special("Enter", "↩", "return", "Enter", { wide: 2 }),
    ],
    [
      special("ShiftLeft", "⇧", "shift", "Shift", { wide: 2 }),
      letter("KeyZ", "Z"),
      letter("KeyX", "X"),
      letter("KeyC", "C"),
      letter("KeyV", "V"),
      letter("KeyB", "B"),
      letter("KeyN", "N"),
      letter("KeyM", "M"),
      letter("Comma", ","),
      letter("Period", "."),
      letter("Slash", "/"),
      special("ShiftRight", "⇧", "shift", "Shift", { wide: 2 }),
    ],
    [
      special("ControlLeft", "⌃", "control", "Ctrl"),
      special("AltLeft", "⌥", "option", "Alt"),
      special("MetaLeft", "⌘", "command", meta),
      { code: "Space", text: mac ? "␣" : "Space", wide: 5 },
      special("MetaRight", "⌘", "command", meta),
      special("AltRight", "⌥", "option", "Alt"),
      { code: "ArrowLeft", text: "←", compact: true },
      { code: "ArrowUp", text: "↑", compact: true },
      { code: "ArrowDown", text: "↓", compact: true },
      { code: "ArrowRight", text: "→", compact: true },
    ],
  ];
}

type Props = {
  platform: Platform;
  pressed: Set<string>;
  expected: string | null;
};

export function VirtualKeyboard({ platform, pressed, expected }: Props) {
  return (
    <div className="virtual-keyboard" aria-hidden="true">
      {layout(platform).map((row, rowIndex) => (
        <div className="keyboard-row" key={rowIndex}>
          {row.map((key) => (
            <Keycap
              key={key.code}
              id={key.code}
              text={key.text}
              caption={key.caption}
              wide={key.wide}
              compact={key.compact}
              held={pressed.has(key.code)}
              expected={expected === key.code}
            />
          ))}
        </div>
      ))}
    </div>
  );
}
