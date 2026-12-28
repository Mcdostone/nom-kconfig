import { type KeyboardEvent, useMemo, useRef } from "react";
import { highlight } from "./highlight";

type Props = {
  value: string;
  errorLine?: number;
  onChange(value: string): void;
};

/** A transparent textarea on top of the code highlighted by shiki. */
export function Editor({ value, errorLine, onChange }: Props) {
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
    <div className="editor">
      <div className="gutter" aria-hidden="true">
        {Array.from({ length: lines }, (_, index) => (
          <div key={index} className={index + 1 === errorLine ? "error-line" : undefined}>
            {index + 1}
          </div>
        ))}
      </div>
      <div className="code">
        {errorLine !== undefined && (
          <div className="error-marker" style={{ top: `calc(${errorLine - 1} * var(--line))` }} />
        )}
        <div className="highlighted" aria-hidden="true" dangerouslySetInnerHTML={{ __html: html }} />
        <textarea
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
