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

export interface FindingView {
  level: "high" | "medium" | "low";
  what: string;
  value: string | null;
  outcome: string;
}

export interface FileView {
  path: string;
  output: string | null;
  kind: string;
  status: Status;
  message: string | null;
  findings: FindingView[];
}

export type RunEvent =
  | { type: "planned"; total: number }
  | { type: "fileStarted"; path: string }
  | { type: "fileFinished"; file: FileView }
  | { type: "finished"; summary: string[] };

export interface StartRequest {
  command: "inspect" | "clean" | "verify";
  paths: string[];
  dryRun?: boolean;
  output?: { kind: "nextToOriginal" } | { kind: "folder"; path: string } | { kind: "inPlace" };
  options?: Partial<{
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
  }>;
}

export type Labels = Record<string, string>;

export const uiText = () => invoke<Labels>("ui_text");
export const start = (request: StartRequest) => invoke<void>("start", { request });
export const stop = () => invoke<void>("stop");
export const onRun = (handler: (event: RunEvent) => void): Promise<UnlistenFn> =>
  listen<RunEvent>("run", (event) => handler(event.payload));
