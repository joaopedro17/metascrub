import type { Labels } from "../api";
import { openReleases } from "../api";
import { Dialog } from "./Dialog";

const limits = [
  "app-limit-visible",
  "app-limit-watermarks",
  "app-limit-anonymity",
  "app-limit-delete",
  "app-limit-unreadable",
  "app-limit-content",
];

export function AboutPanel({ open, onClose, labels }: { open: boolean; onClose: () => void; labels: Labels }) {
  return (
    <Dialog open={open} onClose={onClose} title={labels["app-about-title"] ?? ""} closeLabel={labels["app-close"]} className="panel">
      <p>
        {labels["app-version"]} {labels.version}
      </p>
      <p>{labels["app-about-text"]}</p>
      <button type="button" onClick={() => openReleases()}>
        {labels["app-releases"]}
      </button>
      <h3>{labels["app-limits-title"]}</h3>
      <ul className="limits">
        {limits.map((id) => (
          <li key={id}>{labels[id]}</li>
        ))}
      </ul>
    </Dialog>
  );
}
