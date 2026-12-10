// A native <dialog>: it keeps keyboard focus inside while open and closes
// with Escape, which screen readers and keyboard users expect.
import { useEffect, useRef, type ReactNode } from "react";

interface Props {
  open: boolean;
  onClose: () => void;
  title: string;
  closeLabel?: string;
  className?: string;
  children: ReactNode;
}

export function Dialog({ open, onClose, title, closeLabel, className, children }: Props) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const dialog = ref.current;
    if (!dialog) return;
    if (open && !dialog.open) dialog.showModal();
    if (!open && dialog.open) dialog.close();
  }, [open]);
  return (
    <dialog ref={ref} className={className} aria-labelledby="dialog-title" onClose={onClose}>
      <header className="dialog-header">
        <h2 id="dialog-title">{title}</h2>
        {closeLabel && (
          <button type="button" className="quiet" onClick={onClose}>
            {closeLabel}
          </button>
        )}
      </header>
      {children}
    </dialog>
  );
}
