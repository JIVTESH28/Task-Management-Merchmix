export interface InviteForm { full_name: string; email: string }
export type InviteErrors = Partial<Record<keyof InviteForm, string>>;

/** Checks the invite form. Returns a message per wrong field, or {} when both are fine. */
export function checkInvite({ full_name, email }: InviteForm): InviteErrors {
  return {
    ...(!full_name.trim() && { full_name: "Enter their name." }),
    ...(!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email.trim()) && { email: "Enter an email like name@example.com." }),
  };
}

/** Builds the link to share. The token goes after "#", which browsers never send to a server. */
export const inviteLink = (token: string, origin = window.location.origin): string => `${origin}/invite#${token}`;

/** Shows the moment an invite ends as a day in the viewer's own time zone. */
export const expiryDate = (timestamp: string): string =>
  new Date(timestamp).toLocaleDateString("en-GB", { day: "numeric", month: "short", year: "numeric" });
