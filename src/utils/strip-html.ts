interface MarkdownNode {
  type: string;
  value?: string;
  children?: MarkdownNode[];
}

const BLOCK_PARENTS = ["root", "blockquote", "listItem"];

/** Remark plugin: HTML is never rendered, so files that use it for layout keep only its text. */
export function stripHtml() {
  return strip;
}

function strip(parent: MarkdownNode) {
  parent.children = parent.children?.flatMap((node) => {
    if (node.type !== "html") {
      strip(node);
      return [node];
    }
    const value = (node.value ?? "").replace(/<!--[\s\S]*?-->|<\/?[a-z][^>]*>/gi, "");
    if (value.trim() === "") return [];
    const text = { type: "text", value };
    return [BLOCK_PARENTS.includes(parent.type) ? { type: "paragraph", children: [text] } : text];
  });
}
