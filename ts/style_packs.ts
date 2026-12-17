// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

// Read the style packs of the account and attach one to the prompt box or an Agent message.

import { readOwn } from "./angular";
import { delay } from "./dom";
import { frontendBuild, promptItemsFormat, readBuildLabel } from "./frontend_builds";
import { readPromptItems } from "./prompt_items";
import { postRpc } from "./resolve_video_url";

/** RPC that lists the style packs of the account. */
const LIST_RPC = "orwuxb";

/** Media type of a style pack reference. */
const STYLE_PACK = "STYLE_PACK";

/** Source that Flow records when a person adds an ingredient with the add menu. */
const ADD_SOURCE = "PLUS_BUTTON";

/** Time limit for the list request. */
const LIST_TIMEOUT_MS = 15_000;

/** One style pack of the account. */
export interface StylePack {
  /** Style pack ID. */
  id: string;
  /** Name that Flow shows. */
  name: string;
  /** Short name without spaces that Flow keeps with a reference. */
  handle: string;
  /** Group that Flow shows the style pack in, such as `Lighting`. */
  category: string | null;
}

/** Style packs of the account, or the reason that the list failed. */
export type StylePackList =
  | { ok: true; style_packs: StylePack[] }
  | { ok: false; error: string };

/** Result of a style pack change in the prompt box. */
export type StylePackResult =
  | { ok: true; style_pack?: { id: string; name: string } }
  | { ok: false; error: string; detail?: string };

/** Converts one row of the list response to a style pack. */
function toStylePack(row: unknown): StylePack | null {
  if (!Array.isArray(row)) return null;
  const [id, name, handle, , categories] = row as unknown[];
  if (typeof id !== "string" || !id || typeof name !== "string" || !name) return null;
  const first = Array.isArray(categories) ? categories.find((c) => typeof c === "string") : null;
  return {
    id,
    name,
    handle: typeof handle === "string" ? handle : "",
    category: typeof first === "string" ? first : null,
  };
}

/** Reads the style packs of the account with the same request that the add menu sends. */
export async function listStylePacks(): Promise<StylePackList> {
  const wiz = window.WIZ_global_data || {};
  const at = typeof wiz.SNlM0e === "string" ? wiz.SNlM0e : "";
  const sid = typeof wiz.FdrFJe === "string" ? wiz.FdrFJe : "";
  if (!at) return { ok: false, error: "missing_wiz" };
  const { messages, error } = await postRpc(LIST_RPC, [], {
    at,
    sid,
    bl: readBuildLabel() ?? "",
    signal: AbortSignal.timeout(LIST_TIMEOUT_MS),
  });
  if (error) return { ok: false, error: `style_pack_list_failed:${error}` };
  const body = messages.find((message) => message != null);
  const rows = Array.isArray(body) && Array.isArray(body[0]) ? body[0] : [];
  return {
    ok: true,
    style_packs: rows.map(toStylePack).filter((pack): pack is StylePack => pack !== null),
  };
}

/**
 * Finds the style pack that `query` names exactly: its ID, its handle, or its name.
 *
 * Case, spaces, and punctuation do not count, so "Bird's-eye view" finds `birdseyeview`.
 * A part of a name does not match, so "Backlit" does not find "Backlit subject".
 */
export function matchStylePack(query: string, packs: StylePack[]): StylePack | undefined {
  const wanted = query.trim().toLowerCase();
  const compact = wanted.replace(/[^a-z0-9]/g, "");
  return (
    packs.find((pack) => pack.id.toLowerCase() === wanted) ??
    packs.find((pack) => compact !== "" && pack.handle.toLowerCase() === compact) ??
    packs.find((pack) => pack.name.toLowerCase().replace(/[^a-z0-9]/g, "") === compact && compact !== "")
  );
}

