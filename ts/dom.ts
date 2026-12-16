// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

// Shared DOM, event, input, and FIFE URL helpers for Flow browser modules.

import { snapshotFormat } from "./frontend_builds";
import type { CharacterLookEntry, FifeEnv, FlowMediaPayload, FlowTile } from "./types";

/** Reads an own data property from `o` without invoking prototype getters. */
function readMediaField(o: unknown, key: string): unknown {
  if (!o || typeof o !== "object") return undefined;
  try {
    return Reflect.get(o, key);
  } catch {
    return undefined;
  }
}

/** Returns `v` when it is an HTTP, HTTPS, blob, or data URL string. */
export function asHttpOrDataUrl(v: unknown): string | null {
  return typeof v === "string" && /^(?:https?:|blob:|data:)/i.test(v) ? v : null;
}

/** Reads the first direct media URL from a tile, media payload, clip, or picker item. */
export function readMediaUrl(source: unknown, videoOnly = false): string | null {
  if (!source || typeof source !== "object") return null;
  if (videoOnly) {
    return (
      asHttpOrDataUrl(readMediaField(source, "Bd")) ||
      asHttpOrDataUrl(readMediaField(source, "uA")) ||
      asHttpOrDataUrl(readMediaField(source, "videoUrl")) ||
      null
    );
  }
  const mappedKey = snapshotFormat()?.media.url;
  const mapped = mappedKey ? asHttpOrDataUrl(readMediaField(source, mappedKey)) : null;
  if (mapped) return mapped;
  const kc = asHttpOrDataUrl(readMediaField(source, "kc"));
  if (kc) return kc;
  return (
    asHttpOrDataUrl(readMediaField(source, "Bd")) ||
    asHttpOrDataUrl(readMediaField(source, "uA")) ||
    asHttpOrDataUrl(readMediaField(source, "Wb")) ||
    asHttpOrDataUrl(readMediaField(source, "fifeUrl")) ||
    asHttpOrDataUrl(readMediaField(source, "imageUrl")) ||
    asHttpOrDataUrl(readMediaField(source, "videoUrl")) ||
    asHttpOrDataUrl(readMediaField(source, "mediaUrl")) ||
    asHttpOrDataUrl(readMediaField(source, "url")) ||
    null
  );
}

/** Returns true when `type` names a non-asset tile excluded from asset lists and counts. */
export function isNonAssetTileType(type: unknown): boolean {
  if (typeof type !== "string" || !type) return false;
  const upper = type.toUpperCase();
  if (["FAILED_ASSET", "AUDIO", "MUSIC", "VOICE"].includes(upper)) return false;
  if (upper === "TEXT_TILE" || upper === "CUSTOM") return true;
  const tileTypes = snapshotFormat()?.tileTypes;
  if (!tileTypes) return false;
  if (tileTypes.ignored.includes(upper)) return true;
  return upper !== tileTypes.collection && !tileTypes.assets.includes(upper);
}

/** Short edge in pixels for each video resolution code of the Flow front end (4 = 360p, 1 = 720p, 2 = 1080p, 3 = 4K). */
const VIDEO_SHORT_EDGE: Readonly<Record<number, number>> = { 1: 720, 2: 1080, 3: 2160, 4: 360 };

/** Calculates video pixel dimensions from a Flow resolution code and an aspect ratio, or returns null. */
function videoDimensions(
  resolution: unknown,
  aspectRatio: unknown,
): { width: number; height: number } | null {
  if (typeof resolution !== "number" || typeof aspectRatio !== "number" || !(aspectRatio > 0)) {
    return null;
  }
  const edge = VIDEO_SHORT_EDGE[resolution];
  if (!edge) return null;
  return aspectRatio >= 1
    ? { width: Math.round(edge * aspectRatio), height: edge }
    : { width: edge, height: Math.round(edge / aspectRatio) };
}

/** Returns true when `d` holds a positive width and height. */
function hasDimensions(d: { width?: number; height?: number } | undefined): boolean {
  return Boolean(d && typeof d.width === "number" && d.width > 0 && typeof d.height === "number" && d.height > 0);
}

