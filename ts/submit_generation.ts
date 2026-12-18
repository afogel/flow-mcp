// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

// Locate the enabled Flow generation submit button and compute its viewport click point.

import { readAngularTooltip } from "./angular";
import { closeSettingsAndMenus, findComposerWarning } from "./composer";
import { agentComposerSelector, directCommandGuard } from "./direct_command";
import { delay, dismissOverlay, elText, isVisibleEnabled } from "./dom";

/** Relative interior coordinates checked when locating an uncovered click point on a button. */
const BUTTON_PROBE_RATIOS: ReadonlyArray<readonly [number, number]> = [
  [0.5, 0.5],
  [0.25, 0.5],
  [0.75, 0.5],
  [0.5, 0.25],
  [0.5, 0.75],
  [0.25, 0.25],
  [0.75, 0.75],
  [0.25, 0.75],
  [0.75, 0.25],
];

/** Returns a compact tag, id, and class summary for an element that occluded the submit button. */
function describeElement(el: Element | null): string | null {
  if (!el) return null;
  const tag = (el.tagName || "unknown").toLowerCase();
  const id = el.id ? `#${el.id}` : "";
  const classes =
    typeof el.className === "string"
      ? el.className
          .trim()
          .split(/\s+/)
          .filter(Boolean)
          .slice(0, 2)
          .map((c) => `.${c}`)
          .join("")
      : "";
  return `${tag}${id}${classes}`.slice(0, 64);
}

/** Finds an uncovered interior viewport point for `btn`, or falls back to its center hit result. */
function probeButtonPoint(
  btn: HTMLElement,
): { x: number; y: number; hit: Element | null; inside: boolean } | null {
  const r = btn.getBoundingClientRect();
  if (!(r.width > 0 && r.height > 0)) return null;
  let fallback: { x: number; y: number; hit: Element | null; inside: boolean } | null = null;
  for (const [rx, ry] of BUTTON_PROBE_RATIOS) {
    const x = r.left + r.width * rx;
    const y = r.top + r.height * ry;
    const hit = document.elementFromPoint(x, y);
    const inside = Boolean(hit && (hit === btn || btn.contains(hit)));
    if (inside) return { x, y, hit, inside: true };
    if (!fallback) fallback = { x, y, hit, inside: false };
  }
  return fallback;
}

/** Closes settings panels, backdrops, and dismissible banners that cover the submit button. */
async function dismissSubmitBlocker(hit: Element | null): Promise<void> {
  await closeSettingsAndMenus();
  const banner = hit?.closest(
    'flow-home-walkthrough-card, mat-mdc-snack-bar-container, #glue-cookie-notification-bar, .glue-cookie-notification-bar, .cdk-overlay-pane, [role="status"], [role="alert"]',
  );
  if (banner) {
    const dismissBtn = Array.from(banner.querySelectorAll('button, [role="button"]')).find(
      (el): el is HTMLElement => {
        if (!isVisibleEnabled(el)) return false;
        const label = (el.getAttribute("aria-label") || elText(el)).trim();
        return /^(?:close|dismiss|skip|got it|ok|accept|no thanks)$/i.test(label);
      },
    );
    if (dismissBtn) {
      dismissBtn.click();
      await delay(100);
    }
  }
  await dismissOverlay();
  const backdrops = document.querySelectorAll(".cdk-overlay-backdrop");
  const topBackdrop = backdrops[backdrops.length - 1];
  if (topBackdrop instanceof HTMLElement) {
    topBackdrop.click();
    await delay(100);
  }
}

