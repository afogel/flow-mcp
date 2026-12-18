// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

// Composer host, prompt textbox, and settings overlay helpers.

import { isLiveLView, readAngularTooltip, readOwn, resolveLView, withLViewMapCapture } from "./angular";
import {
  agentComposerSelector,
  agentFirstLayout,
  type DirectCommand,
  ensureDirectCommand,
} from "./direct_command";
import { delay, elText, isDisabledProp, isVisibleEnabled } from "./dom";
import { frontendBuild, readBuildLabel } from "./frontend_builds";
import { runtimeState } from "./state";
import type {
  NgLView,
  ProjectPageInstance,
} from "./types";

/** Selector matching editable prompt textboxes in Flow composer UI. */
const TEXTBOX_SELECTOR =
  '.ProseMirror[contenteditable="true"], [role="textbox"][contenteditable="true"], [contenteditable="true"], textarea';

/** Detected quota or high-demand warning button inside a Flow composer. */
export interface ComposerWarning {
  /** Warning category (`"credit"` or `"high_demand"`). */
  kind: "credit" | "high_demand";
  /** Human-readable warning message extracted from DOM or Angular tooltips. */
  detail: string;
}

/** Finds a visible textbox in a composer root. */
function composerTextbox(root: ParentNode | null, edit: boolean): HTMLElement | null {
  return Array.from(root?.querySelectorAll(TEXTBOX_SELECTOR) ?? []).find(
    (el): el is HTMLElement =>
      el instanceof HTMLElement && el.getClientRects().length > 0 &&
      !isDisabledProp(el) && (edit || !el.closest(agentComposerSelector())),
  ) ?? null;
}

/** Finds the active visible prompt textbox for generation or edit composers. */
export function findTextbox(editFlag: boolean): HTMLElement | null {
  const scopedSelector = editFlag
    ? "flow-edit-video-prompt-box, flow-editor-page, flow-scene-builder"
    : "flow-prompt-box flow-base-prompt-box, flow-prompt-box";
  return composerTextbox(document.querySelector(scopedSelector), editFlag) ||
    composerTextbox(document, editFlag);
}

/** Opens the edit prompt of an image editor page that shows the tool pills first, and returns its textbox. */
export async function ensureEditComposer(): Promise<HTMLElement | null> {
  const found = findTextbox(true);
  if (found) return found;
  const pill = Array.from(
    document.querySelectorAll("flow-editor-page button, flow-stage-action-pills button"),
  ).find(
    (button): button is HTMLElement =>
      isVisibleEnabled(button) && /^(?:edit\s*)?edit$/i.test(elText(button).trim()),
  );
  if (!pill) return null;
  pill.click();
  for (let attempt = 0; attempt < 30; attempt++) {
    const textbox = findTextbox(true);
    if (textbox) return textbox;
    await delay(100);
  }
  return null;
}

/**
 * Closes the active Agent panel and waits for the manual prompt to become editable.
 *
 * In the Agent-first layout the function selects the direct command `command` instead, because
 * that layout has no manual prompt box. Without `command`, it gives the editor only while a
 * direct command is active.
 */
export async function ensureManualComposer(command?: DirectCommand): Promise<HTMLElement | null> {
  if (agentFirstLayout()) {
    return command
      ? ensureDirectCommand(command)
      : composerTextbox(document.querySelector("flow-prompt-box"), false);
  }
  const clicked = new WeakSet<HTMLElement>();
  for (let attempt = 0; attempt < 40; attempt++) {
    const prompt = document.querySelector("flow-prompt-box");
    const textbox = composerTextbox(prompt, false);
    if (textbox) return textbox;

    const panel = document.querySelector("flow-agent-panel, .agent-panel-wrapper");
    const close = Array.from(panel?.querySelectorAll('button, [role="button"]') ?? []).find(
      (button): button is HTMLElement => isVisibleEnabled(button) &&
        /^(close(?: (?:agent )?panel)?|switch to manual|exit agent)$/i.test(
          (button.getAttribute("aria-label") || elText(button)).trim(),
        ),
    );
    const toggle = Array.from(prompt?.querySelectorAll(
      'flow-agent-mode-toggle-chip button[aria-pressed="true"], flow-agent-mode-switch button[aria-pressed="true"], flow-creative-agent-prompt-box flow-agent-mode-toggle-chip button',
    ) ?? []).find(isVisibleEnabled);
    const control = [close, toggle].find(
      (button): button is HTMLElement => Boolean(button && !clicked.has(button)),
    );
    if (control) {
      clicked.add(control);
      await withLViewMapCapture(async () => {
        control.click();
        await delay(100);
      });
      continue;
    }
    await delay(100);
  }
  return null;
}

/**
 * Finds the live `flow-project-page` Angular component instance.
 *
 * The page class comes from the table of the active build. A build that is not verified has no page class, and the function returns null.
 */
export function findProjectPageInstance(): ProjectPageInstance | null {
  const pageName = frontendBuild(readBuildLabel())?.operations.project_upload?.page.page;
  const pageCtor = pageName
    ? readOwn(readOwn(window, "default_AiSandboxAngularFrontend"), pageName)
    : undefined;
  if (typeof pageCtor !== "function") return null;
  const scanLv = (lv: unknown): ProjectPageInstance | null =>
    Array.isArray(lv)
      ? lv.find((cand): cand is ProjectPageInstance =>
        Boolean(cand) && typeof cand === "object" && !(cand instanceof Node) && cand instanceof pageCtor) || null
      : null;

  const pgEl = document.querySelector("flow-project-page");
  if (pgEl) {
    let p: NgLView | null = resolveLView(pgEl);
    for (let d = 0; d < 6 && Array.isArray(p); d += 1) {
      const hit = scanLv(p);
      if (hit) return hit;
      p = Array.isArray(p[3]) ? p[3] : Array.isArray(p[15]) ? p[15] : null;
    }
  }
  if (runtimeState.ngLViewMap instanceof Map) {
    for (const lv of runtimeState.ngLViewMap.values()) {
      if (!isLiveLView(lv)) continue;
      const hit = scanLv(lv);
      if (hit) return hit;
    }
  }
  return null;
}

