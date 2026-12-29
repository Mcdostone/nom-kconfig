/** The ways the output can be shown. */
export const VIEWS = [
  { id: "tree", label: "Tree", icon: "i-ph-tree-view" },
  { id: "graph", label: "Graph", icon: "i-ph-graph" },
  { id: "json", label: "JSON", icon: "i-ph-brackets-curly" },
  { id: "debug", label: "Debug", icon: "i-custom-crab" },
] as const;

export type View = (typeof VIEWS)[number]["id"];

/** Also the view of the links created before the view was saved in them. */
export const DEFAULT_VIEW: View = "tree";

export function isView(value: unknown): value is View {
  return VIEWS.some(({ id }) => id === value);
}
