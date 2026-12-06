import { describe, expect, it } from "vitest";

import { DEFAULT_APP_SETTINGS, normalizeAutoFlaskSettings, normalizeLiveNavigationSettings } from "./app-settings";

describe("default app settings", () => {

  it("keeps live navigation master switch disabled by default", () => {
    expect(DEFAULT_APP_SETTINGS.liveNavigationEnabled).toBe(false);
    expect(DEFAULT_APP_SETTINGS.showTempleEntrance).toBe(true);
    expect(DEFAULT_APP_SETTINGS.showRitualAltar).toBe(true);
    expect(DEFAULT_APP_SETTINGS.showNavigationRoute).toBe(true);
  });

  it("normalizes live navigation settings and keeps legacy installs disabled", () => {
    expect(normalizeLiveNavigationSettings({})).toEqual({
      liveNavigationEnabled: false,
      showTempleEntrance: true,
      showRitualAltar: true,
      showNavigationRoute: true,
    });
    expect(normalizeLiveNavigationSettings({
      liveNavigationEnabled: true,
      showTempleEntrance: false,
      showRitualAltar: true,
      showNavigationRoute: false,
    })).toEqual({
      liveNavigationEnabled: true,
      showTempleEntrance: false,
      showRitualAltar: true,
      showNavigationRoute: false,
    });
  });

  it("enables Discord Rich Presence for new installs", () => {
    expect(DEFAULT_APP_SETTINGS.discordPresenceEnabled).toBe(true);
  });

  it("keeps automatic flask use and both resource switches disabled by default", () => {
    expect(DEFAULT_APP_SETTINGS.autoFlaskEnabled).toBe(false);
    expect(DEFAULT_APP_SETTINGS.autoLifeFlaskEnabled).toBe(false);
    expect(DEFAULT_APP_SETTINGS.autoManaFlaskEnabled).toBe(false);
  });

  it("provides sensible default thresholds, slots, and cooldown", () => {
    expect(DEFAULT_APP_SETTINGS.autoLifeFlaskThreshold).toBe(50);
    expect(DEFAULT_APP_SETTINGS.autoManaFlaskThreshold).toBe(35);
    expect(DEFAULT_APP_SETTINGS.autoLifeFlaskSlot).toBe("1");
    expect(DEFAULT_APP_SETTINGS.autoManaFlaskSlot).toBe("2");
    expect(DEFAULT_APP_SETTINGS.autoFlaskMinIntervalMs).toBe(1500);
  });

  it("normalizes legacy and malformed persisted settings safely", () => {
    expect(normalizeAutoFlaskSettings({ autoFlaskEnabled: true, autoLifeFlaskThreshold: 150, autoLifeFlaskSlot: "F1" as unknown as "1" })).toEqual({
      autoFlaskEnabled: true,
      autoLifeFlaskEnabled: false,
      autoLifeFlaskThreshold: 99,
      autoLifeFlaskSlot: "1",
      autoManaFlaskEnabled: false,
      autoManaFlaskThreshold: 35,
      autoManaFlaskSlot: "2",
      autoFlaskMinIntervalMs: 1500,
    });
  });
});
