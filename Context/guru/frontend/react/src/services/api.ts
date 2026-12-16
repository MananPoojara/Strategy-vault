export class ApiError extends Error {
  constructor(
    message: string,
    readonly status: number,
  ) {
    super(message);
    this.name = "ApiError";
  }
}
/** Keep credentials in the existing HttpOnly cookie; never copy tokens into storage. */
export async function apiJson<T = unknown>(
  path: string,
  init: RequestInit = {},
): Promise<T> {
  if (!path.startsWith("/api/"))
    throw new Error("Only same-origin application API requests are supported.");
  const response = await fetch(path, {
    ...init,
    credentials: "same-origin",
    headers: { Accept: "application/json", ...init.headers },
  });
  if (!response.ok) {
    let message = `Request failed (${response.status}).`;
    try {
      const body = await response.json();
      if (typeof body.error === "string") message = body.error;
    } catch {
      /* Non-JSON upstream error: preserve the status. */
    }
    throw new ApiError(message, response.status);
  }
  return response.json() as Promise<T>;
}
export interface Account {
  user: {
    id: string;
    name: string;
    email: string;
    role: "admin" | "researcher" | "viewer";
  };
  settings: { theme: string; lastView?: string };
}
export const getAccount = () => apiJson<Account>("/api/app/me");
const latestSave: Record<string, number> = {};
let saveCounter = 0;
/** Q520: a settings save is retried on a network failure or a 5xx (the server also retries its database); a 4xx is final.
 *  A retry is dropped when a newer save of any of the same keys was issued meanwhile (it would overwrite the newer choice with the stale body). */
export async function saveSettings(
  settings: Partial<Account["settings"]>,
  delays: readonly number[] = [800, 2500],
) {
  const mine = ++saveCounter;
  const keys = Object.keys(settings);
  for (const k of keys) latestSave[k] = mine;
  for (let attempt = 0; ; attempt++) {
    try {
      return await apiJson("/api/app/settings", {
        method: "PUT",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(settings),
      });
    } catch (error) {
      const transient = !(error instanceof ApiError) || error.status >= 500;
      if (!transient || attempt >= delays.length) throw error;
      await new Promise((resolve) => setTimeout(resolve, delays[attempt]));
      if (keys.some((k) => latestSave[k] !== mine)) return { superseded: true };
    }
  }
}
export const signOut = () =>
  apiJson("/api/auth/sign-out", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: "{}",
  });
