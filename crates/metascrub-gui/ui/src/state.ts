// What the window shows, as a pure reducer so it can be tested without a
// browser or the Rust side.
import type { Command, FileView, RunEvent, Status } from "./api";

export interface State {
  /** What was dropped or chosen: the paths every run works on. */
  paths: string[];
  files: FileView[];
  selected: string | null;
  running: boolean;
  stopping: boolean;
  /** The last run's command, and whether it updated the list. */
  command: Command | null;
  update: boolean;
  progress: { done: number; total: number } | null;
  summary: string[];
}

export const initialState: State = {
  paths: [],
  files: [],
  selected: null,
  running: false,
  stopping: false,
  command: null,
  update: false,
  progress: null,
  summary: [],
};

export type Action =
  | { type: "queued"; paths: string[] }
  | { type: "started"; command: Command; update: boolean }
  | { type: "notStarted" }
  | { type: "stopping" }
  | { type: "select"; source: string }
  | { type: "run"; event: RunEvent };

export function reducer(state: State, action: Action): State {
  switch (action.type) {
    case "queued":
      return { ...initialState, paths: action.paths };
    case "started":
      return {
        ...state,
        running: true,
        stopping: false,
        command: action.command,
        update: action.update,
        progress: null,
        files: action.update ? state.files : [],
        selected: action.update ? state.selected : null,
        summary: action.update ? state.summary : [],
      };
    case "notStarted":
      return { ...state, running: false, stopping: false };
    case "stopping":
      return { ...state, stopping: true };
    case "select":
      return { ...state, selected: action.source };
    case "run":
      return onEvent(state, action.event);
  }
}

function onEvent(state: State, event: RunEvent): State {
  switch (event.type) {
    case "planned":
      return { ...state, progress: { done: 0, total: event.total } };
    case "fileStarted":
      return state;
    case "fileFinished": {
      const file = event.file;
      const index = state.files.findIndex((f) => f.source === file.source);
      const files =
        index >= 0 ? state.files.map((f, i) => (i === index ? file : f)) : [...state.files, file];
      return {
        ...state,
        files,
        selected: state.selected ?? file.source,
        progress: state.progress && { ...state.progress, done: state.progress.done + 1 },
      };
    }
    case "finished":
      return { ...state, running: false, stopping: false, summary: event.summary };
  }
}

/** Clean is offered once, after an inspect found something to clean. */
export function canClean(state: State): boolean {
  return !state.running && state.command === "inspect" && state.files.some((f) => f.found > 0);
}

export type SortBy = "name" | "status" | "found";

// Problems first, then files with something left to do, then the rest.
const attention: Record<Status, number> = {
  needsDecision: 0,
  failed: 1,
  remaining: 2,
  skipped: 3,
  copied: 4,
  wouldCopy: 4,
  cancelled: 5,
  inspected: 6,
  wouldClean: 6,
  wouldRemove: 7,
  cleaned: 8,
  removed: 8,
  verified: 9,
};

export function sorted(files: FileView[], by: SortBy): FileView[] {
  const byName = (a: FileView, b: FileView) => a.path.localeCompare(b.path);
  const list = [...files];
  switch (by) {
    case "name":
      return list.sort(byName);
    case "status":
      return list.sort((a, b) => attention[a.status] - attention[b.status] || b.found - a.found || byName(a, b));
    case "found":
      return list.sort((a, b) => b.found - a.found || byName(a, b));
  }
}

/** The label id for a file's status in the list. */
export function statusLabel(file: FileView): string {
  switch (file.status) {
    case "inspected":
      return file.found > 0 ? "app-status-found" : "app-status-nothing";
    case "wouldClean":
      return "app-status-would-clean";
    case "wouldCopy":
      return "app-status-would-copy";
    case "wouldRemove":
      return "app-status-would-remove";
    case "needsDecision":
      return "app-status-needs-decision";
    default:
      return `app-status-${file.status}`;
  }
}

export type Tone = "attention" | "good" | "problem" | "neutral";

export function tone(file: FileView): Tone {
  switch (file.status) {
    case "inspected":
      return file.found > 0 ? "attention" : "good";
    case "cleaned":
    case "verified":
    case "removed":
      return "good";
    case "failed":
    case "remaining":
    case "needsDecision":
      return "problem";
    case "skipped":
    case "copied":
    case "wouldCopy":
      return "attention";
    default:
      return "neutral";
  }
}

/** The name shown in the list: the last part of the path. */
export function fileName(path: string): string {
  const parts = path.split(/[\\/]/).filter(Boolean);
  return parts[parts.length - 1] ?? path;
}
