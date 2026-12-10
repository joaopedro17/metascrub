import { useRef, type KeyboardEvent } from "react";
import type { FileView, Labels } from "../api";
import { fileName, statusLabel, tone } from "../state";

interface Props {
  files: FileView[];
  selected: string | null;
  onSelect: (source: string) => void;
  labels: Labels;
}

const marks = { attention: "●", good: "✓", problem: "!", neutral: "○" };

export function FileList({ files, selected, onSelect, labels }: Props) {
  const list = useRef<HTMLUListElement>(null);

  // Up and down move through the list, like a file manager.
  const onKeyDown = (event: KeyboardEvent<HTMLUListElement>) => {
    if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
    event.preventDefault();
    const index = files.findIndex((f) => f.source === selected);
    const next = event.key === "ArrowDown" ? Math.min(index + 1, files.length - 1) : Math.max(index - 1, 0);
    const file = files[next];
    if (!file) return;
    onSelect(file.source);
    list.current?.querySelectorAll("button")[next]?.focus();
  };

  return (
    <ul className="file-list" ref={list} onKeyDown={onKeyDown}>
      {files.map((file) => {
        const t = tone(file);
        return (
          <li key={file.source}>
            <button
              type="button"
              className={`file-row ${t}`}
              data-path={file.path}
              aria-current={file.source === selected ? "true" : undefined}
              onClick={() => onSelect(file.source)}
            >
              <span className="mark" aria-hidden="true">
                {marks[t]}
              </span>
              <span className="name" title={file.path}>
                {fileName(file.path)}
              </span>
              <span className="status">{labels[statusLabel(file)]}</span>
              {file.found > 0 && <span className="count">{file.found}</span>}
            </button>
          </li>
        );
      })}
    </ul>
  );
}
