import type { Labels } from "../api";
import { Dialog } from "./Dialog";

interface Props {
  open: boolean;
  onCancel: () => void;
  onConfirm: () => void;
  labels: Labels;
}

/** Asked every time before originals are overwritten. */
export function ConfirmReplace({ open, onCancel, onConfirm, labels }: Props) {
  return (
    <Dialog open={open} onClose={onCancel} title={labels["app-confirm-title"] ?? ""} className="confirm">
      <p>{labels["app-confirm-body"]}</p>
      <div className="actions end">
        {/* Cancel comes first so Enter on the opened dialog doesn't replace anything. */}
        <button type="button" autoFocus onClick={onCancel}>
          {labels["app-cancel"]}
        </button>
        <button type="button" className="danger" onClick={onConfirm}>
          {labels["app-confirm-yes"]}
        </button>
      </div>
    </Dialog>
  );
}
