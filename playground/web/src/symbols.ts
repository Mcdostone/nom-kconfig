import type { Json } from "./Tree";

export type Relation = "depends" | "selects" | "implies";
export type SymbolInfo = { name: string; type?: string; prompt?: string; defined: boolean };
export type Link = { from: string; to: string; relation: Relation; negated: boolean };
export type Symbols = { symbols: SymbolInfo[]; links: Link[] };

type Fields = { [key: string]: Json };
type Reference = { name: string; negated: boolean };

function isFields(value: Json | undefined): value is Fields {
  return value !== null && typeof value === "object" && !Array.isArray(value);
}

/** Symbols used by an expression. */
function references(value: Json | undefined, negated = false): Reference[] {
  if (Array.isArray(value)) {
    return value.flatMap((item) => references(item, negated));
  }
  if (!isFields(value)) {
    return [];
  }
  return Object.entries(value).flatMap(([key, content]) =>
    key === "NonConstant" && typeof content === "string"
      ? [{ name: content, negated }]
      : references(content, key === "Not" ? !negated : negated),
  );
}

/** Relations between the symbols, including those inherited from menus, choices and ifs. */
export function collectSymbols(ast: Json): Symbols {
  const symbols = new Map<string, SymbolInfo>();
  const links = new Map<string, Link>();

  function symbol(name: string): SymbolInfo {
    let info = symbols.get(name);
    if (!info) {
      info = { name, defined: false };
      symbols.set(name, info);
    }
    return info;
  }

  function link(from: string, { name: to, negated }: Reference, relation: Relation) {
    if (from !== to) {
      symbol(to);
      links.set([from, to, relation, negated].join("\n"), { from, to, relation, negated });
    }
  }

  function dependencies(attributes: Json | undefined): Reference[] {
    return asArray(attributes).flatMap((attribute) =>
      isFields(attribute)
        ? [
            // The condition of a dependency is a dependency too.
            ...references(attribute.DependsOn),
            ...references(attribute.Requires),
          ]
        : [],
    );
  }

  function visitConfig(config: Fields, inherited: Reference[], defined: boolean) {
    const name = String(config.symbol);
    const info = symbol(name);
    info.defined ||= defined;
    for (const reference of [...inherited, ...dependencies(config.attributes)]) {
      link(name, reference, "depends");
    }
    for (const attribute of asArray(config.attributes).filter(isFields)) {
      const { Type, Prompt, Select, Imply } = attribute;
      if (isFields(Type) && isFields(Type.type)) {
        const [[type, prompt]] = Object.entries(Type.type);
        info.type = type;
        info.prompt = typeof prompt === "string" ? prompt : info.prompt;
      }
      if (isFields(Prompt) && typeof Prompt.prompt === "string") {
        info.prompt = Prompt.prompt;
      }
      if (isFields(Select)) {
        link(name, { name: String(Select.symbol), negated: false }, "selects");
      }
      if (isFields(Imply)) {
        for (const reference of references(Imply.symbol)) {
          link(name, reference, "implies");
        }
      }
    }
  }

  function visit(entries: Json | undefined, inherited: Reference[]) {
    for (const entry of asArray(entries).filter(isFields)) {
      const [[kind, content]] = Object.entries(entry);
      if (!isFields(content)) {
        continue;
      }
      if (kind === "Config" || kind === "MenuConfig" || kind === "ConfigDefault") {
        visitConfig(content, inherited, kind !== "ConfigDefault");
        continue;
      }
      const own = [
        ...references(content.condition),
        ...references(content.depends_on),
        ...dependencies(content.options),
      ];
      visit(content.entries, [...inherited, ...own]);
    }
  }

  visit(isFields(ast) ? ast.entries : [], []);
  return { symbols: [...symbols.values()], links: [...links.values()] };
}

function asArray(value: Json | undefined): Json[] {
  return Array.isArray(value) ? value : [];
}
