export const TEXT_LIMIT_MS = 60_000;

export const TRAINING_TEXT =
  "o rato roeu a rolha da garrafa do rei da russia e a rainha resolveu remendar a roupa do rei. o rapaz que passava na rua reparou no ruido e riu-se. a raposa esperta correu pelo campo, saltou o muro e desapareceu na floresta. a chuva caiu durante a noite e pela manha o sol brilhou sobre as folhas molhadas.";

const SYMBOLS: Record<string, string> = {
  " ": "Space",
  ",": "Comma",
  ".": "Period",
  "-": "Minus",
  "'": "Quote",
  ";": "Semicolon",
  "/": "Slash",
  "[": "BracketLeft",
  "]": "BracketRight",
  "\\": "Backslash",
  "=": "Equal",
  "`": "Backquote",
};

export function charToCode(char: string | undefined): string | null {
  if (!char) return null;
  if (char >= "a" && char <= "z") return `Key${char.toUpperCase()}`;
  if (char >= "A" && char <= "Z") return `Key${char}`;
  if (char >= "0" && char <= "9") return `Digit${char}`;
  return SYMBOLS[char] ?? null;
}

export function computeStats(correct: number, errors: number, elapsedMs: number) {
  const minutes = elapsedMs / 60_000;
  const wpm = minutes > 0 ? Math.round(correct / 5 / minutes) : 0;
  const accuracy =
    correct + errors > 0 ? Math.round((correct / (correct + errors)) * 100) : 100;
  return { wpm, accuracy };
}

export function formatTime(ms: number) {
  const seconds = Math.floor(ms / 1000);
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
}
