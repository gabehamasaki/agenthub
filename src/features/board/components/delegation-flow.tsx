import type { WorkItem } from "../types/work-item";
import { NODE_HEIGHT, NODE_WIDTH, USER_NODE, layoutFlow, type FlowPerson } from "../utils/flow-layout";
import { KIND_LABELS, STATUS_LABELS } from "./work-item-dialog";

interface FlowAgent extends FlowPerson {
  name: string;
  roleTitle: string;
  outfit: string;
}

interface DelegationFlowProps {
  items: WorkItem[];
  agents: FlowAgent[];
}

const VISIBLE_CARDS = 3;

/** How the work flows down the org chart: who handed which open cards to whom. */
export function DelegationFlow({ items, agents }: DelegationFlowProps) {
  const { nodes, edges, width, height } = layoutFlow(items, agents);
  if (nodes.length === 0) return <p className="board-empty">Nenhum trabalho em aberto no quadro.</p>;
  const nodeOf = (id: string) => nodes.find((node) => node.id === id);

  return (
    <section className="flowchart" aria-label="Fluxo de trabalho" style={{ width, height }}>
      <svg width={width} height={height} aria-hidden="true">
        <defs>
          <marker id="flow-arrowhead" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto">
            <path d="M0 0 L10 5 L0 10 z" className="flow-arrowhead" />
          </marker>
        </defs>
        {edges.map(({ from, to, openCount }) => {
          const source = nodeOf(from);
          const target = nodeOf(to);
          if (!source || !target) return null;
          const x1 = source.x + NODE_WIDTH;
          const y1 = source.y + NODE_HEIGHT / 2;
          const x2 = target.x;
          const y2 = target.y + NODE_HEIGHT / 2;
          const middle = (x1 + x2) / 2;
          return (
            <g key={`${from}>${to}`}>
              <path
                className="flow-edge"
                d={`M${x1} ${y1} C${middle} ${y1} ${middle} ${y2} ${x2 - 2} ${y2}`}
                markerEnd="url(#flow-arrowhead)"
              />
              <text className="flow-edge-label" x={middle} y={(y1 + y2) / 2 - 6} textAnchor="middle">
                {openCount} em aberto
              </text>
            </g>
          );
        })}
      </svg>
      {nodes.map((node) => {
        const agent = agents.find(({ id }) => id === node.id);
        return (
          <article key={node.id} className="flow-node" style={{ left: node.x, top: node.y, width: NODE_WIDTH, height: NODE_HEIGHT }}>
            <header>
              <span className="work-avatar" aria-hidden="true">
                {agent && (
                  <span className="face" style={{ backgroundImage: `url("/sprites/characters/${agent.outfit}.png")` }} />
                )}
              </span>
              <div>
                <strong>{agent?.name ?? (node.id === USER_NODE ? "Você" : "?")}</strong>
                {agent && <span>{agent.roleTitle}</span>}
              </div>
            </header>
            <ul>
              {node.open.slice(0, VISIBLE_CARDS).map((item) => (
                <li key={item.id} className="tree-status" data-status={item.status} title={`${item.title} · ${STATUS_LABELS[item.status]}`}>
                  {KIND_LABELS[item.kind]} #{item.number} {item.title}
                </li>
              ))}
              {node.open.length > VISIBLE_CARDS && <li className="flow-done">+{node.open.length - VISIBLE_CARDS} em aberto</li>}
            </ul>
          </article>
        );
      })}
    </section>
  );
}
