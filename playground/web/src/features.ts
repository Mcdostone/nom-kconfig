/** Cargo features changing what is parsed. Each one enables those after it. */
export const FEATURES = [
  { name: "kconfiglib", description: "configdefault, osource, rsource, def_int…" },
  { name: "glob-wildcard", description: "wildcards in source" },
  { name: "named-choice", description: "choice with a name" },
] as const;

/** The parser is compiled once per combination, named after its first enabled feature. */
export type Variant = (typeof FEATURES)[number]["name"] | "standard";

export const DEFAULT_VARIANT: Variant = "standard";

/** The first links do not contain the features: these were always enabled. */
export const LEGACY_VARIANT: Variant = "kconfiglib";

export function isVariant(value: unknown): value is Variant {
  return value === "standard" || FEATURES.some(({ name }) => name === value);
}

export function isEnabled(variant: Variant, index: number): boolean {
  const first = FEATURES.findIndex(({ name }) => name === variant);
  return first !== -1 && index >= first;
}

/** Enabling a feature enables those it needs, disabling it disables those needing it. */
export function toggle(variant: Variant, index: number): Variant {
  return FEATURES[isEnabled(variant, index) ? index + 1 : index]?.name ?? "standard";
}
