import { type KeyboardEvent, useMemo, useRef } from "react";
import { highlight } from "./highlight";

type Props = {
  value: string;
  errorLine?: number;
  onChange(value: string): void;
};

/** A transparent textarea on top of the code highlighted by shiki. */
export function Editor({ value, errorLine, onChange }: Readonly<Props>) {
  const html = useMemo(() => highlight(value, "kconfig"), [value]);
  const lines = value.split("\n").length;
  // Escape then Tab leaves the editor, for keyboard users.
  const tabLeaves = useRef(false);

  function onKeyDown(event: KeyboardEvent<HTMLTextAreaElement>) {
    if (event.key === "Escape") {
      tabLeaves.current = true;
      return;
    }
    if (event.key === "Shift") {
      return;
    }
    const insertsTab = event.key === "Tab" && !event.shiftKey && !tabLeaves.current;
    tabLeaves.current = false;
    if (insertsTab) {
      event.preventDefault();
      insert("\t");
    } else if (event.key === "Enter" && !event.nativeEvent.isComposing) {
      event.preventDefault();
      const { value, selectionStart } = event.currentTarget;
      const line = value.slice(value.lastIndexOf("\n", selectionStart - 1) + 1, selectionStart);
      insert("\n" + line.match(/^[ \t]*/)![0]);
    }
  }

  return (
    <div className="h-full overflow-auto grid grid-cols-[auto_1fr] focus-within:shadow-[inset_0_2px_var(--symbol)]">
      <div
        className="sticky left-0 z-2 py-3 pl-4 pr-3 text-right text-muted bg-sheet select-none font-mono text-[13px] leading-$row"
        aria-hidden="true"
      >
        {Array.from({ length: lines }, (_, index) => (
          <div key={index} className={index + 1 === errorLine ? "text-danger font-500" : undefined}>
            {index + 1}
          </div>
        ))}
      </div>
      <div className="code relative min-w-max py-3 pl-1.5 pr-4">
        {errorLine !== undefined && (
          <div
            className="absolute inset-x-0 mt-3 h-$row bg-danger/12"
            style={{ top: `calc(${errorLine - 1} * var(--row))` }}
          />
        )}
        <div className="relative" aria-hidden="true" dangerouslySetInnerHTML={{ __html: html }} />
        <textarea
          className="absolute inset-0 size-full py-3 pl-1.5 pr-4 b-0 outline-none resize-none overflow-hidden text-transparent caret-ink bg-transparent"
          aria-label="Kconfig source"
          value={value}
          onChange={(event) => onChange(event.target.value)}
          onKeyDown={onKeyDown}
          spellCheck={false}
          autoCapitalize="off"
          autoComplete="off"
          wrap="off"
        />
      </div>
    </div>
  );
}

/** Deprecated, but this is the only way to keep the undo history of the browser. */
function insert(text: string) {
  document.execCommand("insertText", false, text);
}
