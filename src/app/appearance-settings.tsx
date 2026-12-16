import { Select } from "hamasakis-ui/select";
import { Switch } from "hamasakis-ui/switch";
import { Window } from "hamasakis-ui/window";
import { PALETTES, usePalette, type Palette } from "hamasakis-ui/theme";
import { FONT_SCALES, useAccessibility, type Accessibility } from "./accessibility";
import { ThemeToggle } from "./theme-toggle";

const ROW = "flex items-center justify-between gap-4";

const PALETTE_LABELS: Record<Palette, string> = {
  galaxy: "Galáxia",
  office: "Escritório",
  gameboy: "Game Boy",
  sakura: "Sakura",
  ember: "Brasa",
};

const PALETTE_OPTIONS = PALETTES.map((palette) => ({ value: palette, label: PALETTE_LABELS[palette] }));
const FONT_SCALE_OPTIONS = FONT_SCALES.map((scale) => ({ value: String(scale), label: `${Math.round(scale * 100)}%` }));

type FlagKey = "highContrast" | "readableFont" | "underlineLinks" | "reduceMotion";

const FLAGS: { key: FlagKey; label: string }[] = [
  { key: "highContrast", label: "Alto contraste" },
  { key: "readableFont", label: "Fonte legível nos títulos" },
  { key: "underlineLinks", label: "Sublinhar links" },
  { key: "reduceMotion", label: "Reduzir animações" },
];

export function AppearanceSettings() {
  const [palette, setPalette] = usePalette();
  const [accessibility, setAccessibility] = useAccessibility();

  function toggle(key: FlagKey, value: boolean) {
    setAccessibility({ ...accessibility, [key]: value } satisfies Accessibility);
  }

  return (
    <>
      <Window title="Aparência" className="shrink-0">
        <div className={ROW}>
          <span>Tema claro ou escuro</span>
          <ThemeToggle />
        </div>
        <div className={ROW}>
          <span>Paleta de cores</span>
          <div className="w-48">
            <Select
              options={PALETTE_OPTIONS}
              value={palette}
              aria-label="Paleta de cores"
              onValueChange={(value) => setPalette(value as Palette)}
            />
          </div>
        </div>
      </Window>
      <Window title="Acessibilidade" className="shrink-0">
        {FLAGS.map(({ key, label }) => (
          <label key={key} className={ROW}>
            <span>{label}</span>
            <Switch checked={accessibility[key]} aria-label={label} onCheckedChange={(value) => toggle(key, value)} />
          </label>
        ))}
        <div className={ROW}>
          <span>Tamanho do texto</span>
          <div className="w-48">
            <Select
              options={FONT_SCALE_OPTIONS}
              value={String(accessibility.fontScale)}
              aria-label="Tamanho do texto"
              onValueChange={(value) => setAccessibility({ ...accessibility, fontScale: Number(value) })}
            />
          </div>
        </div>
      </Window>
    </>
  );
}
