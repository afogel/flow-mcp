// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

// Configure Google Flow generation mode, settings, model, aspect ratio, and count.

import { withLViewMapCapture } from "./angular";
import {
  closeModelMenu,
  closeSettingsAndMenus,
  ensureManualComposer,
  settingsOpen,
} from "./composer";
import { agentFirstLayout, directCommandFor } from "./direct_command";
import { delay, elText, hoverProbe, isVisibleEnabled } from "./dom";
import { matchModelOption } from "./model_picker";
import { runtimeState } from "./state";
import type { GenerationConfig } from "./types";

/**
 * Result of one requested setting after `setupGeneration` reads the settings panel.
 *
 * `set`: the panel marks the wanted option as selected. `unverified`: the panel shows no
 * selected mark for the wanted option. `mismatch`: the panel marks a different option.
 * `not_found`: the panel does not show the wanted option, and no control accepted it.
 */
type SettingStatus = "set" | "unverified" | "mismatch" | "not_found";

/** A requested setting with the group and the option pattern that select it. */
interface SettingRequest {
  /** Settings group label in the panel. */
  group: string;
  /** Pattern that matches the wanted option. */
  regex: RegExp;
  /** True when a control accepted a click for the wanted option. */
  clicked: boolean;
}

/** Escapes regular expression metacharacters in literal labels. */
function escapeRegex(s: unknown): string {
  return String(s).replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

/** Walks up from `tb` to locate the enclosing composer panel container. */
function findComposerRoot(tb: Element | null): ParentNode {
  if (!tb) return document;
  let cur: Element | null = tb.parentElement;
  for (let i = 0; i < 6 && cur; i++) {
    if (
      cur.querySelector('button[disabled], button:not([disabled]), [role="tab"]') &&
      cur.getBoundingClientRect().height >= 80
    ) {
      return cur;
    }
    cur = cur.parentElement;
  }
  return document;
}

/** Selector of the elements that can be an option of a settings group. */
const OPTION_SELECTOR =
  'button, [role="tab"], [role="option"], [role="menuitem"], [role="radio"], .model-select-option';

/** Selector of the settings panel of the prompt box. */
const SETTINGS_PANEL_SELECTOR =
  "flow-prompt-box-settings, .settings-content-overlay";

/** Returns true when the label, the text, or the last text line of `el` matches `regex`. */
function optionMatches(el: Element, regex: RegExp): boolean {
  const aria = (el.getAttribute("aria-label") || "").trim();
  const raw = elText(el);
  const tail =
    raw
      .split(/\r?\n/)
      .map((s) => s.trim())
      .filter(Boolean)
      .pop() || "";
  return regex.test(aria) || regex.test(raw) || regex.test(tail);
}

/** Finds and clicks a visible option button matching `regex` inside `scopeRoot`. */
function clickByText(
  regex: RegExp,
  scopeRoot: ParentNode,
  allowDocFallback = true,
): boolean {
  const searchRoots: ParentNode[] =
    scopeRoot && scopeRoot !== document
      ? allowDocFallback
        ? [scopeRoot, document]
        : [scopeRoot]
      : [document];
  const interactiveSel =
    'button, [role="tab"], [role="option"], [role="menuitem"], [role="radio"]';
  const isExcludedButton = (el: Element): boolean => {
    const aria = (el.getAttribute("aria-label") || "").trim();
    return aria === "Select model family" || aria === "Settings trigger";
  };
  for (const root of searchRoots) {
    const els = Array.from(root.querySelectorAll(OPTION_SELECTOR));
    const hit = els.find((el): el is HTMLElement => {
      if (!isVisibleEnabled(el) || isExcludedButton(el)) return false;
      if (!el.matches(interactiveSel)) {
        const inner = el.querySelector(interactiveSel);
        if (inner && (!isVisibleEnabled(inner) || isExcludedButton(inner))) {
          return false;
        }
      }
      return optionMatches(el, regex);
    });
    if (hit) {
      const targetBtn = hit.matches(interactiveSel)
        ? hit
        : Array.from(hit.querySelectorAll(interactiveSel)).find(
            (b): b is HTMLElement => isVisibleEnabled(b) && !isExcludedButton(b),
          ) || hit;
      targetBtn.click();
      return true;
    }
  }
  return false;
}

/** Finds the settings group container that has the label `groupLabel`. */
function findSettingsGroup(groupLabel: string): Element | null {
  const settingsRoot = document.querySelector(SETTINGS_PANEL_SELECTOR) || document;
  return (
    settingsRoot.querySelector(`[aria-label="${groupLabel}"]`) ||
    settingsRoot.querySelector(`[aria-label*="${groupLabel}" i]`) ||
    document.querySelector(`[aria-label="${groupLabel}"]`) ||
    document.querySelector(`[aria-label*="${groupLabel}" i]`)
  );
}

/** Clicks a settings control matching `regex` within the labeled group container. */
function clickInsideGroup(
  groupLabel: string,
  regex: RegExp,
  scopeRoot: ParentNode,
): boolean {
  const group = findSettingsGroup(groupLabel);
  if (group && clickByText(regex, group, false)) {
    return true;
  }
  return clickByText(regex, scopeRoot, false);
}

/** Returns true when `el` or its wrapper shows a selected, checked, or pressed state. */
function isMarkedSelected(el: Element, options: Element[]): boolean {
  const marked = (node: Element): boolean =>
    ["aria-checked", "aria-pressed", "aria-selected"].some(
      (attr) => node.getAttribute(attr) === "true",
    ) ||
    /(?:^|[\s_-])(?:checked|selected|active)(?:\s|$)/.test(
      node.getAttribute("class") || "",
    );
  if (marked(el)) return true;
  if (
    el.querySelector(
      'input:checked, [aria-checked="true"], [aria-pressed="true"], [aria-selected="true"]',
    )
  ) {
    return true;
  }
  // A wrapper counts only when it holds no other option.
  let wrapper = el.parentElement;
  for (let depth = 0; wrapper && depth < 2; depth += 1) {
    const holder = wrapper;
    const holdsOther = options.some(
      (o) => holder.contains(o) && !el.contains(o) && !o.contains(el),
    );
    if (holdsOther) break;
    if (marked(holder)) return true;
    wrapper = holder.parentElement;
  }
  return false;
}

/**
 * Reads from the settings panel if the option that matches `regex` is the selected one.
 *
 * The result is `mismatch` only when the group shows the wanted option and marks a
 * different option as selected. When the panel does not mark a selected option, the
 * result is `unverified`.
 */
function readSettingStatus(
  groupLabel: string,
  regex: RegExp,
  clicked: boolean,
): SettingStatus {
  const group = findSettingsGroup(groupLabel);
  const root = group || document.querySelector(SETTINGS_PANEL_SELECTOR);
  const options = root
    ? Array.from(root.querySelectorAll(OPTION_SELECTOR)).filter(
        (el) => el.getClientRects().length > 0,
      )
    : [];
  const wanted = options.filter((el) => optionMatches(el, regex));
  if (wanted.length === 0) return clicked ? "unverified" : "not_found";
  if (wanted.some((el) => isMarkedSelected(el, options))) return "set";
  const otherSelected = options.some(
    (el) =>
      !wanted.some((w) => w === el || w.contains(el) || el.contains(w)) &&
      isMarkedSelected(el, options),
  );
  return group && otherSelected ? "mismatch" : "unverified";
}

/** Returns the button that shows the aspect ratio and opens the aspect ratio menu, if the panel has one. */
function findAspectMenuButton(): HTMLElement | null {
  const selector = 'button[aria-label^="Aspect ratio:" i]';
  const button =
    document.querySelector(SETTINGS_PANEL_SELECTOR)?.querySelector(selector) ||
    document.querySelector(selector);
  return button instanceof HTMLElement && button.getClientRects().length > 0 ? button : null;
}

/** Returns the visible items of an open radio menu. */
function openRadioMenuItems(): HTMLElement[] {
  return Array.from(document.querySelectorAll('[role="menuitemradio"]')).filter(
    (el): el is HTMLElement => el instanceof HTMLElement && el.getClientRects().length > 0,
  );
}

/** Closes an open radio menu with its backdrop or with the Escape key. */
async function closeRadioMenu(): Promise<void> {
  for (let step = 0; step < 3 && openRadioMenuItems().length > 0; step += 1) {
    const backdrops = document.querySelectorAll(".cdk-overlay-backdrop");
    const backdrop = backdrops[backdrops.length - 1];
    if (backdrop instanceof HTMLElement) {
      backdrop.click();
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
    await delay(120);
  }
}

/**
 * Selects `aspect` in the aspect ratio menu of the settings panel.
 *
 * Image mode shows one button with the label "Aspect ratio: 16:9" that opens a menu of
 * ratios. Video mode shows a group of toggle buttons and no menu. Returns `null` when the
 * panel has no menu button, so that the caller uses the group.
 */
async function chooseAspectFromMenu(aspect: string): Promise<SettingStatus | null> {
  const trigger = findAspectMenuButton();
  if (!trigger) return null;
  // The ratio must not be a part of a different ratio, for example "1:1" in "21:1".
  const ratioRe = new RegExp(`(?:^|[^\\d:])${escapeRegex(aspect)}(?![\\d:])`);
  const shown = (): boolean =>
    ratioRe.test(findAspectMenuButton()?.getAttribute("aria-label") || "");
  if (shown()) return "set";
  trigger.click();
  let items: HTMLElement[] = [];
  for (let i = 0; i < 15 && items.length === 0; i += 1) {
    await delay(60);
    items = openRadioMenuItems();
  }
  const item = items.find(
    (el) => ratioRe.test(el.getAttribute("aria-label") || "") || ratioRe.test(elText(el)),
  );
  if (!item) {
    await closeRadioMenu();
    return "not_found";
  }
  item.click();
  for (let i = 0; i < 15; i += 1) {
    await delay(60);
    if (shown()) break;
  }
  await closeRadioMenu();
  return shown() ? "set" : "mismatch";
}

/** Finds the duration range input inside `roots` for `"Length"` or `"Extend Length"`. */
function findDurationRangeInput(roots: ParentNode[]): HTMLInputElement | null {
  const selectors = [
    'flow-duration-slider input[type="range"][aria-label="Length" i]',
    'flow-duration-slider input[type="range"][aria-label="Extend Length" i]',
    'input[type="range"][aria-label="Length" i]',
    'input[type="range"][aria-label="Extend Length" i]',
    'flow-duration-slider input[type="range"]',
  ];
  for (const sel of selectors) {
    for (const root of roots) {
      const match = root.querySelector(sel);
      if (match instanceof HTMLInputElement) return match;
    }
  }
  return null;
}

/** Reads visible or text content from `node` for duration label parsing. */
function readDurationContainerText(node: ParentNode): string {
  if (node instanceof HTMLElement) {
    return node.innerText || node.textContent || "";
  }
  return node.textContent || document.body?.innerText || document.body?.textContent || "";
}

/** Sets the video length slider of the Flow settings panel to `secs` seconds, and returns true when the slider accepts the value. */
async function setLengthSlider(secs: number, scopeRoot: ParentNode): Promise<boolean> {
  const overlay = document.querySelector(SETTINGS_PANEL_SELECTOR);
  const roots = overlay && overlay !== scopeRoot ? [overlay, scopeRoot] : [overlay || scopeRoot];
  const input = findDurationRangeInput(roots);
  if (!input) return false;
  const min = Number(input.min);
  const max = Number(input.max);
  const rawStep = Number(input.step);
  const step = Number.isFinite(rawStep) && rawStep > 0 ? rawStep : 1;
  if (!Number.isFinite(min) || !Number.isFinite(max) || max < min || (max - min) / step > 120) {
    return false;
  }
  const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")?.set;
  if (!setter) return false;

  const slider = input.closest("flow-duration-slider");
  const container: ParentNode = overlay || scopeRoot;
  const readShownSecs = (): number | null => {
    if (slider) {
      const m = /\b(\d+)\s*Sec\b/i.exec(readDurationContainerText(slider));
      if (m) return Number(m[1]);
    }
    const m = /(?:Extend\s+)?Length\s*(\d+)\s*Sec\b/i.exec(
      readDurationContainerText(container),
    );
    return m ? Number(m[1]) : null;
  };
  const applyValue = (val: string): void => {
    setter.call(input, val);
    input.dispatchEvent(new Event("input", { bubbles: true }));
    input.dispatchEvent(new Event("change", { bubbles: true }));
  };

  const prior = input.value;
  const initialSecs = readShownSecs();
  if (initialSecs === null) return false;
  if (initialSecs === secs) {
    applyValue(prior);
    return true;
  }

  const intSteps = Number.isInteger(min) && Number.isInteger(step);
  for (let idx = min; idx <= max + 1e-9; idx += step) {
    const candidate = String(intSteps ? Math.round(idx) : idx);
    applyValue(candidate);
    await delay(40);
    if (readShownSecs() === secs) {
      return true;
    }
  }

  applyValue(prior);
  return false;
}

/** Ensures `runtimeState.ngLViewMap` is populated via non-destructive hover or settings probes. */
async function ensureLViewCapture(allowSettingsClick = false): Promise<void> {
  const hasLViewMap = (): boolean => runtimeState.ngLViewMap instanceof Map;
  if (hasLViewMap()) {
    return;
  }
  await withLViewMapCapture(async () => {
    const sel =
      "[mattooltip], [cdkoverlayorigin], button[aria-label], flow-agent-mode-toggle-chip button, flow-prompt-box, flow-project-page";
    const all = Array.from(document.querySelectorAll(sel));
    const visible = all.filter((el) => el.getClientRects().length > 0);
    const tipEls = (visible.length > 0 ? visible : all).slice(0, 12);
    await hoverProbe(tipEls, 60);
  });
  if (hasLViewMap()) {
    return;
  }
  if (allowSettingsClick) {
    const sBtn = document.querySelector(
      'flow-prompt-box button[aria-label="Settings trigger"], button[aria-label="Settings trigger"]',
    );
    if (isVisibleEnabled(sBtn) && !settingsOpen()) {
      await withLViewMapCapture(async () => {
        sBtn.click();
        await delay(140);
      });
    }
  }
}

/**
 * Configures generation mode, video type, aspect ratio, output count, duration, resolution, and model.
 *
 * `settings` in the result gives the status of each setting that `cfg` requests. The caller
 * must not submit when a setting that the user gave has the status `mismatch` or `not_found`.
 */
export async function setupGeneration(
  cfg: GenerationConfig,
): Promise<{ ok: boolean; error?: string; settings?: Record<string, SettingStatus> }> {
  const onEditPage = /\/edit\//.test(location.pathname || "");
  const requests = new Map<string, SettingRequest>();
  /** Clicks the wanted option of a group and records the request under `key`. */
  const choose = (key: string, group: string, regex: RegExp, scope: ParentNode): boolean => {
    const clicked = clickInsideGroup(group, regex, scope);
    const prior = requests.get(key);
    requests.set(key, { group, regex, clicked: clicked || Boolean(prior?.clicked) });
    return clicked;
  };
  let lengthSet = false;
  let aspectMenuStatus: SettingStatus | null = null;
  const settings: Record<string, SettingStatus> = {};

  if (!onEditPage) {
    // In the Agent-first layout the "/" command chip selects the mode and the video type.
    const direct = agentFirstLayout();
    const textbox = await ensureManualComposer(directCommandFor(cfg.mode, cfg.video_type));
    if (!textbox) {
      return { ok: false, error: direct ? "direct_command_not_ready" : "manual_prompt_not_ready" };
    }
    if (direct) {
      settings.mode = "set";
      if (cfg.video_type) settings.video_type = "set";
    }
    await ensureLViewCapture(true);

    const settingsBtn = document.querySelector(
      'flow-prompt-box button[aria-label="Settings trigger"], button[aria-label="Settings trigger"]',
    );
    const scope = findComposerRoot(textbox);

    if (isVisibleEnabled(settingsBtn) && !settingsOpen()) {
      await withLViewMapCapture(async () => {
        settingsBtn.click();
        await delay(180);
      });
    }

    const settingsScope = (): ParentNode =>
      document.querySelector(SETTINGS_PANEL_SELECTOR) || scope;
    const mode = String(cfg.mode || "video").toLowerCase();
    const wantImageMode =
      mode === "image" || mode === "character" || mode === "scene";
    if (!direct) {
      choose(
        "mode",
        "Mode",
        wantImageMode
          ? /\b(image|images|create image)\b/i
          : /\b(video|videos|create video)\b/i,
        settingsScope(),
      );
      await delay(140);
    }

    try {
      if (!direct && cfg.video_type && mode === "video") {
        const vt = String(cfg.video_type).trim();
        const vtRe = /ingredient/i.test(vt)
          ? /\bingredients?\b/i
          : /\bframes?\b/i;
        if (choose("video_type", "Video type", vtRe, settingsScope())) {
          await delay(120);
        }
      }
    } catch {
      // Optional video_type control may not be rendered.
    }

    try {
      if (cfg.aspect) {
        const a = String(cfg.aspect).trim();
        aspectMenuStatus = await chooseAspectFromMenu(a);
        const aspectRe =
          a === "16:9"
            ? /\b16:9\b|\blandscape\b/i
            : a === "9:16"
              ? /\b9:16\b|\bportrait\b/i
              : a === "1:1"
                ? /\b1:1\b|\bsquare\b/i
                : new RegExp(escapeRegex(a), "i");
        if (
          aspectMenuStatus === null &&
          choose("aspect", "Aspect ratio", aspectRe, settingsScope())
        ) {
          await delay(120);
        }
      }
    } catch {
      // Optional aspect ratio control may be unavailable.
    }

    try {
      if (cfg.count != null) {
        const n = escapeRegex(String(cfg.count));
        const countRe = new RegExp(
          `^(?:${n}|x${n}|${n}x|${n}\\s*(?:outputs?|results?|images?|videos?))$`,
          "i",
        );
        if (choose("count", "Output count", countRe, settingsScope())) {
          await delay(120);
        }
      }
    } catch {
      // Optional output count control may be unavailable.
    }

    try {
      if (cfg.duration && mode === "video") {
        const rawDur = String(cfg.duration).replace(/s$/i, "").trim();
        const secs = Number.parseInt(rawDur, 10);
        const curScope = settingsScope();
        const d = escapeRegex(rawDur);
        const hasDurGroup = Boolean(
          document.querySelector('[aria-label*="Video duration" i]'),
        );
        const durRe = hasDurGroup
          ? new RegExp(`\\b${d}\\s*s\\b|\\b${d}\\b`, "i")
          : new RegExp(`\\b${d}\\s*(?:s|sec)\\b`, "i");
        if (Number.isFinite(secs) && await setLengthSlider(secs, curScope)) {
          lengthSet = true;
          requests.set("duration", { group: "Video duration", regex: durRe, clicked: true });
          await delay(160);
        } else if (choose("duration", "Video duration", durRe, curScope)) {
          await delay(120);
        }
      }
    } catch {
      // Optional duration control may be unavailable.
    }

    try {
      if (cfg.resolution && mode === "video") {
        const rRe = new RegExp(escapeRegex(String(cfg.resolution).trim()), "i");
        if (choose("resolution", "Video resolution", rRe, settingsScope())) {
          await delay(120);
        }
      }
    } catch {
      // Optional resolution control may be unavailable.
    }

    let modelError: string | null = null;
    try {
      if (cfg.model) {
        const familyBtn = document.querySelector(
          'button[aria-label="Select model family"]',
        );
        let pane: ParentNode = settingsScope();
        if (isVisibleEnabled(familyBtn)) {
          familyBtn.click();
          for (let w = 0; w < 8; w += 1) {
            await delay(50);
            const picker =
              document.querySelector(".flow-model-picker-panel") ||
              Array.from(document.querySelectorAll(".cdk-overlay-pane"))
                .reverse()
                .find(
                  (p) =>
                    !p.querySelector(".mdc-tooltip") && !p.contains(familyBtn),
                ) ||
              null;
            if (picker) {
              pane = picker;
              break;
            }
          }
        }
        const match = matchModelOption(pane, String(cfg.model));
        if (match.click) match.click();
        else modelError = match.error ?? "model_not_found:";
        await delay(120);
        if (isVisibleEnabled(familyBtn)) await closeModelMenu();
      }
    } catch {
      // A failed picker step keeps the model of the page.
    }
    if (modelError) return { ok: false, error: modelError };

    try {
      // Some models show the resolution toggle and the length slider only after the model changes.
      if (mode === "video" && cfg.model) {
        if (cfg.resolution) {
          const rRe = new RegExp(escapeRegex(String(cfg.resolution).trim()), "i");
          if (choose("resolution", "Video resolution", rRe, settingsScope())) {
            await delay(120);
          }
        }
        if (cfg.duration) {
          const secs = Number.parseInt(String(cfg.duration).replace(/s$/i, ""), 10);
          if (Number.isFinite(secs) && await setLengthSlider(secs, settingsScope())) {
            lengthSet = true;
            await delay(160);
          }
        }
      }
    } catch {
      // Optional resolution and length controls may be unavailable.
    }

    // Read the panel before it closes. The caller decides which results stop the job.
    for (const [key, request] of requests) {
      settings[key] = readSettingStatus(request.group, request.regex, request.clicked);
    }
    if (lengthSet) settings.duration = "set";
    if (aspectMenuStatus && cfg.aspect) {
      // A later model change can reset the ratio, so select it again if it changed.
      settings.aspect =
        aspectMenuStatus === "set"
          ? ((await chooseAspectFromMenu(String(cfg.aspect).trim())) ?? "mismatch")
          : aspectMenuStatus;
    }

    if (settingsOpen()) {
      await closeSettingsAndMenus();
    }
  }

  return { ok: true, settings };
}
