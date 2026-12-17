// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

// Reads the failure notices that Flow shows when it refuses or cannot run a generation.
//
// A refused generation makes no tile, so a job that only watches tiles waits until its
// time limit. The snackbar text tells the job at once that Flow will not make the media.

import { elText } from "./dom";

/** Elements that hold Flow snackbar text. */
const NOTICE_SELECTOR =
  "flow-snackbar, simple-snack-bar, mat-snack-bar-container, [matsnackbarlabel]";

/** Snackbar text that tells that a generation failed or that Flow refused it. */
const FAILURE_PATTERN =
  /violate our policies|was blocked because|can't generate|couldn't generate|failed to generate|unusual activity|try a different prompt/i;

/** Most characters of one notice in a result. */
const NOTICE_LIMIT = 400;

/** Returns the visible snackbar texts that tell of a failed or refused generation. */
export function generationNotices(): string[] {
  const texts = new Set<string>();
  for (const el of document.querySelectorAll(NOTICE_SELECTOR)) {
    const text = elText(el);
    if (text && FAILURE_PATTERN.test(text)) texts.add(text.slice(0, NOTICE_LIMIT));
  }
  return [...texts];
}
