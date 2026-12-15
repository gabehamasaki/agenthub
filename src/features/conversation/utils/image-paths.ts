const IMAGE_PATH = /(?<![\w.~/\\:-])(?:[A-Za-z]:[\\/]|\/)[^\s`'"<>()|*?]+\.(?:png|jpe?g|gif|webp)(?![\w/\\])/gi;

/** The absolute paths to images that a message mentions, once each and in the order they appear. */
export function imagePathsIn(text: string): string[] {
  return [...new Set(text.match(IMAGE_PATH) ?? [])];
}

const MIME_TYPES: Record<string, string> = {
  png: "image/png",
  jpg: "image/jpeg",
  jpeg: "image/jpeg",
  gif: "image/gif",
  webp: "image/webp",
};

export function mimeTypeOf(path: string): string {
  const extension = path.slice(path.lastIndexOf(".") + 1).toLowerCase();
  return MIME_TYPES[extension] ?? "application/octet-stream";
}

export function isImagePath(path: string): boolean {
  return imagePathsIn(path).length === 1 && /\.(?:png|jpe?g|gif|webp)$/i.test(path);
}
