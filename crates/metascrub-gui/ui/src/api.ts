// The Rust side's commands and events (crates/metascrub-gui/src).
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type Status =
  | "inspected"
  | "cleaned"
  | "wouldClean"
  | "copied"
  | "wouldCopy"
  | "removed"
  | "wouldRemove"
  | "verified"
  | "remaining"
  | "skipped"
  | "failed"
  | "needsDecision"
  | "cancelled";

export type Level = "high" | "medium" | "low";

export interface FindingView {
  level: Level;
  what: string;
  values: string[];
  outcome: string;
}

export interface FileView {
  path: string;
  source: string;
  output: string | null;
  kind: string;
  status: Status;
  message: string | null;
  found: number;
  findings: FindingView[];
  checksums: { before: string; after: string | null } | null;
}

export type RunEvent =
  | { type: "planned"; total: number }
  | { type: "fileStarted"; path: string }
  | { type: "fileFinished"; file: FileView }
  | { type: "finished"; summary: string[] };

export type Output = { kind: "nextToOriginal" } | { kind: "folder"; path: string } | { kind: "inPlace" };

export interface Options {
  keepColorProfile: boolean;
  keepFileTimes: boolean;
  stripOrientation: boolean;
  keepComments: boolean;
  keepAttachments: boolean;
  keepBookInfo: boolean;
  keepLocation: boolean;
  trackedChanges: "undecided" | "accept" | "reject";
  removeJunk: boolean;
  rename: boolean;
  checksums: boolean;
  showValues: boolean;
}

export interface Settings {
  output: Output;
  options: Options;
}

export const defaultSettings: Settings = {
  output: { kind: "nextToOriginal" },
  options: {
    keepColorProfile: false,
    keepFileTimes: false,
    stripOrientation: false,
    keepComments: false,
    keepAttachments: false,
    keepBookInfo: false,
    keepLocation: false,
    trackedChanges: "undecided",
    removeJunk: false,
    rename: false,
    checksums: false,
    showValues: false,
  },
};

export type Command = "inspect" | "clean";

export interface StartRequest {
  command: Command;
  paths: string[];
  output: Output;
  options: Options;
  update?: boolean;
}

export type Labels = Record<string, string>;

export const uiText = () => invoke<Labels>("ui_text");
export const start = (request: StartRequest) => invoke<void>("start", { request });
export const stop = () => invoke<void>("stop");
export const choose = (what: "files" | "folder") => invoke<string[]>("choose", { what });
export const startupPaths = () => invoke<string[]>("startup_paths");
export const loadSettings = () => invoke<Settings>("load_settings");
export const saveSettings = (settings: Settings) => invoke<void>("save_settings", { settings });
export const exportReport = (format: "json" | "text", showValues: boolean) =>
  invoke<string | null>("export_report", { format, showValues });
export const openReleases = () => invoke<void>("open_releases");
export const onRun = (handler: (event: RunEvent) => void): Promise<UnlistenFn> =>
  listen<RunEvent>("run", (event) => handler(event.payload));
