export type AppSettings = {
  accentHue: number;
  panelAlpha: number;
  saturation: number;
  discordPresenceEnabled: boolean;
  scanMod: "Ctrl" | "Alt";
  scanKey: string;
  waystoneMod: "Ctrl" | "Alt";
  waystoneKey: string;
  tradeMod: "Ctrl" | "Alt";
  tradeKey: string;
  liveNavigationEnabled: boolean;
  showTempleEntrance: boolean;
  showRitualAltar: boolean;
  showNavigationRoute: boolean;
  autoFlaskEnabled: boolean;
  autoLifeFlaskEnabled: boolean;
  autoLifeFlaskThreshold: number;
  autoLifeFlaskSlot: "1" | "2" | "3" | "4" | "5";
  autoManaFlaskEnabled: boolean;
  autoManaFlaskThreshold: number;
  autoManaFlaskSlot: "1" | "2" | "3" | "4" | "5";
  autoFlaskMinIntervalMs: number;
};

export const DEFAULT_APP_SETTINGS: AppSettings = {
  accentHue: 355,
  panelAlpha: 0.98,
  saturation: 100,
  discordPresenceEnabled: true,
  scanMod: "Ctrl",
  scanKey: "C",
  waystoneMod: "Alt",
  waystoneKey: "W",
  tradeMod: "Alt",
  tradeKey: "D",
  // Live navigation display preferences are opt-in until a verified live reader is connected.
  liveNavigationEnabled: false,
  showTempleEntrance: true,
  showRitualAltar: true,
  showNavigationRoute: true,
  // Safety: automatic flask use is always opt-in, including per-resource switches.
  autoFlaskEnabled: false,
  autoLifeFlaskEnabled: false,
  autoLifeFlaskThreshold: 50,
  autoLifeFlaskSlot: "1",
  autoManaFlaskEnabled: false,
  autoManaFlaskThreshold: 35,
  autoManaFlaskSlot: "2",
  autoFlaskMinIntervalMs: 1500,
};

export function normalizeLiveNavigationSettings(settings: Partial<AppSettings>): Pick<AppSettings,\n  | "liveNavigationEnabled"\n  | "showTempleEntrance"\n  | "showRitualAltar"\n  | "showNavigationRoute"\n> {\n  return {\n    liveNavigationEnabled: settings.liveNavigationEnabled === true,\n    showTempleEntrance: settings.showTempleEntrance !== false,\n    showRitualAltar: settings.showRitualAltar !== false,\n    showNavigationRoute: settings.showNavigationRoute !== false,\n  };\n}\n\nexport function normalizeAutoFlaskSettings(settings: Partial<AppSettings>): Pick<
  AppSettings,
  | "autoFlaskEnabled"
  | "autoLifeFlaskEnabled"
  | "autoLifeFlaskThreshold"
  | "autoLifeFlaskSlot"
  | "autoManaFlaskEnabled"
  | "autoManaFlaskThreshold"
  | "autoManaFlaskSlot"
  | "autoFlaskMinIntervalMs"
> {
  const slot = (value: unknown, fallback: "1" | "2" | "3" | "4" | "5") =>
    value === "1" || value === "2" || value === "3" || value === "4" || value === "5" ? value : fallback;
  const number = (value: unknown, min: number, max: number, fallback: number) =>
    typeof value === "number" && Number.isFinite(value) ? Math.min(max, Math.max(min, Math.round(value))) : fallback;

  return {
    autoFlaskEnabled: settings.autoFlaskEnabled === true,
    autoLifeFlaskEnabled: settings.autoLifeFlaskEnabled === true,
    autoLifeFlaskThreshold: number(settings.autoLifeFlaskThreshold, 1, 99, DEFAULT_APP_SETTINGS.autoLifeFlaskThreshold),
    autoLifeFlaskSlot: slot(settings.autoLifeFlaskSlot, DEFAULT_APP_SETTINGS.autoLifeFlaskSlot),
    autoManaFlaskEnabled: settings.autoManaFlaskEnabled === true,
    autoManaFlaskThreshold: number(settings.autoManaFlaskThreshold, 1, 99, DEFAULT_APP_SETTINGS.autoManaFlaskThreshold),
    autoManaFlaskSlot: slot(settings.autoManaFlaskSlot, DEFAULT_APP_SETTINGS.autoManaFlaskSlot),
    autoFlaskMinIntervalMs: number(settings.autoFlaskMinIntervalMs, 250, 30000, DEFAULT_APP_SETTINGS.autoFlaskMinIntervalMs),
  };
}
