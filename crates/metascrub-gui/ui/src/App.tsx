// The main window: drop or choose files, see what's hidden, clean, see the
// result. Everything it says comes from the Rust side, already translated.
import { useCallback, useEffect, useReducer, useRef, useState } from "react";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import {
  choose,
  defaultSettings,
  exportReport,
  loadSettings,
  onRun,
  saveSettings,
  start,
  startupPaths,
  stop,
  uiText,
  type Command,
  type FileView,
  type Labels,
  type Settings,
} from "./api";
import { AboutPanel } from "./components/AboutPanel";
import { ConfirmReplace } from "./components/ConfirmReplace";
import { FileDetail } from "./components/FileDetail";
import { FileList } from "./components/FileList";
import { OptionsPanel } from "./components/OptionsPanel";
import { canClean, initialState, reducer, sorted, type SortBy } from "./state";

export function App() {
  const [state, dispatch] = useReducer(reducer, initialState);
  const [labels, setLabels] = useState<Labels>({});
  const [settings, setSettings] = useState<Settings>(defaultSettings);
  const [sortBy, setSortBy] = useState<SortBy>("status");
  const [dragging, setDragging] = useState(false);
  const [panel, setPanel] = useState<"options" | "about" | "confirm" | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const label = (id: string) => labels[id] ?? "";

  const run = useCallback(
    (command: Command, paths: string[], current: Settings, update = false, overrides = {}) => {
      setError(null);
      setNotice(null);
      dispatch({ type: "started", command, update });
      // Values always come along; the switch only shows or hides them.
      const options = { ...current.options, showValues: true, ...overrides };
      start({ command, paths, output: current.output, options, update }).catch((e) => {
        dispatch({ type: "notStarted" });
        setError(String(e));
      });
    },
    [],
  );

  const inspect = useCallback(
    (paths: string[], current: Settings) => {
      if (paths.length === 0) return;
      dispatch({ type: "queued", paths });
      run("inspect", paths, current);
    },
    [run],
  );

  // Labels, remembered options, and files given on the command line.
  useEffect(() => {
    Promise.all([uiText(), loadSettings(), startupPaths()]).then(([labels, settings, paths]) => {
      setLabels(labels);
      setSettings(settings);
      document.documentElement.lang = labels.language ?? "en";
      inspect(paths, settings);
    }, (e) => setError(String(e)));
  }, [inspect]);

  useEffect(() => {
    const unlisten = onRun((event) => dispatch({ type: "run", event }));
    return () => {
      unlisten.then((f) => f());
    };
  }, []);

  // Dropped files are inspected at once, with the options of the moment.
  const current = useRef({ settings, running: state.running });
  current.current = { settings, running: state.running };
  useEffect(() => {
    const unlisten = getCurrentWebview().onDragDropEvent((event) => {
      const payload = event.payload;
      if (payload.type === "enter" || payload.type === "over") setDragging(true);
      else if (payload.type === "leave") setDragging(false);
      else if (payload.type === "drop") {
        setDragging(false);
        if (!current.current.running) inspect(payload.paths, current.current.settings);
      }
    });
    return () => {
      unlisten.then((f) => f());
    };
  }, [inspect]);

  const changeSettings = (next: Settings) => {
    setSettings(next);
    saveSettings(next).catch((e) => setError(String(e)));
  };

  const chooseAndInspect = async (what: "files" | "folder") => {
    const paths = await choose(what);
    inspect(paths, settings);
  };

  const chooseOutputFolder = async () => {
    const [path] = await choose("folder");
    if (path) changeSettings({ ...settings, output: { kind: "folder", path } });
  };

  const clean = () => {
    if (settings.output.kind === "inPlace") setPanel("confirm");
    else run("clean", state.paths, settings);
  };

  const decide = (file: FileView, choice: "accept" | "reject") =>
    run("clean", [file.source], settings, true, { trackedChanges: choice });

  const save = async (format: "json" | "text") => {
    try {
      const path = await exportReport(format, settings.options.showValues);
      if (path) setNotice(`${label("app-exported")} ${path}`);
    } catch (e) {
      setError(String(e));
    }
  };

  const selected = state.files.find((f) => f.source === state.selected) ?? null;
  const empty = state.paths.length === 0;
  const done = !state.running && state.command !== null;
  const output = settings.output;

  return (
    <div className={`app ${dragging ? "dragging" : ""}`}>
      <header className="top">
        <h1>MetaScrub</h1>
        <div className="actions">
          {!empty && (
            <button type="button" disabled={state.running} onClick={() => chooseAndInspect("files")}>
              {label("app-add-more")}
            </button>
          )}
          <button type="button" onClick={() => setPanel("options")}>
            {label("app-options")}
          </button>
          <button type="button" className="quiet" onClick={() => setPanel("about")}>
            {label("app-about")}
          </button>
        </div>
      </header>

      {error && (
        <p role="alert" className="error">
          {error}
        </p>
      )}

      {empty ? (
        <main className="drop">
          <p>{dragging ? label("app-drop-release") : label("app-drop-here")}</p>
          <div className="actions">
            <button type="button" onClick={() => chooseAndInspect("files")}>
              {label("app-choose-files")}
            </button>
            <button type="button" onClick={() => chooseAndInspect("folder")}>
              {label("app-choose-folder")}
            </button>
          </div>
        </main>
      ) : (
        <main className="results">
          <section className="list" aria-label={label("app-files")}>
            <label className="sort">
              {label("app-sort")}{" "}
              <select value={sortBy} onChange={(e) => setSortBy(e.target.value as SortBy)}>
                <option value="status">{label("app-sort-status")}</option>
                <option value="found">{label("app-sort-found")}</option>
                <option value="name">{label("app-sort-name")}</option>
              </select>
            </label>
            <FileList
              files={sorted(state.files, sortBy)}
              selected={state.selected}
              onSelect={(source) => dispatch({ type: "select", source })}
              labels={labels}
            />
          </section>
          <section className="details">
            <FileDetail
              file={selected}
              labels={labels}
              showValues={settings.options.showValues}
              busy={state.running}
              onDecide={decide}
            />
          </section>
        </main>
      )}

      {!empty && (
        <footer className="bottom">
          <div className="progress" aria-live="polite">
            {state.running ? (
              <>
                <span>{state.stopping ? label("app-stopping") : label("app-working")}</span>
                {state.progress && (
                  <>
                    <progress value={state.progress.done} max={Math.max(state.progress.total, 1)} />
                    <span>
                      {state.progress.done} / {state.progress.total}
                    </span>
                  </>
                )}
              </>
            ) : (
              <strong>{state.summary.join(", ")}</strong>
            )}
          </div>
          {done && state.command === "clean" && state.files.some((f) => f.status === "cleaned") && (
            <p className="limitations">{label("limitations")}</p>
          )}
          {notice && <p aria-live="polite">{notice}</p>}
          <div className="actions">
            {state.running ? (
              <button type="button" disabled={state.stopping} onClick={() => { dispatch({ type: "stopping" }); stop(); }}>
                {label("app-stop")}
              </button>
            ) : (
              <>
                {done && (
                  <>
                    <button type="button" className="quiet" onClick={() => save("text")}>
                      {label("app-export-text")}
                    </button>
                    <button type="button" className="quiet" onClick={() => save("json")}>
                      {label("app-export-json")}
                    </button>
                  </>
                )}
                <span className="where">
                  {output.kind === "nextToOriginal" && label("app-saving-next")}
                  {output.kind === "folder" && `${label("app-saving-folder")} ${output.path}`}
                  {output.kind === "inPlace" && label("app-saving-in-place")}{" "}
                  <button type="button" className="link" onClick={() => setPanel("options")}>
                    {label("app-change")}
                  </button>
                </span>
                <button type="button" className="primary" disabled={!canClean(state)} onClick={clean}>
                  {state.command === "clean" ? label("app-cleaned-all") : label("app-clean")}
                </button>
              </>
            )}
          </div>
        </footer>
      )}

      <OptionsPanel
        open={panel === "options"}
        onClose={() => setPanel(null)}
        settings={settings}
        onChange={changeSettings}
        onChooseFolder={chooseOutputFolder}
        labels={labels}
      />
      <AboutPanel open={panel === "about"} onClose={() => setPanel(null)} labels={labels} />
      <ConfirmReplace
        open={panel === "confirm"}
        onCancel={() => setPanel(null)}
        onConfirm={() => {
          setPanel(null);
          run("clean", state.paths, settings);
        }}
        labels={labels}
      />
    </div>
  );
}