/** Finds each requested style pack, or gives the first name that has no match. */
export async function resolveStylePacks(
  queries: string[],
): Promise<{ ok: true; packs: StylePack[] } | { ok: false; error: string; detail?: string }> {
  const list = await listStylePacks();
  if (!list.ok) return list;
  const packs: StylePack[] = [];
  for (const query of queries) {
    const pack = matchStylePack(query, list.style_packs);
    if (!pack) {
      return {
        ok: false,
        error: "style_pack_not_found",
        detail: `No style pack is named '${query}'. Call flow_assets with kind "style_pack" for the names`,
      };
    }
    if (!packs.some((known) => known.id === pack.id)) packs.push(pack);
  }
  return { ok: true, packs };
}

/** Builds a native style pack reference, or returns undefined on a build without style packs. */
export function stylePackReference(pack: StylePack): Record<string, unknown> | undefined {
  const format = frontendBuild(readBuildLabel())?.stylePacks;
  if (!format) return undefined;
  const make = readOwn(readOwn(window, "default_AiSandboxAngularFrontend"), format.reference);
  if (typeof make !== "function") return undefined;
  const reference: unknown = make({
    [format.id]: pack.id,
    handle: pack.handle,
    displayName: pack.name,
  });
  return reference &&
    typeof reference === "object" &&
    readOwn(reference, "mediaType") === STYLE_PACK &&
    readOwn(reference, format.id) === pack.id
    ? (reference as Record<string, unknown>)
    : undefined;
}

/** Returns the style pack ID of a prompt item, or undefined for another kind of item. */
function itemStylePackId(item: unknown, idField: string): string | undefined {
  if (readOwn(item, "mediaType") !== STYLE_PACK) return undefined;
  const id = readOwn(item, idField);
  return typeof id === "string" ? id : undefined;
}

/**
 * Makes `query` the only style pack in the prompt box of the project page.
 *
 * With no query, removes the style packs that an earlier job left. Flow accepts one style
 * pack, for images only. The item state tells when the mode does not accept it.
 */
export async function applyStylePack(
  page: unknown,
  query: string | null | undefined,
): Promise<StylePackResult> {
  const wanted = query?.trim() || "";
  const format = frontendBuild(readBuildLabel())?.stylePacks;
  const items = promptItemsFormat();
  const store = items ? readOwn(page, items.store) : undefined;
  if (!format || !items || !store) {
    return wanted
      ? { ok: false, error: "style_pack_unsupported", detail: "This Flow build or page has no style pack support" }
      : { ok: true };
  }
  const remove = readOwn(store, format.remove);
  const add = readOwn(store, format.add);
  if (typeof remove !== "function" || typeof add !== "function") {
    return wanted ? { ok: false, error: "style_pack_unsupported" } : { ok: true };
  }
  let pack: StylePack | undefined;
  if (wanted) {
    const resolved = await resolveStylePacks([wanted]);
    if (!resolved.ok) return resolved;
    pack = resolved.packs[0];
  }
  for (const item of readPromptItems(page) ?? []) {
    const id = itemStylePackId(item, format.id);
    if (id && id !== pack?.id) remove.call(store, { id: readOwn(item, "id") ?? id });
  }
  if (!pack) return { ok: true };
  const present = () =>
    (readPromptItems(page) ?? []).find((item) => itemStylePackId(item, format.id) === pack.id);
  if (!present()) {
    const reference = stylePackReference(pack);
    if (!reference) return { ok: false, error: "style_pack_unsupported" };
    add.call(store, { [format.item]: reference, source: ADD_SOURCE });
  }
  for (let attempt = 0; attempt < 10 && !present(); attempt += 1) await delay(100);
  const item = present();
  if (!item) return { ok: false, error: "style_pack_not_attached", detail: pack.name };
  const state = readOwn(item, items.state);
  if (typeof state === "string" && state) {
    remove.call(store, { id: readOwn(item, "id") ?? pack.id });
    return {
      ok: false,
      error: "style_pack_not_allowed",
      detail: `Flow did not accept the style pack in this mode (${state}). Style packs work only for images`,
    };
  }
  return { ok: true, style_pack: { id: pack.id, name: pack.name } };
}
