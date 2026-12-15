const KEY = "agenthub-seen-version";

/** The version the user last opened the app in, or `null` on a first install. */
export function readSeenVersion(): string | null {
  return localStorage.getItem(KEY);
}

export function saveSeenVersion(version: string) {
  localStorage.setItem(KEY, version);
}
