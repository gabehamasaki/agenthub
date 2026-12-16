import { startTheme as startKitTheme } from "hamasakis-ui/theme";
import { startAccessibility } from "./accessibility";

export { useTheme } from "hamasakis-ui/theme";

/** Called before the first render, so that the app never flashes in another theme, palette or font. */
export function startTheme() {
  // The app always looked like the "office" palette; the kit's own default is "galaxy".
  if (localStorage.getItem("palette") === null) localStorage.setItem("palette", "office");
  startKitTheme();
  startAccessibility();
}
