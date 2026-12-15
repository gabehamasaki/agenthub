/** A file as an agent changed it, or asks to change it. */
export interface FileChange {
  path: string;
  /** `null` when the file is new. */
  oldText: string | null;
  newText: string;
}
