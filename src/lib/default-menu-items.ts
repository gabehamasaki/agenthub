import type { MenuItem } from "./context-menu";

type Editable = HTMLInputElement | HTMLTextAreaElement;

function editableAt(target: EventTarget | null): Editable | null {
  if (target instanceof HTMLTextAreaElement) return target;
  if (target instanceof HTMLInputElement && target.type !== "checkbox" && target.type !== "radio") return target;
  return null;
}

function selectedText(field: Editable | null) {
  if (!field) return window.getSelection()?.toString() ?? "";
  return field.value.slice(field.selectionStart ?? 0, field.selectionEnd ?? 0);
}

function replaceSelection(field: Editable, text: string) {
  field.focus();
  field.setRangeText(text, field.selectionStart ?? 0, field.selectionEnd ?? 0, "end");
  // React only hears the change when it comes as an input event.
  field.dispatchEvent(new InputEvent("input", { bubbles: true, inputType: "insertText", data: text }));
}

/** What every place offers when it has no menu of its own: the clipboard actions that make sense there. */
export function defaultMenuItems(target: EventTarget | null): MenuItem[] {
  const field = editableAt(target);
  const text = selectedText(field);
  const items: MenuItem[] = [];

  if (field && !field.readOnly && text) {
    items.push({
      label: "Recortar",
      onSelect: () => {
        void navigator.clipboard.writeText(text);
        replaceSelection(field, "");
      },
    });
  }
  if (text) items.push({ label: "Copiar", onSelect: () => void navigator.clipboard.writeText(text) });
  if (field && !field.readOnly) {
    items.push({
      label: "Colar",
      onSelect: () => void navigator.clipboard.readText().then((pasted) => replaceSelection(field, pasted)),
    });
    items.push({ label: "Selecionar tudo", onSelect: () => field.select() });
  }
  return items;
}
