import { describe, expect, it } from "vitest";

import { DEFAULT_APP_SETTINGS, normalizeAutoFlaskSettings } from "./app-settings";

describe("default app settings", () => {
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
