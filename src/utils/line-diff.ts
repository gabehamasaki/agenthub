export interface DiffLine {
  type: "same" | "added" | "removed";
  text: string;
}

/** Above this, comparing line by line would freeze the window: the whole middle is replaced. */
const MAX_COMPARISONS = 250_000;

function splitLines(text: string): string[] {
  if (text === "") return [];
  return text.replace(/\n$/, "").split("\n");
}

/** The lines that changed from `before` to `after`, in order. A new file has no `before`. */
export function diffLines(before: string | null, after: string): DiffLine[] {
  const old = splitLines(before ?? "");
  const next = splitLines(after);
  let start = 0;
  while (start < old.length && start < next.length && old[start] === next[start]) start++;
  let end = 0;
  while (
    end < old.length - start &&
    end < next.length - start &&
    old[old.length - 1 - end] === next[next.length - 1 - end]
  ) {
    end++;
  }
  const same = (text: string): DiffLine => ({ type: "same", text });
  return [
    ...old.slice(0, start).map(same),
    ...diffMiddle(old.slice(start, old.length - end), next.slice(start, next.length - end)),
    ...old.slice(old.length - end).map(same),
  ];
}

/** Longest common subsequence: removals come before the additions that replace them. */
function diffMiddle(old: string[], next: string[]): DiffLine[] {
  const removed = (text: string): DiffLine => ({ type: "removed", text });
  const added = (text: string): DiffLine => ({ type: "added", text });
  if (old.length * next.length > MAX_COMPARISONS) return [...old.map(removed), ...next.map(added)];

  const width = next.length + 1;
  const common = new Uint32Array((old.length + 1) * width);
  for (let i = old.length - 1; i >= 0; i--) {
    for (let j = next.length - 1; j >= 0; j--) {
      common[i * width + j] =
        old[i] === next[j]
          ? common[(i + 1) * width + j + 1] + 1
          : Math.max(common[(i + 1) * width + j], common[i * width + j + 1]);
    }
  }
  const lines: DiffLine[] = [];
  let i = 0;
  let j = 0;
  while (i < old.length && j < next.length) {
    if (old[i] === next[j]) {
      lines.push({ type: "same", text: old[i] });
      i++;
      j++;
    } else if (common[(i + 1) * width + j] >= common[i * width + j + 1]) {
      lines.push(removed(old[i++]));
    } else {
      lines.push(added(next[j++]));
    }
  }
  return [...lines, ...old.slice(i).map(removed), ...next.slice(j).map(added)];
}
