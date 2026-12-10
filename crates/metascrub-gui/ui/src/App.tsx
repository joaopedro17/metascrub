// A first window to try the commands: drop files, inspect or clean them,
// watch progress, stop. The real screens come in the next step (PR C).
import { useEffect, useState } from "react";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { onRun, start, stop, uiText, type FileView, type Labels } from "./api";

export function App() {
  const [labels, setLabels] = useState<Labels>({});
  const [paths, setPaths] = useState<string[]>([]);
  const [files, setFiles] = useState<FileView[]>([]);
  const [progress, setProgress] = useState<{ done: number; total: number } | null>(null);
  const [summary, setSummary] = useState<string[]>([]);
  const [running, setRunning] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    uiText().then(setLabels, (e) => setError(String(e)));
  }, []);

  useEffect(() => {
    document.documentElement.lang = labels.language ?? "en";
  }, [labels]);

  useEffect(() => {
    const unlisten = onRun((event) => {
      switch (event.type) {
        case "planned":
          setProgress({ done: 0, total: event.total });
          break;
        case "fileFinished":
          setFiles((list) => [...list, event.file]);
          setProgress((p) => p && { ...p, done: p.done + 1 });
          break;
        case "finished":
          setSummary(event.summary);
          setRunning(false);
          break;
      }
    });
    return () => {
      unlisten.then((f) => f());
    };
  }, []);

  useEffect(() => {
    const unlisten = getCurrentWebview().onDragDropEvent((event) => {
      if (event.payload.type === "drop") {
        setPaths(event.payload.paths);
      }
    });
    return () => {
      unlisten.then((f) => f());
    };
  }, []);

  const run = (command: "inspect" | "clean") => {
    setFiles([]);
    setSummary([]);
    setError(null);
    setRunning(true);
    start({ command, paths }).catch((e) => {
      setRunning(false);
      setError(String(e));
    });
  };

  const label = (id: string) => labels[id] ?? "";

  return (
    <main>
      <section className="drop" aria-live="polite">
        {paths.length === 0 ? label("app-drop-here") : paths.join(", ")}
      </section>
      <div className="actions">
        <button disabled={running || paths.length === 0} onClick={() => run("inspect")}>
          {label("app-inspect")}
        </button>
        <button disabled={running || paths.length === 0} onClick={() => run("clean")}>
          {label("app-clean")}
        </button>
        <button disabled={!running} onClick={() => stop()}>
          {label("app-stop")}
        </button>
        {progress && running && (
          <progress value={progress.done} max={Math.max(progress.total, 1)} />
        )}
      </div>
      {error && <p role="alert">{error}</p>}
      {summary.length > 0 && <p className="summary">{summary.join(", ")}</p>}
      <ul className="files">
        {files.map((file) => (
          <li key={file.path}>
            <strong>{file.path}</strong> <span className="kind">({file.kind})</span>
            {file.output && <span> → {file.output}</span>}
            {file.message && <p>{file.message}</p>}
            <ul>
              {file.findings.map((finding, i) => (
                <li key={i} className={finding.level}>
                  {finding.what}
                  {finding.value && <>: {finding.value}</>} — {finding.outcome}
                </li>
              ))}
            </ul>
          </li>
        ))}
      </ul>
    </main>
  );
}