/** Finds the enabled Start generation button, uncovers it if needed, and returns its viewport point. */
export async function submitGeneration(): Promise<unknown> {
  const isVisible = (b: Element | null | undefined): b is HTMLElement =>
    Boolean(b instanceof HTMLElement && b.getClientRects().length > 0);

  async function prepareTarget(
    btn: HTMLElement,
    method: string,
  ): Promise<unknown> {
    btn.scrollIntoView({ block: "center", inline: "center" });
    await delay(40);
    let probe = probeButtonPoint(btn);
    if (!probe) {
      return {
        ok: false,
        error: "submit_button_zero_rect",
        detail: method,
      };
    }
    for (let attempt = 0; attempt < 3 && !probe.inside; attempt += 1) {
      await dismissSubmitBlocker(probe.hit);
      btn.scrollIntoView({ block: "center", inline: "center" });
      await delay(40);
      probe = probeButtonPoint(btn);
      if (!probe) {
        return {
          ok: false,
          error: "submit_button_zero_rect",
          detail: method,
        };
      }
    }
    // The click must not send an Agent turn. Check the direct command again before the click.
    const lost = onEditPage ? null : directCommandGuard();
    if (lost) return { ok: false, error: lost, detail: method };
    const hitTag = probe.hit ? probe.hit.tagName?.toLowerCase() || null : null;
    const hitDetail = describeElement(probe.hit);
    if (probe.inside) {
      return {
        ok: true,
        method,
        x: probe.x,
        y: probe.y,
        hit_tag: hitTag,
        hit_detail: hitDetail,
        hit_inside_btn: true,
        activate_via_key: false,
      };
    }
    if (!isVisibleEnabled(btn)) {
      return {
        ok: false,
        error: "start_generation_disabled",
        detail: hitDetail ?? method,
      };
    }
    const blockingDialog = probe.hit?.closest(
      '[role="dialog"], [role="alertdialog"], .mat-mdc-dialog-container',
    );
    if (!blockingDialog && btn.tagName === "BUTTON") {
      btn.focus({ preventScroll: true });
      await delay(30);
      if (document.activeElement === btn) {
        return {
          ok: true,
          method,
          x: probe.x,
          y: probe.y,
          hit_tag: hitTag,
          hit_detail: hitDetail,
          hit_inside_btn: false,
          activate_via_key: true,
        };
      }
    }
    return {
      ok: false,
      error: "submit_button_occluded",
      detail: hitDetail ?? hitTag ?? method,
    };
  }

  const onEditPage = /\/edit\//.test(location.pathname || "");
  // In the Agent-first layout without a direct command, Start generation sends an Agent turn.
  const notDirect = onEditPage ? null : directCommandGuard();
  if (notDirect) return { ok: false, error: notDirect };
  const agentSelector = agentComposerSelector();
  const scopedSelectors = onEditPage
    ? [
        'flow-edit-video-prompt-box button[aria-label="Start generation"]',
        'flow-editor-page button[aria-label="Start generation"]',
        'flow-scene-builder button[aria-label="Start generation"]',
        'button[aria-label="Start generation"]',
      ]
    : [
        'flow-prompt-box flow-base-prompt-box button[aria-label="Start generation"]',
        'flow-prompt-box button[aria-label="Start generation"]',
      ];
  const warningRoots = (): ParentNode[] => {
    const roots: ParentNode[] = (
      onEditPage
        ? [
            document.querySelector("flow-edit-video-prompt-box"),
            document.querySelector("flow-editor-page"),
            document.querySelector("flow-scene-builder"),
          ]
        : [
            document.querySelector("flow-prompt-box flow-base-prompt-box"),
            document.querySelector("flow-prompt-box"),
          ]
    ).filter((el): el is Element => Boolean(el));
    roots.push(document);
    return roots;
  };
  const checkWarning = (): { ok: false; error: string; detail: string } | null => {
    const w = findComposerWarning(warningRoots(), !onEditPage);
    if (!w) return null;
    return {
      ok: false,
      error: w.kind === "credit" ? "credit_quota_exceeded" : "high_demand_warning",
      detail: w.detail,
    };
  };
  const findStartButton = (): HTMLElement | null => {
    for (const sel of scopedSelectors) {
      const match = Array.from(document.querySelectorAll(sel)).find(
        (b): b is HTMLElement => {
          if (!isVisible(b)) return false;
          if (!onEditPage && b.closest(agentSelector)) {
            return false;
          }
          return true;
        },
      );
      if (match) return match;
    }
    const fallback = Array.from(
      document.querySelectorAll('button[aria-label="Start generation"]'),
    ).find((b): b is HTMLElement => {
      if (!isVisible(b)) return false;
      if (!onEditPage && b.closest(agentSelector)) {
        return false;
      }
      return true;
    });
    return fallback ?? null;
  };

  for (let i = 0; i < 120; i += 1) {
    const exact = findStartButton();
    if (isVisibleEnabled(exact)) {
      return await prepareTarget(exact, "aria_start_generation");
    }
    const warning = checkWarning();
    if (warning) return warning;
    if (exact && isVisible(exact)) {
      await delay(100);
    } else {
      break;
    }
  }

  const warningAfter = checkWarning();
  if (warningAfter) return warningAfter;

  const exactAfter = findStartButton();
  if (exactAfter && isVisible(exactAfter) && !isVisibleEnabled(exactAfter)) {
    const reason = readAngularTooltip(exactAfter);
    const visiblePm = Array.from(document.querySelectorAll(".ProseMirror")).find(
      (el) => el.getClientRects().length > 0 && (!onEditPage ? !el.closest(agentSelector) : true),
    );
    const detail = [
      reason,
      ((visiblePm || document.querySelector(".ProseMirror"))?.textContent || "").slice(
        0,
        40,
      ),
    ]
      .filter(Boolean)
      .join(" | ");
    return { ok: false, error: "start_generation_disabled", detail };
  }

  const btns = Array.from(document.querySelectorAll('button, [role="button"]'));
  const createBtn = btns.find((b): b is HTMLElement => {
    if (b.tagName === "A" || !isVisibleEnabled(b)) return false;
    if (!onEditPage && b.closest(agentSelector)) {
      return false;
    }
    if (
      b.closest(
        'flow-credit-warning-button, flow-high-demand-warning-button, .cdk-overlay-pane, [role="menu"], [role="listbox"], nav, aside',
      )
    ) {
      return false;
    }
    const label = (
      b.getAttribute("aria-label") ||
      elText(b) ||
      b.getAttribute("title") ||
      ""
    ).trim();
    if (
      /create with google flow|new project|create tool|create collection|create project|redo extend|done editing|create\s+(?:image|video|character|scene)/i.test(
        label,
      )
    ) {
      return false;
    }
    if (/\b(?:start generation|generate|extend|create)\b/i.test(label)) {
      return true;
    }
    return b.tagName === "BUTTON" && /\barrow_forward\b/i.test(label);
  });
  if (!createBtn) return { ok: false, error: "submit_button_not_found" };
  return await prepareTarget(createBtn, "fallback_button");
}
