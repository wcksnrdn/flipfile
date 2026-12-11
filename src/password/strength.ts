/** How hard a password is to guess, for the arc around the lock card */
export type Strength = {
  /** 0..1, how far the arc goes round */
  fill: number;
  label: "" | "Weak" | "Fair" | "Strong" | "Very strong";
};

/** Rough guessing cost in bits: length times the size of the character sets it uses,
 *  with runs and repeats counted once ("aaaa", "1234" add little) */
export function passwordBits(password: string): number {
  const chars = [...password];
  if (chars.length === 0) return 0;
  let pool = 0;
  if (/[a-z]/.test(password)) pool += 26;
  if (/[A-Z]/.test(password)) pool += 26;
  if (/[0-9]/.test(password)) pool += 10;
  if (/[^a-zA-Z0-9]/.test(password)) pool += /[^\x20-\x7e]/.test(password) ? 100 : 33;

  let effective = 1;
  for (let i = 1; i < chars.length; i++) {
    const step = chars[i].codePointAt(0)! - chars[i - 1].codePointAt(0)!;
    const prev = i > 1 ? chars[i - 1].codePointAt(0)! - chars[i - 2].codePointAt(0)! : NaN;
    // Same character again, or the same step as before (abc, 987): nearly free to guess
    if (step === 0 || (Math.abs(step) === 1 && step === prev)) effective += 0.25;
    else effective += 1;
  }
  return effective * Math.log2(pool);
}

export function strengthOf(password: string): Strength {
  if (password.length === 0) return { fill: 0, label: "" };
  const bits = passwordBits(password);
  const fill = Math.min(1, Math.max(0.06, bits / 100));
  const label = bits < 36 ? "Weak" : bits < 56 ? "Fair" : bits < 88 ? "Strong" : "Very strong";
  return { fill, label };
}
