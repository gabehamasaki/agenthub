import type { DagNode, DagProposal } from "../types/work-item.ts";

/** Takes a card out of the graph, and out of what the others wait for. */
export function removeNode(proposal: DagProposal, key: string): DagProposal {
  return {
    nodes: proposal.nodes
      .filter((node) => node.key !== key)
      .map((node) => ({ ...node, dependsOn: node.dependsOn.filter((dependency) => dependency !== key) })),
  };
}

export function renameNode(proposal: DagProposal, key: string, title: string): DagProposal {
  return { nodes: proposal.nodes.map((node) => (node.key === key ? { ...node, title } : node)) };
}

export function setAssignee(proposal: DagProposal, key: string, assigneeId: string | null): DagProposal {
  return { nodes: proposal.nodes.map((node) => (node.key === key ? { ...node, assigneeId } : node)) };
}

export function setAutonomy(proposal: DagProposal, key: string, autonomy: DagNode["autonomy"]): DagProposal {
  return { nodes: proposal.nodes.map((node) => (node.key === key ? { ...node, autonomy } : node)) };
}