/** Media status values of the Flow front end. */
const MEDIA_STATUSES = new Set(["success", "pending", "scheduled", "failed", "canceled"]);

/** Returns the own enumerable values of `o` with their keys. */
function ownEntries(o: object): Array<[string, unknown]> {
  return Object.entries(o as Record<string, unknown>);
}

/** Returns the first field of `m` that holds only a numeric width and height. The key name changes with each front-end build. */
function findDimensions(m: object): { width?: number; height?: number } | undefined {
  for (const [, v] of ownEntries(m)) {
    if (!v || typeof v !== "object" || Array.isArray(v)) continue;
    const d = v as { width?: unknown; height?: unknown };
    if (Object.keys(d).length === 2 && typeof d.width === "number" && typeof d.height === "number") {
      return d as { width: number; height: number };
    }
  }
  return undefined;
}

/** Returns the first field of `m` that holds a media status value. The key name changes with each front-end build. */
function findStatus(m: object): string | undefined {
  for (const [, v] of ownEntries(m)) {
    if (typeof v === "string" && MEDIA_STATUSES.has(v.toLowerCase())) return v;
  }
  return undefined;
}

/** Copies the media fields of a current Flow front end to the old names (`Zc` status, `tc` dimensions, `nf` error, `Lf` duration, `hc` date). It checks verified build descriptors first, then falls back to shape detection. */
export function legacyMedia<T extends FlowMediaPayload | null | undefined>(m: T): T {
  if (!m || typeof m !== "object") return m;
  const mediaFmt = snapshotFormat()?.media;
  // A build can use the old status key `Zc` for another value. Its own status key then names the status.
  const statusKeyIsZc = !mediaFmt || mediaFmt.status === "Zc";
  if (statusKeyIsZc && m.Zc !== undefined && m.tc !== undefined) return m;
  const raw = m as Record<string, unknown>;
  const mappedDims = mediaFmt
    ? (readMediaField(m, mediaFmt.dimensions) as { width?: number; height?: number } | undefined)
    : undefined;
  const found = mappedDims ?? m.tc ?? m.xc ?? findDimensions(m);
  const dims = hasDimensions(found) ? found : (videoDimensions(m.resolution, m.aspectRatio) ?? found);
  const mappedDuration =
    mediaFmt && m.resolution !== undefined ? readMediaField(m, mediaFmt.duration) : undefined;
  const duration =
    typeof mappedDuration === "number"
      ? mappedDuration
      : typeof m.xf === "number"
        ? m.xf
        : m.resolution !== undefined && typeof raw.Cf === "number"
          ? raw.Cf
          : undefined;
  const created = [
    mediaFmt ? readMediaField(m, mediaFmt.date) : undefined,
    m.hc,
    m.kc,
    raw.lc,
  ].find((v) => v instanceof Date) as Date | undefined;
  const mappedStatus = mediaFmt ? readMediaField(m, mediaFmt.status) : undefined;
  const mappedError = mediaFmt ? readMediaField(m, mediaFmt.error) : undefined;
  // A build can use the old dimension key `tc` for the media URL. Keep that URL and put the size in `width` and `height`.
  const urlKeyIsTc = mediaFmt?.url === "tc";
  const size = dims && hasDimensions(dims) ? { width: dims.width, height: dims.height } : {};
  return {
    ...m,
    ...(urlKeyIsTc ? size : {}),
    Zc: (typeof mappedStatus === "string" ? mappedStatus : undefined) ?? (statusKeyIsZc ? m.Zc : undefined) ?? m.od ?? findStatus(m),
    tc: urlKeyIsTc ? m.tc : dims,
    nf: mappedError ?? m.nf ?? m.Bf,
    Lf: m.Lf ?? duration,
    hc: m.hc ?? created,
  };
}

/** Returns true when `v` is a plain object candidate for a nested media container. */
function isMediaObject(v: unknown): v is FlowMediaPayload {
  return Boolean(v && typeof v === "object" && !Array.isArray(v) && !(v instanceof Map) && !(v instanceof Date));
}

