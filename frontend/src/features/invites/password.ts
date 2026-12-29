export const PASSWORD_MIN = 10;
export const PASSWORD_MAX = 128;

export interface PasswordErrors { password?: string; confirm?: string }

/** Checks a new password and its repeat. Returns a message per wrong field, or {} when both are fine. */
export function checkPasswords(password: string, confirm: string): PasswordErrors {
  const length = [...password].length;
  if (length < PASSWORD_MIN) return { password: `Use at least ${PASSWORD_MIN} characters.` };
  if (length > PASSWORD_MAX) return { password: `Use at most ${PASSWORD_MAX} characters.` };
  return password === confirm ? {} : { confirm: "The passwords do not match." };
}
