/** Cargo features changing what is parsed. */
export const FEATURES = [
  { name: "kconfiglib", description: "configdefault, osource, rsource, def_int…" },
  { name: "glob-wildcard", description: "wildcards in source" },
  { name: "named-choice", description: "choice with a name" },
] as const;

export type Feature = (typeof FEATURES)[number]["name"];

/** The parser is compiled once per combination, named after the features joined with `_`. */
const VARIANTS = [
  "standard",
  "named-choice",
  "glob-wildcard",
  "glob-wildcard_named-choice",
  "kconfiglib",
] as const;

export type Variant = (typeof VARIANTS)[number];

export const DEFAULT_VARIANT: Variant = "standard";

/** The first links do not contain the features: these were always enabled. */
export const LEGACY_VARIANT: Variant = "kconfiglib";

export function isVariant(value: unknown): value is Variant {
  return VARIANTS.some((variant) => variant === value);
}

/** Whether the feature is enabled by `kconfiglib`, and cannot be disabled on its own. */
export function isIncluded(variant: Variant, feature: Feature): boolean {
  return variant === "kconfiglib" && feature !== "kconfiglib";
}

export function isEnabled(variant: Variant, feature: Feature): boolean {
  return isIncluded(variant, feature) || variant.split("_").includes(feature);
}

export function toggle(variant: Variant, feature: Feature): Variant {
  if (feature === "kconfiglib") {
    return variant === "kconfiglib" ? "standard" : "kconfiglib";
  }
  const enabled = FEATURES.map(({ name }) => name).filter(
    (name) => isEnabled(variant, name) !== (name === feature),
  );
  const toggled = enabled.join("_");
  return isVariant(toggled) ? toggled : "standard";
}