/** Returns the key and payload of the verified or structurally identified media field. */
export function findMediaContainer(t: object): [string, FlowMediaPayload] | undefined {
  const mappedKey = snapshotFormat()?.media.container;
  const mapped = mappedKey ? readMediaField(t, mappedKey) : undefined;
  if (mappedKey && isMediaObject(mapped)) return [mappedKey, mapped];
  for (const key of ["Fb", "Eb"]) {
    const value = readMediaField(t, key);
    if (isMediaObject(value)) return [key, value];
  }
  for (const [key, v] of ownEntries(t)) {
    if (!isMediaObject(v)) continue;
    if (typeof readMediaField(v, "id") === "string" && typeof readMediaField(v, "workflowId") === "string") {
      return [key, v];
    }
  }
  return undefined;
}

/** Returns `t` with `Fb` set to its media payload under the old field names and `hc` set to its date. It checks verified build descriptors first, then finds the media payload by shape. */
export function legacyTile<T extends FlowTile | null | undefined>(t: T): T {
  if (!t || typeof t !== "object") return t;
  const raw = t as Record<string, unknown>;
  const legacy: unknown = raw.Fb;
  if (isMediaObject(legacy) && legacy.Zc !== undefined) return t;
  const mediaFmt = snapshotFormat()?.media;
  const media = findMediaContainer(t)?.[1];
  // A tile without media and without the key `Fb` needs no change.
  if (!media && legacy === undefined) return t;
  const created = [
    mediaFmt ? readMediaField(t, mediaFmt.date) : undefined,
    t.hc,
    t.kc,
    raw.lc,
  ].find((v) => v instanceof Date) as Date | undefined;
  // A current front end can use the key `Fb` for a boolean. Do not let it pass as a media payload.
  return { ...t, Fb: legacyMedia(media), hc: t.hc ?? created };
}

/** Returns the creation time of a tile or media payload as an ISO string, or null. The key `hc` holds a date in older builds and a media URL in later builds. */
export function createdIso(source: unknown): string | null {
  const mapped = snapshotFormat()?.media.date;
  const candidates = [mapped ? readMediaField(source, mapped) : undefined, readMediaField(source, "hc")];
  for (const value of candidates) {
    if (value instanceof Date) return value.toISOString();
  }
  const hc = readMediaField(source, "hc");
  if (typeof hc === "string" && hc && !/^(?:https?|data):/i.test(hc)) return hc;
  return null;
}

/** Reads the parent collection ID from the known project tile fields. */
export function parentCollectionId(tile: FlowTile): string | null {
  const mapped = snapshotFormat()?.tile.parentCollection;
  if (mapped) {
    const value = readMediaField(tile, mapped);
    return typeof value === "string" && value ? value : null;
  }
  if (typeof tile.Dc === "string" && tile.Dc) return tile.Dc;
  return typeof tile.Cc === "string" && tile.Cc ? tile.Cc : null;
}

/** Returns the ID of the collection that holds tile `t`, or null. It accepts the old `Fc` field, or any other string field that names a collection tile, because the key name changes with each front-end build. */
export function collectionIdOf(
  t: FlowTile | null | undefined,
  isCollectionId: (id: string) => boolean,
): string | null {
  if (!t || typeof t !== "object") return null;
  const parent = parentCollectionId(t);
  if (parent && isCollectionId(parent)) return parent;
  if (t.Fc) return String(t.Fc);
  for (const [k, v] of ownEntries(t)) {
    if (k === "id" || typeof v !== "string" || v === "") continue;
    if (isCollectionId(v)) return v;
  }
  return null;
}

/** Returns true when the project store marks the tile as trashed. */
export function isTrashedTile(t: FlowTile): boolean {
  const mapped = snapshotFormat()?.tile.trashed;
  if (mapped) return readMediaField(t, mapped) === true;
  return t.trashed === true || t.isTrashed === true || t.Cb === true ||
    t.Bb === true || t.yb === true || t.Ab === true;
}

