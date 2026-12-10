import { describe, expect, it } from "vitest";
import type { FileView } from "./api";
import { canClean, fileName, initialState, reducer, sorted, statusLabel, tone } from "./state";

const file = (source: string, status: FileView["status"], found = 0): FileView => ({
  path: source,
  source,
  output: null,
  kind: "JPEG image",
  status,
  message: null,
  found,
  findings: [],
  checksums: null,
});

describe("reducer", () => {
  it("starts over when new files are dropped", () => {
    const busy = { ...initialState, files: [file("a.jpg", "inspected", 2)], command: "inspect" as const };
    const state = reducer(busy, { type: "queued", paths: ["b.jpg"] });
    expect(state.paths).toEqual(["b.jpg"]);
    expect(state.files).toEqual([]);
    expect(state.command).toBeNull();
  });

  it("follows a run from start to summary", () => {
    let state = reducer({ ...initialState, paths: ["a.jpg"] }, { type: "started", command: "inspect", update: false });
    expect(state.running).toBe(true);
    state = reducer(state, { type: "run", event: { type: "planned", total: 1 } });
    state = reducer(state, { type: "run", event: { type: "fileFinished", file: file("a.jpg", "inspected", 3) } });
    expect(state.progress).toEqual({ done: 1, total: 1 });
    expect(state.selected).toBe("a.jpg");
    state = reducer(state, { type: "run", event: { type: "finished", summary: ["1 file inspected"] } });
    expect(state.running).toBe(false);
    expect(state.summary).toEqual(["1 file inspected"]);
  });

  it("replaces a file cleaned again after a decision, keeping the others", () => {
    const before = {
      ...initialState,
      command: "clean" as const,
      files: [file("a.docx", "needsDecision", 1), file("b.jpg", "cleaned", 2)],
      selected: "a.docx",
    };
    let state = reducer(before, { type: "started", command: "clean", update: true });
    state = reducer(state, { type: "run", event: { type: "fileFinished", file: file("a.docx", "cleaned", 1) } });
    expect(state.files.map((f) => f.status)).toEqual(["cleaned", "cleaned"]);
    expect(state.selected).toBe("a.docx");
  });
});

describe("canClean", () => {
  it("offers Clean only after an inspect that found something", () => {
    const inspected = { ...initialState, command: "inspect" as const, files: [file("a.jpg", "inspected", 1)] };
    expect(canClean(inspected)).toBe(true);
    expect(canClean({ ...inspected, files: [file("a.txt", "inspected", 0)] })).toBe(false);
    expect(canClean({ ...inspected, running: true })).toBe(false);
    expect(canClean({ ...inspected, command: "clean" })).toBe(false);
  });
});

describe("sorted", () => {
  const files = [file("b.jpg", "inspected", 1), file("a.txt", "inspected", 0), file("c.docx", "failed")];

  it("puts what needs attention first", () => {
    expect(sorted(files, "status").map((f) => f.source)).toEqual(["c.docx", "b.jpg", "a.txt"]);
  });

  it("sorts by name and by what was found", () => {
    expect(sorted(files, "name").map((f) => f.source)).toEqual(["a.txt", "b.jpg", "c.docx"]);
    expect(sorted(files, "found")[0]?.source).toBe("b.jpg");
  });

  it("leaves the list it was given alone", () => {
    sorted(files, "name");
    expect(files[0]?.source).toBe("b.jpg");
  });
});

describe("status", () => {
  it("names every status with a label from the catalog", () => {
    expect(statusLabel(file("a", "inspected", 2))).toBe("app-status-found");
    expect(statusLabel(file("a", "inspected", 0))).toBe("app-status-nothing");
    expect(statusLabel(file("a", "needsDecision"))).toBe("app-status-needs-decision");
    expect(statusLabel(file("a", "cleaned"))).toBe("app-status-cleaned");
  });

  it("gives problems their own tone", () => {
    expect(tone(file("a", "failed"))).toBe("problem");
    expect(tone(file("a", "cleaned"))).toBe("good");
    expect(tone(file("a", "inspected", 1))).toBe("attention");
  });
});

describe("fileName", () => {
  it("shows the last part of Unix and Windows paths", () => {
    expect(fileName("/home/jane/photo.jpg")).toBe("photo.jpg");
    expect(fileName("C:\\Users\\Jane\\photo.jpg")).toBe("photo.jpg");
    expect(fileName("photos/")).toBe("photos");
  });
});
