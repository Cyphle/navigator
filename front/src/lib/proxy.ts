/** Strips the `/api` prefix: `/api` → `/`, `/api/x` → `/x`. Other paths are left untouched. */
export function stripApiPrefix(path: string): string {
  return path.replace(/^\/api(?=\/|\?|$)/, "") || "/";
}