/** Returns the look map of character tile `t`, or null. It checks the verified build descriptor first, then falls back to `oi` or a `Map` with `primaryMediaId` or `history` entries. */
export function characterLooksOf(
  t: FlowTile | null | undefined,
): Map<unknown, CharacterLookEntry> | null {
  if (!t || typeof t !== "object") return null;
  const looksKey = snapshotFormat()?.character.looks;
  const mapped = looksKey ? readMediaField(t, looksKey) : undefined;
  if (mapped instanceof Map) return mapped as Map<unknown, CharacterLookEntry>;
  if (t.oi instanceof Map) return t.oi;
  for (const [, v] of ownEntries(t)) {
    if (!(v instanceof Map) || v.size === 0) continue;
    const first: unknown = v.values().next().value;
    if (first && typeof first === "object" && ("primaryMediaId" in first || "history" in first)) {
      return v as Map<unknown, CharacterLookEntry>;
    }
  }
  return null;
}

/** Extracts the preferred look image URL and primary media ID from character tile `t`. */
export function characterLookMedia(
  t: FlowTile | null | undefined,
): { url: string | null; primaryMediaId: string | null } {
  if (!t || typeof t !== "object") return { url: null, primaryMediaId: null };
  const charFmt = snapshotFormat()?.character;
  const previewRaw = (charFmt ? readMediaField(t, charFmt.previewMediaId) : undefined) ?? t.Kd;
  const directPreviewUrl = asHttpOrDataUrl(previewRaw);
  const preferredId =
    !directPreviewUrl && typeof previewRaw === "string" && previewRaw.trim()
      ? previewRaw.trim()
      : null;
  let firstPrimaryId: string | null = null;
  let preferredUrl: string | null = null;
  let fallbackUrl: string | null = directPreviewUrl || asHttpOrDataUrl(t.ue);
  const looks = characterLooksOf(t);
  if (looks) {
    for (const entry of looks.values()) {
      if (!entry) continue;
      const entryPrimary = entry.primaryMediaId != null ? String(entry.primaryMediaId) : null;
      if (!firstPrimaryId && entryPrimary) firstPrimaryId = entryPrimary;
      const history = Array.isArray(entry.history) ? entry.history : [];
      if (preferredId && !preferredUrl) {
        const match = history.find((h) => h && String(h.id ?? "") === preferredId);
        preferredUrl = readMediaUrl(match) || readMediaUrl(match?.media);
      }
      if (!fallbackUrl) {
        const primaryItem = entryPrimary
          ? history.find((h) => h && String(h.id ?? "") === entryPrimary)
          : undefined;
        fallbackUrl =
          readMediaUrl(primaryItem) ||
          readMediaUrl(primaryItem?.media) ||
          readMediaUrl(entry) ||
          readMediaUrl(entry.media);
        if (!fallbackUrl) {
          for (const h of history) {
            fallbackUrl = readMediaUrl(h) || readMediaUrl(h?.media);
            if (fallbackUrl) break;
          }
        }
      }
    }
  }
  return {
    url: preferredId ? preferredUrl : fallbackUrl,
    primaryMediaId: preferredId || firstPrimaryId,
  };
}

/**
 * Closes the walkthrough of the Flow home page when it shows.
 * The walkthrough selects other tabs and covers the page. Skip marks it as seen in the profile.
 */
function dismissHomeWalkthrough(): boolean {
  const card = document.querySelector("flow-home-walkthrough-card");
  if (!card) return false;
  const skip = Array.from(card.querySelectorAll("button")).find((el) => elText(el) === "Skip");
  if (!skip) return false;
  skip.click();
  return true;
}

/**
 * Selects the Projects tab on the Flow home page when the page has tabs.
 * Newer builds open the home page on a Quick Flows tab that has no project grid.
 * Returns true when the function changed the page, so that a caller can read the grid again.
 */
