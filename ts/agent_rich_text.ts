// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

// Plain text of the rich (A2UI) content in Agent replies.
//
// In the Agent-first layout, the Agent can reply with A2UI surfaces and no plain text. This module
// reads the text of the Text components, in the order that Flow shows them. It reads only literal
// strings. It does not read data-bound text, and it ignores the labels of buttons.

/** One A2UI component: a map from the component kind to its properties. */
type Component = Record<string, unknown>;

/** Returns true for a plain object. */
function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** Returns the IDs of the child components in the properties of one component. */
function childIds(props: Record<string, unknown>): string[] {
  const ids: string[] = [];
  if (typeof props.child === "string") ids.push(props.child);
  const children = props.children;
  if (isRecord(children) && Array.isArray(children.explicitList)) {
    for (const id of children.explicitList) if (typeof id === "string") ids.push(id);
  }
  if (Array.isArray(props.tabItems)) {
    for (const tab of props.tabItems) {
      if (isRecord(tab) && typeof tab.child === "string") ids.push(tab.child);
    }
  }
  return ids;
}

/** Reads the components and root IDs of one A2UI round. */
function readRound(round: unknown[]) {
  const components = new Map<string, Component>();
  const roots: string[] = [];
  for (const message of round) {
    if (!isRecord(message)) continue;
    const begin = message.beginRendering;
    if (isRecord(begin) && typeof begin.root === "string") roots.push(begin.root);
    const update = message.surfaceUpdate;
    if (!isRecord(update) || !Array.isArray(update.components)) continue;
    for (const entry of update.components) {
      if (isRecord(entry) && typeof entry.id === "string" && isRecord(entry.component)) {
        components.set(entry.id, entry.component);
      }
    }
  }
  if (roots.length === 0) {
    // Without a root, use the components that no other component contains, in list order.
    const contained = new Set<string>();
    for (const component of components.values()) {
      for (const props of Object.values(component)) {
        if (isRecord(props)) for (const id of childIds(props)) contained.add(id);
      }
    }
    for (const id of components.keys()) if (!contained.has(id)) roots.push(id);
  }
  return { components, roots };
}

/** Returns the text of the A2UI rounds in a reply, with one blank line between paragraphs. */
export function richContentText(rounds: readonly unknown[]): string {
  const parts: string[] = [];
  // Flow can keep a copy of the same round after a response. Read each round one time.
  const seenRounds = new Set<string>();
  for (const round of rounds) {
    if (!Array.isArray(round)) continue;
    const key = JSON.stringify(round);
    if (seenRounds.has(key)) continue;
    seenRounds.add(key);
    const { components, roots } = readRound(round);
    const seen = new Set<string>();
    const visit = (id: string, collect: boolean) => {
      if (seen.has(id)) return;
      seen.add(id);
      const component = components.get(id);
      if (!component) return;
      for (const [kind, props] of Object.entries(component)) {
        if (!isRecord(props)) continue;
        const text = props.text;
        if (collect && kind === "Text" && isRecord(text) && typeof text.literalString === "string") {
          const value = text.literalString.trim();
          if (value) parts.push(value);
        }
        // A button label is a control, not reply text.
        const collectChildren = collect && kind !== "Button";
        for (const child of childIds(props)) visit(child, collectChildren);
      }
    };
    for (const root of roots) visit(root, true);
  }
  return parts.join("\n\n");
}
