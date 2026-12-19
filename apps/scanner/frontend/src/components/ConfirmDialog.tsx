import { useEffect, useRef, type ReactNode } from "react";
import { createPortal } from "react-dom";

/**
 * One question before an operation (ADR-0036, decision 3): what will
 * happen, said in full, and two ways out. The cancelling control holds the
 * focus when the dialog opens and the Escape key is the same as pressing
 * it; the confirming control names the operation and is never the default.
 *
 * It is put on the page itself and not into the panel that asks: the column
 * of the panels cuts what reaches out of it, and on a window 1,100 to 1,270
 * points wide it cut the beginning of every line of the question (2026-12-17).
 */
interface ConfirmDialogProps {
  title: string;
  children: ReactNode;
  confirmLabel: string;
  cancelLabel: string;
  busy?: boolean;
  onConfirm: () => void;
  onCancel: () => void;
}

export function ConfirmDialog({
  title,
  children,
  confirmLabel,
  cancelLabel,
  busy = false,
  onConfirm,
  onCancel,
}: ConfirmDialogProps) {
  const cancel = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    cancel.current?.focus();
  }, []);
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") onCancel();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onCancel]);

  return createPortal(
    <div className="modal-backdrop" role="presentation">
      <div className="modal" role="dialog" aria-modal="true" aria-labelledby="confirm-title">
        <h3 id="confirm-title" className="modal-title">
          {title}
        </h3>
        <div className="modal-body">{children}</div>
        <div className="modal-actions">
          <button
            ref={cancel}
            className="button button--quiet"
            type="button"
            onClick={onCancel}
            disabled={busy}
          >
            {cancelLabel}
          </button>
          <button
            className="button button--service"
            type="button"
            onClick={onConfirm}
            disabled={busy}
          >
            {confirmLabel}
          </button>
        </div>
      </div>
    </div>,
    document.querySelector(".app-shell") ?? document.body,
  );
}
