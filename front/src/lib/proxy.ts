/** Strips the `/api` prefix: `/api` → `/`, `/api/x` → `/x`, `/api?a=1` → `/?a=1`. Other paths are left untouched. */
export const stripApiPrefix = (path: string): string => {
  const stripped = path.replace(/^\/api(?=\/|\?|$)/, "");
  return stripped === "" || stripped.startsWith("?") ? `/${stripped}` : stripped;
};
