import { FEATURES, type Variant, isEnabled, isIncluded, toggle } from "./features";
import type { Variable } from "./share";

/** The id identifies the row while its name is being typed. */
export type Row = Variable & { id: number };

let lastId = 0;

export function toRow({ name, value }: Variable): Row {
  lastId += 1;
  return { id: lastId, name, value };
}

type Props = {
  variables: Row[];
  variant: Variant;
  onVariables(variables: Row[]): void;
  onVariant(variant: Variant): void;
};

export function Configuration({ variables, variant, onVariables, onVariant }: Readonly<Props>) {
  function update(id: number, change: Partial<Variable>) {
    onVariables(variables.map((v) => (v.id === id ? { ...v, ...change } : v)));
  }

  return (
    <section className="frame" aria-label="Configuration">
      <h2 className="frame-header">
        <span className="i-ph-sliders-horizontal" />
        <span>Configuration</span>
      </h2>
      <div className="sheet overflow-auto p-4 flex flex-col gap-4">
        <fieldset>
          <legend className="mb-2 text-muted">Variables</legend>
          <div className="flex flex-wrap gap-2 font-mono text-[13px]">
            {variables.map(({ id, name, value }) => (
              <span
                key={id}
                className="flex items-center h-7 pl-2 b b-symbol/30 rounded-md bg-symbol/10 focus-within:b-symbol"
              >
                <input
                  className="field-sizing-content min-w-[4ch] max-w-[24ch] text-symbol outline-none placeholder:text-muted"
                  aria-label="Variable name"
                  placeholder="NAME"
                  value={name}
                  onChange={(event) => update(id, { name: event.target.value })}
                />
                <span className="px-1.5 text-muted">=</span>
                <input
                  className="field-sizing-content min-w-[5ch] max-w-[24ch] outline-none placeholder:text-muted"
                  aria-label={`Value of ${name || "the variable"}`}
                  placeholder="value"
                  value={value}
                  onChange={(event) => update(id, { value: event.target.value })}
                />
                <button
                  type="button"
                  className="icon-button size-6 text-xs"
                  aria-label={`Remove ${name || "the variable"}`}
                  onClick={() => onVariables(variables.filter((v) => v.id !== id))}
                >
                  <span className="i-ph-x" />
                </button>
              </span>
            ))}
            <button
              type="button"
              className="focus h-7 px-2 flex items-center gap-1 b b-dashed b-line rounded-md text-muted cursor-pointer transition-colors hover:(text-ink b-muted)"
              onClick={() => onVariables([...variables, toRow({ name: "", value: "" })])}
            >
              <span className="i-ph-plus" />
              <span>Add</span>
            </button>
          </div>
        </fieldset>
        <fieldset>
          <legend className="mb-2 text-muted">Features</legend>
          {FEATURES.map(({ name, description }) => {
            const included = isIncluded(variant, name);
            return (
              <label
                key={name}
                className={`flex items-baseline gap-2 py-0.5 ${included ? "cursor-not-allowed" : "cursor-pointer"}`}
              >
                <input
                  type="checkbox"
                  className="focus accent-symbol translate-y-0.5"
                  checked={isEnabled(variant, name)}
                  disabled={included}
                  onChange={() => onVariant(toggle(variant, name))}
                />
                <span className={`font-mono text-[13px] ${included ? "text-muted" : ""}`}>{name}</span>
                <span className="text-xs text-muted">
                  {included ? "included in kconfiglib" : description}
                </span>
              </label>
            );
          })}
        </fieldset>
      </div>
    </section>
  );
}