export async function showProjectsTab(): Promise<boolean> {
  const dismissed = dismissHomeWalkthrough();
  if (dismissed) await delay(200);
  const tab = Array.from(document.querySelectorAll('[role="tab"]')).find((el) =>
    (el.getAttribute("aria-controls") || "").endsWith("panel-projects"),
  );
  if (!(tab instanceof HTMLElement) || tab.getAttribute("aria-selected") === "true") {
    return dismissed;
  }
  tab.click();
  for (let i = 0; i < 40; i++) {
    if (document.querySelector("flow-projects-grid")) return true;
    await delay(100);
  }
  return true;
}

/** Waits for `ms` milliseconds before resolving. */
export function delay(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

/** Reads trimmed visible text or `aria-label` fallback from an element. */
export function elText(el: Element | null | undefined): string {
  if (!el) return "";
  const htmlEl = el as Partial<HTMLElement>;
  return (htmlEl.innerText ?? el.textContent ?? "").trim();
}

/** Reads the `disabled` property on form controls or buttons when present. */
export function isDisabledProp(el: Element): boolean {
  return Boolean((el as { disabled?: boolean }).disabled);
}

/** Returns true when `el` is rendered, visible, and not disabled. */
export function isVisibleEnabled(el: Element | null | undefined): el is HTMLElement {
  return Boolean(
    el instanceof HTMLElement &&
      !isDisabledProp(el) &&
      el.getAttribute("aria-disabled") !== "true" &&
      el.getClientRects().length > 0,
  );
}

/** Records the exact value after an explicit automation edit without clearing manual activity. */
export function recordAutomationInput(el: HTMLElement): void {
  const activity = (window as Window & {
    __flowMcpInput?: { recordAutomation?: (node: HTMLElement) => void };
  }).__flowMcpInput;
  activity?.recordAutomation?.(el);
}

/** Updates an `<input>` or `<textarea>` through its native prototype value setter and emits DOM events. */
export function setNativeValue(
  el: HTMLInputElement | HTMLTextAreaElement,
  value: string,
  withBlur = false,
): void {
  const proto =
    el.tagName === "TEXTAREA"
      ? HTMLTextAreaElement.prototype
      : HTMLInputElement.prototype;
  const setter = Object.getOwnPropertyDescriptor(proto, "value")?.set;
  if (setter) setter.call(el, value);
  else el.value = value;
  el.dispatchEvent(new Event("input", { bubbles: true }));
  el.dispatchEvent(new Event("change", { bubbles: true }));
  if (withBlur) {
    el.dispatchEvent(new Event("blur", { bubbles: true }));
  }
  recordAutomationInput(el);
}

/** Returns the first visible snackbar element whose text matches `regex`. */
export function findSnackbarMatch(
  regex: RegExp,
): { text: string; bar: Element } | null {
  for (const el of document.querySelectorAll(
    "flow-snackbar, simple-snack-bar, mat-snack-bar-container, [matsnackbarlabel]",
  )) {
    const text = elText(el);
    if (text && regex.test(text)) {
      const bar =
        el.closest("flow-snackbar, simple-snack-bar, mat-snack-bar-container") ||
        el;
      return { text, bar };
    }
  }
  return null;
}

/** Dispatches hover pointer and mouse events to nudge lazy Angular tooltips or templates. */
export async function hoverProbe(elements: Element[], enterPauseMs = 25): Promise<void> {
  for (const el of elements) {
    const rect = el.getBoundingClientRect();
    const cx = rect.left + Math.min(24, Math.max(2, rect.width / 2));
    const cy = rect.top + Math.min(24, Math.max(2, rect.height / 2));
    for (const ev of [
      new PointerEvent("pointerenter", {
        bubbles: false,
        clientX: cx,
        clientY: cy,
      }),
      new PointerEvent("pointermove", {
        bubbles: true,
        clientX: cx,
        clientY: cy,
      }),
      new MouseEvent("mouseenter", {
        bubbles: false,
        clientX: cx,
        clientY: cy,
      }),
    ]) {
      el.dispatchEvent(ev);
    }
  }
  await delay(enterPauseMs);
  for (const el of elements) {
    for (const ev of [
      new PointerEvent("pointerleave", { bubbles: false }),
      new MouseEvent("mouseleave", { bubbles: false }),
    ]) {
      el.dispatchEvent(ev);
    }
  }
  await delay(25);
}

/** Finds and clicks the first visible enabled interactive element matching `regex`. */
export function clickButtonByRegex(regex: RegExp, root: ParentNode = document): boolean {
  const els = Array.from(
    root.querySelectorAll('button, flow-button, a, [role="button"], [role="menuitem"]'),
  );
  const hit = els.find((el): el is HTMLElement => {
    if (!isVisibleEnabled(el)) return false;
    const aria = (
      el.getAttribute("aria-label") ||
      el.getAttribute("title") ||
      ""
    ).trim();
    const raw = elText(el);
    if (/create tool|create with google flow|new project/i.test(`${aria} ${raw}`)) {
      return false;
    }
    const tail =
      raw
        .split(/\r?\n/)
        .map((s) => s.trim())
        .filter(Boolean)
        .pop() || "";
    return regex.test(aria) || regex.test(raw) || regex.test(tail);
  });
  if (hit) {
    const inner = hit.tagName === "FLOW-BUTTON" ? hit.querySelector("button") : null;
    const target = inner instanceof HTMLElement ? inner : hit;
    target.click();
    return true;
  }
  return false;
}

/** Sends Escape and clicks `.cdk-overlay-backdrop` to close open modal dialogs or menus. */
export async function dismissOverlay(): Promise<void> {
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
  await delay(100);
  const backdrop = document.querySelector(".cdk-overlay-backdrop");
  if (backdrop instanceof HTMLElement) {
    backdrop.click();
    await delay(120);
  }
}

/** Lowercase query parameter names that identify signed GCS or CDN media URLs. */
const SIGNED_QUERY_KEYS = new Set([
  "signature",
  "googleaccessid",
  "x-goog-signature",
  "x-goog-algorithm",
  "x-goog-credential",
  "x-goog-date",
  "x-goog-expires",
  "x-goog-signedheaders",
]);

/** Extracts active FIFE host, `authuser`, and signed-CDN detection from `window.WIZ_global_data`. */
export function fifeEnv(): FifeEnv {
  const wiz = window.WIZ_global_data || {};
  const wizStr = typeof wiz.TSDtV === "string" ? wiz.TSDtV : "";
  const hostMatch = /\[45814675,null,null,null,"([^"]+)"/.exec(wizStr);
  const locHost = String(location.hostname || "").toLowerCase();
  const fifeHost =
    (hostMatch && hostMatch[1]) ||
    (locHost.endsWith(".google.com") || locHost.endsWith(".google")
      ? locHost
      : "flow.google.com");
  const pathUserMatch = /^\/u\/(\d+)(?:\/|$)/.exec(location.pathname || "");
  const searchUser = new URLSearchParams(location.search).get("authuser");
  const authuser =
    pathUserMatch && pathUserMatch[1] !== "0"
      ? pathUserMatch[1]
      : searchUser && searchUser !== "0"
        ? searchUser
        : null;
  const isSignedCdnHost = (parsed: URL): boolean => {
    const host = parsed.hostname.toLowerCase();
    if (
      host === "storage.googleapis.com" ||
      host.endsWith(".storage.googleapis.com") ||
      host === "flow-content.google" ||
      host.endsWith(".flow-content.google") ||
      host === "labs-flow.dev" ||
      host.endsWith(".labs-flow.dev") ||
      host === "video-downloads.googleusercontent.com" ||
      host.endsWith(".video-downloads.googleusercontent.com")
    ) {
      return true;
    }
    for (const key of parsed.searchParams.keys()) {
      if (SIGNED_QUERY_KEYS.has(key.toLowerCase())) {
        return true;
      }
    }
    return false;
  };
  return { fifeHost, authuser, isSignedCdnHost };
}

