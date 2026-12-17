// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

// Reads the server state of Flow media by media ID.
//
// Flow keeps the media status of an Agent turn at the value that it had when the
// turn ended. Videos are usually still "scheduled" at that time. This module asks
// Flow for each media record: a record with a playable URL is done, a record
// without one is still rendering, and NOT_FOUND means that Flow has no such media.
// Flow answers NOT_FOUND for a refused generation, and also for a wrong ID.

import { readAccountCredits } from "./read_store_snapshot";
import { readMediaRecord, resolveVideoUrl } from "./resolve_video_url";

/** One media item to look up. */
export interface MediaQuery {
  /** Flow media ID. */
  media_id: string;
  /** Expected media kind (`video`, `image`, or `audio`) when the caller knows it. */
  kind?: string | null;
}

/** Server state of one media item. */
interface MediaState {
  /** Flow media ID. */
  media_id: string;
  /** `done`, `pending`, `not_found`, or `unknown`. */
  status: "done" | "pending" | "not_found" | "unknown";
  /** Project asset ID that holds the media. */
  asset_id?: string;
  /** Project ID that holds the media. */
  project_id?: string;
  /** Media kind of the playable URL. */
  media_kind?: string;
  /** Lookup error for `unknown`. */
  error?: string;
}

/** Time budget for each Flow request. */
const LOOKUP_TIMEOUT_MS = 15_000;

/** Maximum number of media items in one call. */
const MAX_QUERIES = 32;

/** Model key parts that identify a video generation in a media record. */
const VIDEO_MODEL_PATTERN = /(?:^|_)(?:i2v|t2v|r2v|v2v)(?:_|$)|^veo_|^macaron_/;

/** Returns the string at a zero-based index of a JSPB array. */
function stringAt(record: unknown, index: number): string | undefined {
  if (!Array.isArray(record)) return undefined;
  const value: unknown = record[index];
  return typeof value === "string" && value ? value : undefined;
}

/** Returns true when any string in the record is a video model key. */
function recordIsVideo(record: unknown, depth = 0): boolean {
  if (typeof record === "string") return VIDEO_MODEL_PATTERN.test(record);
  if (!Array.isArray(record) || depth > 8) return false;
  return record.some((item) => recordIsVideo(item, depth + 1));
}

/** Looks up one media item. */
async function lookupOne(query: MediaQuery): Promise<MediaState> {
  const mediaId = String(query.media_id ?? "").trim();
  const read = await readMediaRecord(mediaId, LOOKUP_TIMEOUT_MS);
  if (!read.ok) return { media_id: mediaId, status: "unknown", error: read.error };
  if (read.record == null) return { media_id: mediaId, status: "not_found" };
  const found = {
    media_id: mediaId,
    asset_id: stringAt(read.record, 2),
    project_id: stringAt(read.record, 1),
  };
  const resolved = await resolveVideoUrl(mediaId, LOOKUP_TIMEOUT_MS, true);
  if (!resolved.ok) return { ...found, status: "pending" };
  const expectsVideo = query.kind === "video" || recordIsVideo(read.record);
  if (expectsVideo && resolved.media_kind !== "video") {
    return { ...found, status: "pending", media_kind: resolved.media_kind };
  }
  return { ...found, status: "done", media_kind: resolved.media_kind };
}

/**
 * Looks up the server state of up to 32 media items and reads the credit balance.
 *
 * The credit balance is null in the Agent page, which does not load the credit service.
 */
export async function lookupMedia(queries: MediaQuery[]) {
  if (!Array.isArray(queries)) return { ok: false as const, error: "invalid_media_query" };
  const media = await Promise.all(
    queries
      .filter((query) => typeof query?.media_id === "string" && query.media_id.trim())
      .slice(0, MAX_QUERIES)
      .map(lookupOne),
  );
  return { ok: true as const, media, credits: readAccountCredits() };
}
