import type { AppConfig } from "./types";
export type NoticeEvent = "session" | "succes" | "update";
export type NoticeChannel = "internal" | "windows";
export type NoticeMode = "both" | "internal" | "windows" | "silent" | "custom";
export const NOTICE_EVENTS = ["session", "succes", "update"] as const;
export function notificationChannels(config: AppConfig, event: NoticeEvent): Record<NoticeChannel, boolean> {
  switch (event) {
    case "session": return { internal: config.notifierFinSession !== false, windows: config.notifierFinSessionWindows ?? (config.notifierFinSession !== false) };
    case "succes": return { internal: config.notifierSucces !== false, windows: config.notifierSuccesWindows ?? (config.notifierSucces !== false) };
    case "update": return { internal: config.notifierMiseAJourInterne ?? true, windows: config.notifierMiseAJourWindows ?? true };
  }
}
export function setNoticeChannel(config: AppConfig, event: NoticeEvent, channel: NoticeChannel, enabled: boolean): AppConfig {
  const next = { ...notificationChannels(config, event), [channel]: enabled };
  switch (event) {
    case "session": return { ...config, notifierFinSession: next.internal, notifierFinSessionWindows: next.windows };
    case "succes": return { ...config, notifierSucces: next.internal, notifierSuccesWindows: next.windows };
    case "update": return { ...config, notifierMiseAJourInterne: next.internal, notifierMiseAJourWindows: next.windows };
  }
}
export function setNoticeMode(config: AppConfig, mode: Exclude<NoticeMode, "custom">): AppConfig {
  const internal = mode === "both" || mode === "internal";
  const windows = mode === "both" || mode === "windows";
  return { ...config, notifierFinSession: internal, notifierSucces: internal, notifierMiseAJourInterne: internal,
    notifierFinSessionWindows: windows, notifierSuccesWindows: windows, notifierMiseAJourWindows: windows };
}
export function noticeMode(config: AppConfig): NoticeMode {
  const first = notificationChannels(config, "session");
  if (!NOTICE_EVENTS.every(event => {
    const channels = notificationChannels(config, event);
    return channels.internal === first.internal && channels.windows === first.windows;
  })) return "custom";
  return first.internal ? (first.windows ? "both" : "internal") : (first.windows ? "windows" : "silent");
}

/** Derived summary only: no additional settings or persisted state. */
export function noticeChannelCounts(config: AppConfig): Record<NoticeChannel, number> {
  const counts = { internal: 0, windows: 0 };
  for (const event of NOTICE_EVENTS) {
    const channels = notificationChannels(config, event);
    if (channels.internal) counts.internal++;
    if (channels.windows) counts.windows++;
  }
  return counts;
}
