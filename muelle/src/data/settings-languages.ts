import en from "../../../apps/settings/src/i18n/en.json";
import { site } from "./site";

export const settingsLanguages = [
  { value: "en", label: "English" },
] as const;

/** Only demo-specific text lives here; app labels come from the real catalogs. */
function preview(
  t: typeof en,
  title: string,
  fixedItemsHint: string,
  accessoryPreviewHint: string,
) {
  return {
    title,
    fixedItemsHint,
    accessoryPreviewHint,
    dock: t.dock,
    windows: t.windows,
    menubar: t.menuBar,
    system: t.system,
    size: t.size,
    dockDensity: t.dockDensity,
    compact: t.dockDensityCompact,
    normal: t.dockDensityNormal,
    spacious: t.dockDensitySpacious,
    dockAutoHideSpeed: t.dockAutoHideSpeed,
    smooth: t.dockAutoHideSmooth,
    fast: t.genieSpeedFast,
    fixedItems: t.dockItems,
    showStart: t.showStart,
    showDownloads: t.showDownloads,
    showTrash: t.showTrash,
    pinExplorer: t.pinExplorer,
    pinExplorerHint: t.pinExplorerHint,
    small: t.small,
    large: t.large,
    magnification: t.magnification,
    magnificationHint: t.magnificationHint,
    magnifiedSize: t.magnifiedSize,
    autoHide: t.menuBarAutoHide,
    autoHideHint: t.dockHidingAutomaticHint,
    menuBar: t.menuBarShow,
    menuBarHint: t.menuBarHint,
    menuBarAutoHide: t.menuBarAutoHide,
    menuBarAutoHideHint: t.menuBarAutoHideHint,
    aiUsage: t.aiUsage,
    aiUsageHint: t.aiUsageHint,
    accessoryBattery: t.accessoryBattery,
    accessoryBatteryHint: t.accessoryBatteryHint,
    genie: t.genie,
    genieHint: t.genieHint,
    showMinimized: t.showMinimized,
    showMinimizedHint: t.showMinimizedHint,
    autostart: t.autostart,
    mascot: t.mascot,
    mascotHint: t.mascotHint,
    autoUpdate: t.autoUpdate,
    autoUpdateHint: t.autoUpdateHint,
    language: t.language,
    languageAuto: t.languageAuto,
    updates: t.updates,
    updatesCurrent: t.updatesCurrent.replace("{version}", site.version),
    updatesChecking: t.updatesChecking,
    updatesCheck: t.updatesCheck,
  };
}

export const settingsText = {
  en: preview(
    en,
    "Muelle Settings",
    "You can also right-click Start, Downloads or Recycle Bin in Muelle and choose Remove from Dock.",
    "Preview values only; device support varies.",
  ),
}

export type SettingsKey = keyof (typeof settingsText)["en"];
