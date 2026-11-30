import { ExternalLink, Trash2 } from "lucide-react";
import { useEffect, useState } from "react";
import { IconButton } from "../../components/IconButton";
import type { CaptureItem } from "../../lib/types";

export function urlError(value: string): string | undefined {
  const trimmed = value.trim();
  if (!trimmed) return "Enter a link.";
  if (trimmed.length > 8192) return "Link is too long.";
  try {
    const url = new URL(trimmed);
    if (url.protocol !== "http:" && url.protocol !== "https:") {
      return "Only http and https links are supported.";
    }
  } catch {
    return "Enter a valid http or https link.";
  }
  return undefined;
}

function messageFor(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return "Could not update this link.";
}

interface CaptureListProps {
  items: CaptureItem[];
  invalidIds: string[];
  onUpdate: (id: string, url: string) => Promise<void>;
  onRemove: (id: string) => void;
  onOpen: (url: string) => void;
  onDraftValidity: (id: string, invalid: boolean) => void;
}

export function CaptureList({
  items,
  invalidIds,
  onUpdate,
  onRemove,
  onOpen,
  onDraftValidity,
}: CaptureListProps) {
  return (
    <ul className="capture-list" aria-label="Captured links">
      {items.map((item, index) => (
        <CaptureRow
          key={item.id}
          item={item}
          index={index}
          persistedInvalid={invalidIds.includes(item.id)}
          onUpdate={onUpdate}
          onRemove={onRemove}
          onOpen={onOpen}
          onDraftValidity={onDraftValidity}
        />
      ))}
    </ul>
  );
}

interface CaptureRowProps {
  item: CaptureItem;
  index: number;
  persistedInvalid: boolean;
  onUpdate: (id: string, url: string) => Promise<void>;
  onRemove: (id: string) => void;
  onOpen: (url: string) => void;
  onDraftValidity: (id: string, invalid: boolean) => void;
}

function CaptureRow({
  item,
  index,
  persistedInvalid,
  onUpdate,
  onRemove,
  onOpen,
  onDraftValidity,
}: CaptureRowProps) {
  const [draft, setDraft] = useState(item.url);
  const [localError, setLocalError] = useState<string | undefined>();
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    setDraft(item.url);
    setLocalError(undefined);
    onDraftValidity(item.id, false);
  }, [item.id, item.url, onDraftValidity]);

  const error =
    localError ??
    (persistedInvalid
      ? "This link is invalid or already appears in the list."
      : undefined);

  const change = (value: string) => {
    setDraft(value);
    const nextError = urlError(value);
    setLocalError(nextError);
    onDraftValidity(item.id, Boolean(nextError));
  };

  const commit = async () => {
    const value = draft.trim();
    const nextError = urlError(value);
    if (nextError) {
      setLocalError(nextError);
      onDraftValidity(item.id, true);
      return;
    }
    if (value === item.url) {
      setLocalError(undefined);
      onDraftValidity(item.id, false);
      return;
    }

    setSaving(true);
    try {
      await onUpdate(item.id, value);
      setLocalError(undefined);
      onDraftValidity(item.id, false);
    } catch (reason) {
      setLocalError(messageFor(reason));
      onDraftValidity(item.id, true);
    } finally {
      setSaving(false);
    }
  };

  return (
    <li className="capture-row">
      <input
        className="capture-row__input"
        aria-label={`Link ${index + 1}`}
        aria-invalid={error ? true : undefined}
        aria-describedby={error ? `${item.id}-error` : undefined}
        value={draft}
        onChange={(event) => change(event.target.value)}
        onBlur={() => {
          void commit();
        }}
        onKeyDown={(event) => {
          if (event.key === "Enter") {
            event.preventDefault();
            void commit();
          }
          if (event.key === "Escape") {
            setDraft(item.url);
            setLocalError(undefined);
            onDraftValidity(item.id, false);
          }
        }}
        disabled={saving}
        spellCheck={false}
      />
      <div className="capture-row__actions">
        <IconButton
          label="Open in browser"
          disabled={Boolean(error)}
          onClick={() => onOpen(draft)}
        >
          <ExternalLink size={16} />
        </IconButton>
        <IconButton
          label="Remove link"
          onClick={() => onRemove(item.id)}
        >
          <Trash2 size={16} />
        </IconButton>
      </div>
      {error ? (
        <p id={`${item.id}-error`} className="field__error" role="alert">
          {error}
        </p>
      ) : null}
    </li>
  );
}
