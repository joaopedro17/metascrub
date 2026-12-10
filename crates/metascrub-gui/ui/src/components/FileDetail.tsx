import type { FileView, Labels, Level } from "../api";
import { fileName, statusLabel, tone } from "../state";

interface Props {
  file: FileView | null;
  labels: Labels;
  showValues: boolean;
  busy: boolean;
  onDecide: (file: FileView, choice: "accept" | "reject") => void;
}

const levels: Level[] = ["high", "medium", "low"];

export function FileDetail({ file, labels, showValues, busy, onDecide }: Props) {
  if (!file) {
    return <p className="hint">{labels["app-select-file"]}</p>;
  }
  const hasValues = file.findings.some((f) => f.values.length > 0);
  return (
    <article className="detail" aria-labelledby="detail-title">
      <h2 id="detail-title">{fileName(file.path)}</h2>
      <p className="path">
        {file.path} <span className="kind">({file.kind})</span>
      </p>
      {file.output && (
        <p>
          {labels["app-saved-as"]} <span className="path">{file.output}</span>
        </p>
      )}
      <p className={`status-line ${tone(file)}`}>{labels[statusLabel(file)]}</p>
      {file.message && <p>{file.message}</p>}
      {file.status === "needsDecision" && (
        <div className="actions">
          <button type="button" disabled={busy} onClick={() => onDecide(file, "accept")}>
            {labels["app-decision-accept"]}
          </button>
          <button type="button" disabled={busy} onClick={() => onDecide(file, "reject")}>
            {labels["app-decision-reject"]}
          </button>
        </div>
      )}
      {levels.map((level) => {
        const findings = file.findings.filter((f) => f.level === level);
        if (findings.length === 0) return null;
        return (
          <section key={level} className={`risk ${level}`}>
            <h3>{labels[`risk-${level}`]}</h3>
            <ul>
              {findings.map((finding, i) => (
                <li key={i}>
                  <span className="what">{finding.what}</span>
                  {showValues && finding.values.length > 0 && (
                    <span className="values">: {finding.values.join("; ")}</span>
                  )}{" "}
                  <span className="outcome">— {finding.outcome}</span>
                </li>
              ))}
            </ul>
          </section>
        );
      })}
      {!showValues && hasValues && <p className="hint">{labels["app-values-hidden"]}</p>}
      {file.checksums && (
        <dl className="checksums">
          <dt>{file.checksums.after ? labels["checksum-before"] : labels["checksum"]}</dt>
          <dd>{file.checksums.before}</dd>
          {file.checksums.after && (
            <>
              <dt>{labels["checksum-after"]}</dt>
              <dd>{file.checksums.after}</dd>
            </>
          )}
        </dl>
      )}
    </article>
  );
}
