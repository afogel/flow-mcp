// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

// Flow Agent modes: Standard (Gemini Hydrogen) and Deep thinking (Gemini Neon).
//
// Flow keeps the mode of each Agent session and a default mode for new sessions in browser
// storage. The Agent transport reads the mode of the session when it sends a turn. Deep thinking
// has a quota. When the quota is used up, Flow sends Standard turns.

import type { AgentInjector } from "./agent_settings";
import { readOwn } from "./angular";
import { agentModeFormat } from "./frontend_builds";

/** Agent mode names that MCP uses. */
export type AgentModeName = "standard" | "deep_thinking";

/** Native mode values by MCP name. */
const NATIVE_MODES: Readonly<Record<AgentModeName, string>> = {
  standard: "standard",
  deep_thinking: "max",
};

/** Mode store and functions resolved for one page. */
interface ModeServices {
  /** Native mode store. */
  store: object;
  /** Native Deep thinking quota service. */
  quota: Record<string, unknown>;
  /** Sets the mode of one session. */
  setSession: (store: object, change: { sessionId: string; mode: string }) => void;
  /** Sets the default mode, and the mode of a session when one is given. */
  setDefault: (store: object, change: { sessionId?: string; mode: string }) => void;
  /** Gives the mode that the next turn of a session uses. */
  effective: (store: object, sessionId?: string) => unknown;
  /** Field names of the quota state. */
  fields: { quotaView: string; exhausted: string; percent: string; resetsAt: string };
}

/** Converts a native mode value to the MCP name. */
function publicMode(value: unknown): AgentModeName | null {
  if (value === "standard") return "standard";
  if (value === "max") return "deep_thinking";
  return null;
}

/** Resolves the mode services of the active build through the page injector, or returns null. */
function modeServices(injector: AgentInjector): ModeServices | null {
  const format = agentModeFormat();
  if (!format || typeof injector.get !== "function") return null;
  const namespace = readOwn(window, "default_AiSandboxAngularFrontend");
  const [storeToken, quotaToken, setSession, setDefault, effective] = [
    format.store, format.quota, format.setSession, format.setDefault, format.effective,
  ].map((name) => readOwn(namespace, name));
  if (
    typeof storeToken !== "function" || typeof quotaToken !== "function" ||
    typeof setSession !== "function" || typeof setDefault !== "function" ||
    typeof effective !== "function"
  ) {
    return null;
  }
  try {
    const store = injector.get(storeToken);
    const quota = injector.get(quotaToken);
    if (!store || typeof store !== "object" || !quota || typeof quota !== "object") return null;
    return {
      store,
      quota: quota as Record<string, unknown>,
      setSession: setSession as ModeServices["setSession"],
      setDefault: setDefault as ModeServices["setDefault"],
      effective: effective as ModeServices["effective"],
      fields: format,
    };
  } catch {
    return null;
  }
}

/** Calls a signal on the quota service and returns its value. */
function readSignal(owner: Record<string, unknown>, name: string): unknown {
  const signal = owner[name];
  if (typeof signal !== "function") return undefined;
  try {
    return (signal as () => unknown).call(owner);
  } catch {
    return undefined;
  }
}

/** Reads the Deep thinking quota. Fields that Flow does not show are null. */
function quotaView(services: ModeServices) {
  const { quota, fields } = services;
  const exhausted = readSignal(quota, fields.exhausted) === true;
  const state = readSignal(quota, fields.quotaView);
  const record = state && typeof state === "object" ? state as Record<string, unknown> : null;
  // Flow shows the percent and the reset time only for quota states 2, 3, and 4.
  const shown = typeof record?.state === "number" && record.state >= 2 && record.state <= 4;
  const percent = record?.[fields.percent];
  const reset = record?.[fields.resetsAt];
  return {
    available: !exhausted,
    remaining_percent: exhausted ? 0 : shown && typeof percent === "number" ? percent : null,
    resets_at: shown && reset instanceof Date ? reset.toISOString() : null,
  };
}

/** Returns the default Agent mode and the Deep thinking quota, or undefined on a build without modes. */
export function agentModeView(injector: AgentInjector) {
  const services = modeServices(injector);
  if (!services) return undefined;
  return {
    default_mode: publicMode(services.effective(services.store, undefined)),
    deep_thinking: quotaView(services),
  };
}

/** Returns the mode that the next turn of `sessionId` uses, or null on a build without modes. */
export function sessionAgentMode(injector: AgentInjector, sessionId: string): AgentModeName | null {
  const services = modeServices(injector);
  return services ? publicMode(services.effective(services.store, sessionId)) : null;
}

/**
 * Sets the mode of one session, or the default mode for new sessions when `sessionId` is absent.
 *
 * The result gives the mode that Flow will use. It is `standard` when Deep thinking has no quota.
 * The result is null on a build without Agent modes.
 */
export function setAgentMode(
  injector: AgentInjector,
  mode: AgentModeName,
  sessionId?: string,
): AgentModeName | null {
  const services = modeServices(injector);
  if (!services) return null;
  const native = NATIVE_MODES[mode];
  if (sessionId === undefined) services.setDefault(services.store, { mode: native });
  else services.setSession(services.store, { sessionId, mode: native });
  return publicMode(services.effective(services.store, sessionId));
}
