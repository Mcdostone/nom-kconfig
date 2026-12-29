import { Graph as Layout, layout } from "@dagrejs/dagre";
import {
  Background,
  Controls,
  type Edge,
  Handle,
  MarkerType,
  type Node,
  type NodeProps,
  Position,
  ReactFlow,
  ReactFlowProvider,
  useNodesState,
  useReactFlow,
} from "@xyflow/react";
import "@xyflow/react/dist/base.css";
import { useEffect, useMemo, useState } from "react";
import { type Relation, type SymbolInfo, type Symbols, collectSymbols } from "./symbols";
import type { Json } from "./Tree";

type SymbolNode = Node<SymbolInfo, "symbol">;

/** Placing the nodes would freeze the page above this size. */
const MAX_SYMBOLS = 400;
const HEIGHT = 48;

const STYLES: Record<Relation, { color: string; dash?: string }> = {
  depends: { color: "var(--symbol)" },
  selects: { color: "var(--keyword)", dash: "6 4" },
  implies: { color: "var(--type)", dash: "2 4" },
};

const nodeTypes = { symbol: SymbolCard };

export default function Graph({ ast }: Readonly<{ ast: Json }>) {
  const symbols = useMemo(() => collectSymbols(ast), [ast]);
  const count = symbols.symbols.length;
  if (count === 0 || count > MAX_SYMBOLS) {
    return (
      <p className="p-6 text-center text-muted">
        {count === 0
          ? "No symbol to show, add a config first."
          : `${count} symbols are too many for the graph, use the tree instead.`}
      </p>
    );
  }
  return (
    <ReactFlowProvider>
      <Flow symbols={symbols} />
    </ReactFlowProvider>
  );
}

function Flow({ symbols }: Readonly<{ symbols: Symbols }>) {
  const [nodes, setNodes, onNodesChange] = useNodesState<SymbolNode>([]);
  const [focused, setFocused] = useState<string>();
  const { fitView } = useReactFlow();
  const names = symbols.symbols.map(({ name }) => name).join("\n");

  useEffect(() => setNodes(place(symbols)), [symbols, setNodes]);
  // Keep the position chosen by the user as long as the symbols are the same.
  useEffect(() => {
    const frame = requestAnimationFrame(() => fitView({ maxZoom: 1 }));
    return () => cancelAnimationFrame(frame);
  }, [names, fitView]);

  const edges = useMemo(
    () =>
      symbols.links.map(({ from, to, relation, negated }): Edge => {
        const { color, dash } = STYLES[relation];
        const dimmed = focused !== undefined && focused !== from && focused !== to;
        return {
          id: [from, to, relation, negated].join(" "),
          source: from,
          target: to,
          label: negated ? "not" : undefined,
          labelStyle: { fill: "var(--muted)" },
          labelBgStyle: { fill: "var(--sheet)" },
          markerEnd: { type: MarkerType.ArrowClosed, color },
          style: {
            stroke: color,
            strokeWidth: 1.5,
            strokeDasharray: dash,
            opacity: dimmed ? 0.15 : 1,
            transition: "opacity 0.15s",
          },
          ariaLabel: `${from} ${relation} ${negated ? "not " : ""}${to}`,
        };
      }),
    [symbols, focused],
  );

  return (
    <div className="h-full flex flex-col">
      <ReactFlow
        className="flex-1 min-h-0"
        nodes={nodes}
        edges={edges}
        nodeTypes={nodeTypes}
        onNodesChange={onNodesChange}
        onNodeMouseEnter={(_, node) => setFocused(node.id)}
        onNodeMouseLeave={() => setFocused(undefined)}
        nodesConnectable={false}
        deleteKeyCode={null}
        minZoom={0.1}
        fitView
        fitViewOptions={{ maxZoom: 1 }}
      >
        <Background gap={24} color="var(--line)" />
        <Controls
          showInteractive={false}
          className="m-3! b b-line rounded-lg overflow-hidden bg-sheet [&_button]:(size-7 p-1.5 flex items-center justify-center cursor-pointer) [&_button:hover]:bg-ink/8 [&_svg]:(size-full fill-ink)"
        />
      </ReactFlow>
      <Legend />
    </div>
  );
}

function SymbolCard({ data }: Readonly<NodeProps<SymbolNode>>) {
  return (
    <div
      title={data.prompt}
      className={`size-full px-3 flex flex-col items-center justify-center rounded-lg b font-mono text-[13px] leading-tight ${
        data.defined ? "bg-sheet b-symbol/50" : "bg-frame b-dashed b-muted text-muted"
      }`}
    >
      <Handle type="target" position={Position.Top} className="invisible" />
      <span className={data.defined ? "text-symbol" : undefined}>{data.name}</span>
      <span className={data.type ? "text-type text-[11px]" : "text-muted text-[11px]"}>
        {data.type ?? (data.defined ? "no type" : "not defined")}
      </span>
      <Handle type="source" position={Position.Bottom} className="invisible" />
    </div>
  );
}

function Legend() {
  return (
    <ul className="flex flex-wrap gap-x-4 px-4 py-2 b-t b-dashed b-line text-xs text-muted">
      {Object.entries(STYLES).map(([relation, { color, dash }]) => (
        <li key={relation} className="flex items-center gap-1.5">
          <svg width="22" height="2" aria-hidden="true">
            <line x2="22" y1="1" y2="1" stroke={color} strokeWidth="2" strokeDasharray={dash} />
          </svg>
          {relation}
        </li>
      ))}
    </ul>
  );
}

function place({ symbols, links }: Symbols): SymbolNode[] {
  const graph = new Layout();
  graph.setGraph({ rankdir: "TB", nodesep: 28, ranksep: 64 });
  graph.setDefaultEdgeLabel(() => ({}));
  for (const { name } of symbols) {
    graph.setNode(name, { width: Math.max(130, name.length * 8 + 28), height: HEIGHT });
  }
  for (const { from, to } of links) {
    graph.setEdge(from, to);
  }
  layout(graph);
  return symbols.map((data) => {
    const { x, y, width, height } = graph.node(data.name);
    return {
      id: data.name,
      type: "symbol",
      data,
      width,
      height,
      // Dagre gives the center.
      position: { x: x - width / 2, y: y - height / 2 },
    };
  });
}