/** Returns true when a custom warning element or one of its children is visible on screen. */
function isWarningElementVisible(el: Element, excludeAgent: boolean): boolean {
  if (!(el instanceof HTMLElement) || !el.isConnected) return false;
  if (el.closest('[hidden], [aria-hidden="true"]')) return false;
  if (excludeAgent && el.closest(agentComposerSelector())) return false;
  const style = window.getComputedStyle(el);
  if (style.display === "none" || style.visibility === "hidden") return false;
  if (el.getClientRects().length > 0) return true;
  for (const child of el.querySelectorAll("*")) {
    if (!(child instanceof HTMLElement)) continue;
    const childStyle = window.getComputedStyle(child);
    if (
      childStyle.display !== "none" &&
      childStyle.visibility !== "hidden" &&
      child.getClientRects().length > 0
    ) {
      return true;
    }
  }
  return false;
}

/** Finds a visible quota or high-demand warning button in `roots`, ignoring hidden Agent panels. */
export function findComposerWarning(
  roots: ParentNode[],
  excludeAgent = true,
): ComposerWarning | null {
  for (const root of roots) {
    const warnings = Array.from(
      root.querySelectorAll(
        "flow-credit-warning-button, flow-high-demand-warning-button",
      ),
    );
    const hit = warnings.find((el) => isWarningElementVisible(el, excludeAgent));
    if (!hit) continue;
    const tag = hit.tagName.toLowerCase();
    const kind: "credit" | "high_demand" =
      tag === "flow-credit-warning-button" ? "credit" : "high_demand";
    const innerBtn = hit.querySelector('button, [role="button"]');
    const tooltip = readAngularTooltip(hit) || readAngularTooltip(innerBtn);
    const aria = (
      hit.getAttribute("aria-label") ||
      innerBtn?.getAttribute("aria-label") ||
      ""
    ).trim();
    const text = elText(hit)
      .split(/\r?\n/)
      .map((s) => s.trim())
      .filter((s) => s && !/^(?:warning|error|bolt|info|spark|upgrade)$/i.test(s))
      .join(" ");
    const detail =
      tooltip ||
      aria ||
      text ||
      (kind === "credit"
        ? "Insufficient Flow AI credits"
        : "Google Flow model is under high demand");
    return { kind, detail };
  }
  return null;
}

/** Returns true while the generation settings overlay or controls are visible. */
export function settingsOpen(): boolean {
  return Boolean(
    document.querySelector(
      '.settings-content-overlay, flow-prompt-box-settings, [aria-label="Mode"], [aria-label="Aspect ratio"], [aria-label="Output count"], button[aria-label="Select model family"]',
    ),
  );
}

/** Closes the open model family dropdown panel if visible. */
export async function closeModelMenu(): Promise<void> {
  for (let step = 0; step < 3; step += 1) {
    if (
      !document.querySelector(
        ".flow-model-picker-panel, .settings-menu-backdrop",
      )
    ) {
      break;
    }
    const menuBackdrop = document.querySelector(".settings-menu-backdrop");
    if (menuBackdrop instanceof HTMLElement) {
      menuBackdrop.click();
    } else {
      document.dispatchEvent(
        new KeyboardEvent("keydown", {
          key: "Escape",
          code: "Escape",
          keyCode: 27,
          which: 27,
          bubbles: true,
          cancelable: true,
        }),
      );
    }
    for (let i = 0; i < 8; i += 1) {
      if (
        !document.querySelector(
          ".flow-model-picker-panel, .settings-menu-backdrop",
        )
      ) {
        break;
      }
      await delay(50);
    }
  }
}

/** Closes any open model picker menu and the prompt box settings overlay. */
export async function closeSettingsAndMenus(): Promise<void> {
  await closeModelMenu();
  if (settingsOpen()) {
    const sBtn = document.querySelector(
      'flow-prompt-box button[aria-label="Settings trigger"], button[aria-label="Settings trigger"]',
    );
    if (isVisibleEnabled(sBtn)) {
      sBtn.click();
      await delay(80);
    }
  }
  for (let step = 0; step < 3; step += 1) {
    if (
      !settingsOpen() &&
      !document.querySelector(".cdk-overlay-backdrop, .settings-content-overlay")
    ) {
      break;
    }
    const backdrops = document.querySelectorAll(".cdk-overlay-backdrop");
    const backdrop = backdrops[backdrops.length - 1];
    if (backdrop instanceof HTMLElement) {
      backdrop.click();
      await delay(80);
    } else {
      document.dispatchEvent(
        new KeyboardEvent("keydown", {
          key: "Escape",
          code: "Escape",
          keyCode: 27,
          which: 27,
          bubbles: true,
          cancelable: true,
        }),
      );
      await delay(80);
    }
  }
  for (let i = 0; i < 10; i += 1) {
    if (
      !settingsOpen() &&
      !document.querySelector(".cdk-overlay-backdrop, .settings-content-overlay")
    ) {
      break;
    }
    await delay(50);
  }
}
