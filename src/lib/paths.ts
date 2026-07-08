export function sitePath(path: string): string {
  if (/^(?:[a-z]+:|#)/i.test(path)) {
    return path;
  }

  const base = import.meta.env.BASE_URL || "/";
  const normalizedBase = base.endsWith("/") ? base : `${base}/`;
  const normalizedPath = path.replace(/^\/+/, "");

  return normalizedPath ? `${normalizedBase}${normalizedPath}` : normalizedBase;
}

export function isActivePath(currentPath: string, targetPath: string): boolean {
  const normalize = (path: string) => (path.endsWith("/") ? path : `${path}/`);

  return normalize(currentPath) === normalize(sitePath(targetPath));
}
