// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

// Direct generation commands of the Agent-first project layout.
//
// The setting "Use the new Flow Agent" replaces the manual prompt box with one Agent prompt box.
// A "/" command chip (/image, /video, /animate) makes that box generate directly, without the Agent.
// Without the chip, the same editor and the same Start generation button send an Agent turn.

import { delay, isVisibleEnabled } from "./dom";

/** Direct generation commands that the "/" menu of the Agent prompt box offers. */
export type DirectCommand = "image" | "video" | "animate";

/** Prompt box of the Agent-first project layout. */
const AGENT_FIRST_PROMPT = "flow-prompt-box.is-agent-centric";

/** Chip that shows the active direct generation command. */
const COMMAND_CHIP = "flow-prompt-box flow-direct-command-chip";

/** Agent containers of the classic layout. */
const AGENT_PANELS = "flow-agent-panel, .agent-panel-wrapper";

/** Agent prompt box. In the Agent-first layout it is also the direct generation composer. */
const AGENT_PROMPT = "flow-creative-agent-prompt-box";

/** Editor of the Agent prompt box. */
const AGENT_EDITOR = `${AGENT_PROMPT} .ProseMirror[contenteditable="true"]`;

/** Commands by the icon names of their chips. */
const CHIP_ICONS: Readonly<Record<string, DirectCommand>> = {
  image: "image",
  videocam: "video",
  motion_blur: "animate",
};

/** Returns true when the project page shows the Agent-first prompt box. */
export function agentFirstLayout(): boolean {
  return Boolean(document.querySelector(AGENT_FIRST_PROMPT));
}

/** Returns the command of the visible command chip, or null when no command is active. */
export function activeDirectCommand(): DirectCommand | null {
  const chip = document.querySelector(COMMAND_CHIP);
  if (!chip || chip.getClientRects().length === 0) return null;
  for (const span of Array.from(chip.querySelectorAll("span"))) {
    const label = (span.textContent || "").trim().toLowerCase();
    if (label === "image" || label === "video" || label === "animate") return label;
  }
  const icon = (chip.querySelector("mat-icon")?.textContent || "").trim();
  return CHIP_ICONS[icon] ?? null;
}

/**
 * Returns the selector of the Agent containers that manual generation must not use.
 * While a direct command is active, the Agent prompt box is the manual composer.
 */
export function agentComposerSelector(): string {
  return activeDirectCommand() ? AGENT_PANELS : `${AGENT_PANELS}, ${AGENT_PROMPT}`;
}

/**
 * Returns the direct command for a generation mode and video type.
 * Frames video uses /animate (start and end frames). Other video uses /video.
 */
export function directCommandFor(mode: unknown, videoType: unknown): DirectCommand {
  const kind = String(mode || "video").toLowerCase();
  if (kind === "image" || kind === "character" || kind === "scene") return "image";
  return /frame/i.test(String(videoType ?? "")) ? "animate" : "video";
}

/**
 * Returns an error code when a submit in the Agent-first layout would send an Agent turn.
 * The result is null in the classic layout and while a direct command is active.
 */
export function directCommandGuard(): string | null {
  return agentFirstLayout() && !activeDirectCommand() ? "direct_command_not_active" : null;
}

/** Returns the visible editor of the Agent prompt box. */
function agentEditor(): HTMLElement | null {
  const editor = document.querySelector(AGENT_EDITOR);
  return editor instanceof HTMLElement && editor.getClientRects().length > 0 ? editor : null;
}

/** Removes all text from the focused editor through the browser editing commands. */
function clearEditor(editor: HTMLElement): void {
  editor.focus();
  document.execCommand("selectAll", false);
  document.execCommand("delete", false);
}

/** Clicks the remove button of the command chip and waits until the chip is gone. */
async function removeCommand(): Promise<boolean> {
  const remove = Array.from(
    document.querySelectorAll(`${COMMAND_CHIP} button, flow-prompt-box button[aria-label="Remove command"]`),
  ).find(
    (button): button is HTMLElement =>
      isVisibleEnabled(button) && button.getAttribute("aria-label") === "Remove command",
  );
  if (!remove) return false;
  remove.click();
  for (let i = 0; i < 20; i += 1) {
    if (!activeDirectCommand()) return true;
    await delay(50);
  }
  return false;
}

/** Waits for the option of `command` in the "/" menu. The option has a label such as "/image". */
async function commandOption(command: DirectCommand): Promise<HTMLElement | null> {
  const label = `/${command}`;
  for (let i = 0; i < 25; i += 1) {
    const option = Array.from(
      document.querySelectorAll('flow-direct-command-menu [role="option"]'),
    ).find(
      (el): el is HTMLElement =>
        el instanceof HTMLElement &&
        Array.from(el.querySelectorAll("span")).some(
          (span) => (span.textContent || "").trim().toLowerCase() === label,
        ),
    );
    if (option) return option;
    await delay(80);
  }
  return null;
}

/**
 * Selects `command` in the Agent prompt box and returns the editor of the box.
 *
 * The function types "/" into the empty editor, clicks the command in the "/" menu, and waits
 * for its chip. A chip of a different command is removed first. The result is null when the
 * chip of `command` does not show. Then the caller must not submit.
 */
export async function ensureDirectCommand(command: DirectCommand): Promise<HTMLElement | null> {
  for (let attempt = 0; attempt < 3; attempt += 1) {
    const current = activeDirectCommand();
    if (current === command) return agentEditor();
    if (current) {
      await removeCommand();
      continue;
    }
    const editor = agentEditor();
    if (!editor) {
      await delay(150);
      continue;
    }
    clearEditor(editor);
    document.execCommand("insertText", false, "/");
    const option = await commandOption(command);
    if (!option) {
      clearEditor(editor);
      await delay(150);
      continue;
    }
    option.click();
    for (let i = 0; i < 25 && activeDirectCommand() !== command; i += 1) {
      await delay(80);
    }
  }
  return activeDirectCommand() === command ? agentEditor() : null;
}