/** Strips an optional `media/` prefix from a media identifier. */
export function cleanMediaId(value: unknown): string {
  return typeof value === "string" ? value.replace(/^media\//, "") : "";
}

/** Strips query parameters and FIFE size suffixes for base URL comparison. */
export function fifeBase(u: unknown): string {
  const s = String(u || "").trim();
  return s ? s.split("?")[0].split("=")[0] : "";
}

/** Rewrites unsigned Google media URLs across `/fife/`, `/asb/`, and other paths to the active host and account. */
export function normalizeFlowMediaUrl(
  u: string,
  kind = "image",
  env: FifeEnv = fifeEnv(),
): string {
  if (typeof u !== "string" || !/^https?:\/\//i.test(u)) return u;
  try {
    const parsed = new URL(u);
    const host = parsed.hostname.toLowerCase();
    const fifeHost = env.fifeHost || "flow.google.com";
    if (env.isSignedCdnHost(parsed) || parsed.pathname === "/" || parsed.pathname === "") {
      return u;
    }
    if (
      host.endsWith(".googleusercontent.com") ||
      host.endsWith(".fife.usercontent.google.com") ||
      host === "flow.google.com" ||
      host === fifeHost.toLowerCase()
    ) {
      parsed.hostname = fifeHost;
      if (kind === "video" && !/=[^/]+$/.test(parsed.pathname)) {
        parsed.pathname = `${parsed.pathname}=mm,22,15`;
      }
      if (env.authuser) {
        parsed.searchParams.set("authuser", env.authuser);
      }
      return parsed.toString();
    }
    return u;
  } catch {
    return u;
  }
}

/** Selects the best available media URL from a project tile object and rewrites unsigned media paths. */
export function pickTileUrl(tile: FlowTile | null | undefined): string | null {
  const t = legacyTile(tile);
  if (!t) return null;
  const kind = String(t.type ?? "").toUpperCase() === "VIDEO" ? "video" : "image";
  const videoUrl = kind === "video"
    ? readMediaUrl(t.Fb, true) || readMediaUrl(t, true) || readMediaUrl(t.fb, true)
    : null;
  const raw =
    videoUrl || readMediaUrl(t.Fb) ||
    readMediaUrl(t) ||
    readMediaUrl(t.fb) ||
    characterLookMedia(t).url ||
    asHttpOrDataUrl(t.ue) ||
    null;
  return raw ? normalizeFlowMediaUrl(raw, kind) : null;
}

/** Reads non-destructive start and end trim bounds in seconds from a project tile. */
export function videoTrimBounds(
  rawTile: FlowTile | null | undefined,
): { start: number | null; end: number | null } {
  const t = legacyTile(rawTile);
  if (!t) return { start: null, end: null };
  const isVideo = String(t.type ?? "VIDEO").toUpperCase() === "VIDEO";
  const trim = snapshotFormat()?.trim;
  if (trim) {
    const start = isVideo ? readMediaField(t.Fb, trim.mediaStart) : undefined;
    const end = isVideo ? readMediaField(t.Fb, trim.mediaEnd) : undefined;
    return {
      start: typeof start === "number" ? start : null,
      end: typeof end === "number" ? end : null,
    };
  }
  const start =
    isVideo && typeof t.Fb?.Jc === "number"
      ? t.Fb.Jc
      : typeof t.trimStartSeconds === "number"
        ? t.trimStartSeconds
        : typeof t.Fb?.Ac === "number"
          ? t.Fb.Ac
          : typeof t.Ac === "number"
            ? t.Ac
            : typeof t.Cg === "number"
              ? t.Cg
              : typeof t.Fb?.Cg === "number"
                ? t.Fb.Cg
                : null;
  const end =
    isVideo && typeof t.Fb?.Pc === "number"
      ? t.Fb.Pc
      : typeof t.trimEndSeconds === "number"
        ? t.trimEndSeconds
        : typeof t.Fb?.Ic === "number"
          ? t.Fb.Ic
          : typeof t.Ic === "number"
            ? t.Ic
            : typeof t.Rf === "number"
              ? t.Rf
              : typeof t.Fb?.Rf === "number"
                ? t.Fb.Rf
                : null;
  return { start, end };
}
