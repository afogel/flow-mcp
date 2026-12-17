// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

// Field names in verified builds of the Flow front end.

import type { AgentAttachmentExport } from "./agent_attachments";
import type { AgentExport } from "./agent_protocol";
import type { AgentWireFormat } from "./agent_wire";
import type { AgentSettingsExport } from "./agent_settings_protocol";
import type { MediaUploadExport } from "./project_upload";
import { DECEMBER_08_BUILD } from "./frontend_dec08";
import { DECEMBER_10_BUILD } from "./frontend_dec10";
import { DECEMBER_10_P4_BUILD } from "./frontend_dec10_p4";
import { DECEMBER_13_BUILD } from "./frontend_dec13";
import { DECEMBER_14_BUILD } from "./frontend_dec14";
import { DECEMBER_15_BUILD } from "./frontend_dec15";

/** Field names for the collection write requests of one build. */
export interface CollectionWriteFormat {
  /** Tile ID in a single-tile request. */
  tileId: string;
  /** Change in a single-tile request. */
  tileChange: string;
  /** Destination in a collection move request. */
  moveTarget: string;
  /** Tiles in a collection move request. */
  moveTiles: string;
  /** Collection IDs in a verified deletion request. */
  deleteCollections?: string;
}

/** Field names for the asset trash requests of one build. */
export interface AssetTrashFormat {
  /** Entries in a batch trash request. */
  entries: string;
  /** Tile in a batch trash entry. */
  tile: string;
  /** Trash flag in a batch entry. */
  trashed: string;
  /** Timestamp in the batch request. */
  date: string;
  /** Trash destination in a batch entry. */
  destination: string;
  /** Workflow IDs in a scene clip deletion request. */
  sceneWorkflows: string;
}

/** Request formats verified for internal Flow operations. */
export interface FrontendFormats {
  /** Direct Flow Agent session and turn operations. */
  agent_chat: AgentChatFormat;
  /** Agent references and local media uploads. */
  agent_attachments: AgentAttachmentFormat;
  /** Local media uploads to a project library. */
  project_upload: ProjectUploadFormat;
  /** Project-level Agent preferences and memory. */
  agent_settings: AgentSettingsFormat;
  /** Direct collection writes. */
  collection_write: CollectionWriteFormat;
  /** Asset trash through the project store. */
  asset_trash_store: AssetTrashFormat;
  /** Character personality note update. */
  character_bio: CharacterBioFormat;
}

/** Managed operations that every verified Flow build must cover. */
export const FRONTEND_OPERATIONS = [
  "agent_chat",
  "agent_attachments",
  "agent_settings",
  "project_upload",
  "collection_write",
  "character_bio",
  "asset_trash_store",
] as const satisfies readonly (keyof FrontendFormats)[];

/** Browser exports required for native Agent settings requests. */
export const AGENT_SETTINGS_EXPORTS = [
  "projectService",
  "projectKey",
  "modelService",
  "modelKey",
  "fetchModels",
  "serviceTier",
  "locale",
  "modelOptions",
  "defaultModel",
  "selectModel",
  "aspectLabels",
  "videoAspects",
  "imageAspect",
  "videoAspect",
  "request",
  "settings",
  "mask",
  "card",
  "rpc",
  "updateMethod",
  "finish",
  "message",
  "maskPaths",
  "string",
  "strings",
  "enumValue",
  "integer",
  "boolean",
  "setCards",
  "setMemoryEnabled",
] as const satisfies readonly AgentSettingsExport[];

/** Browser exports required for native Agent chat sessions and turns. */
export const AGENT_EXPORTS = [
  "allocate",
  "init",
  "sessionList",
  "readSession",
  "resume",
  "rows",
  "metadata",
  "string",
  "turnType",
  "turns",
  "decode",
  "hydrate",
  "reply",
  "permission",
  "plan",
  "newEnvelope",
  "setContent",
  "mutable",
  "finish",
  "newContent",
  "setParts",
  "newPart",
  "setText",
  "errors",
  "legacyDecision",
  "clearLegacyRequest",
  "oneOf",
  "toolEventType",
  "toolEventGroup",
  "toolResultType",
  "resultItems",
  "structFields",
  "valueString",
] as const satisfies readonly AgentExport[];

/** Browser exports required for Agent attachments and local uploads. */
export const AGENT_ATTACHMENT_EXPORTS = [
  "reference",
  "message",
  "text",
  "id",
  "validateFiles",
  "isVideo",
  "mimeType",
  "imageSize",
  "videoInfo",
  "confirmUpload",
] as const satisfies readonly AgentAttachmentExport[];

/** Browser exports and service fields for Agent settings. */
export interface AgentSettingsFormat {
  /** Project metadata service's query client. */
  queryClient: string;
  /** Project metadata service's request client. */
  requestClient: string;
  /** Browser exports for native settings requests. */
  exports: Readonly<Record<AgentSettingsExport, string>>;
  /** Names of this build for project settings methods and catalogue fields. */
  wire: AgentSettingsWireFormat;
  /** Values that the build keeps inside its modules and does not export. */
  local?: AgentSettingsLocalFormat;
}

/** Values that the runtime builds for a build with no export for them. */
export interface AgentSettingsLocalFormat {
  /** Query key of the model catalogue. */
  modelKey: readonly unknown[];
  /** Method on the model service that loads the catalogue. */
  fetchModels: string;
  /** Fields of the settings update method descriptor. */
  updateMethod: {
    /** Plain values by descriptor field. */
    values: Readonly<Record<string, unknown>>;
    /** Namespace exports by descriptor field. */
    exports: Readonly<Record<string, string>>;
    /** Namespace export with the marker symbol. */
    marker: string;
  };
}

/** Methods and fields used to read and encode one build's Agent settings. */
export interface AgentSettingsWireFormat {
  /** Method that gets the settings from the metadata response. */
  metadata: string;
  /** Method that encodes the request descriptor and message. */
  encode: string;
  /** New names of the settings message methods. */
  methods: Readonly<Record<string, string>>;
  /** Model group in the catalogue. */
  groups: string;
  /** Image model group. */
  imageModels: string;
  /** Video model group. */
  videoModels: string;
  /** Account tier defaults in the catalogue. */
  tierDefaults: string;
  /** Model list in the options request. */
  families: string;
  /** Usage codes in the options filter. */
  usages: string;
  /** Model ID in an option. */
  modelId: string;
  /** Preferred model ID in the selection request. */
  preferredModel: string;
}

/** Project page and browser exports for Agent chat. */
export interface AgentChatFormat {
  /** Exported project page component class. */
  page: string;
  /** Agent transport service on the project page. */
  transport: string;
  /** Angular injector on the project page. */
  injector: string;
  /** Exported Agent composer controller. */
  composer: string;
  /** Method on the composer that reports whether the page can send. */
  canSend: string;
  /** Exported permission response service. */
  permissions: string;
  /** Exported question response service. */
  questions: string;
  /** Signal with the page's project ID. */
  project: string;
  /** Lifecycle controller on the project page. */
  lifecycle: string;
  /** Destroyed flag on the lifecycle controller. */
  destroyed: string;
  /** Browser exports for the native Agent protocol. */
  exports: Readonly<Record<AgentExport, string>>;
  /** Names of this build for the native Agent fields and methods. */
  wire: AgentWireFormat;
}

/** Native services and request fields for local media uploads. */
export interface MediaUploadFormat {
  /** Project store on the page component. */
  store: string;
  /** Signal with all project tiles. */
  tiles: string;
  /** Query that loads the tiles for the active project. */
  tileQuery: string;
  /** Project mutation dispatcher. */
  dispatcher: string;
  /** Angular injector on the project page. */
  injector: string;
  /** Exported upload consent service. */
  consent: string;
  /** Functions that the verified build uses for uploads. */
  exports: Readonly<Record<MediaUploadExport, string>>;
  /** Fields in the native upload format. */
  fields: MediaUploadFields;
}

/** Upload functions that do not depend on Agent message support. */
export const MEDIA_UPLOAD_EXPORTS = [
  "id", "validateFiles", "isVideo", "mimeType", "imageSize", "videoInfo", "confirmUpload",
] as const satisfies readonly MediaUploadExport[];

/** Fields in the native request and reply for a local media upload. */
export interface MediaUploadFields {
  /** Accepted files in the validation result. */
  accepted: string;
  /** Error messages in the validation result. */
  errors: string;
  /** Duration in the video metadata. */
  duration: string;
  /** Workflow ID in the upload request. */
  workflow: string;
  /** Media ID in the upload request. */
  media: string;
  /** Local file in the upload request. */
  file: string;
  /** Date in the upload request. */
  date: string;
  /** Image dimensions in the upload request. */
  dimensions: string;
  /** Completion callbacks in the upload request. */
  completion: string;
  /** Project ID in the upload request. */
  project: string;
}

/** Project page fields and exports for Agent attachments. */
export interface AgentAttachmentFormat extends MediaUploadFormat {
  /** Functions for uploads and Agent message attachments. */
  exports: Readonly<Record<AgentAttachmentExport, string>>;
  /** Fields for uploads and Agent message attachments. */
  fields: AgentAttachmentFields;
}

/** Additional fields in the Agent attachment protocol. */
export interface AgentAttachmentFields extends MediaUploadFields {
  /** Character ID in a native reference. */
  character: string;
  /** Text content in the message request. */
  text: string;
  /** Attachment references in the message request. */
  references: string;
}

/** Project page and upload formats for an independent library upload. */
export interface ProjectUploadFormat {
  /** Class and lifecycle fields of the page that owns the upload services. */
  page: Pick<AgentChatFormat, "page" | "lifecycle" | "destroyed" | "project">;
  /** Native upload fields shared with Agent attachments. */
  media: MediaUploadFormat;
}

/** Field names for a character personality update. */
export interface CharacterBioFormat {
  /** Character ID in a single-tile request. */
  tileId: string;
  /** Change in a single-tile request. */
  tileChange: string;
  /** Text in a personality change. */
  notes: string;
}

/** Field names for the active project store and its tile query. */
export interface ProjectStoreFormat {
  /** Class of the project shell store. */
  storeClass: string;
  /** Lifecycle controller on the store. */
  lifecycle: string;
  /** Destroyed flag on the lifecycle controller. */
  destroyed: string;
  /** Project ID signal. */
  projectId: string;
  /** Service that owns the tile query and writes. */
  tilesService: string;
  /** Query client on the tile service. */
  queryClient: string;
  /** Project mutation dispatcher. */
  dispatcher: string;
  /** Tile rows in the query result. */
  rows: string;
  /** Signal query that loads the tiles of the active project. */
  tileQuery: string;
  /** Mutation runner on the project store. */
  mutator: string;
  /** Component slots that hold the injected project store. */
  componentSlots: readonly string[];
  /** Angular LView slot on an upgraded LContext wrapper. */
  lContextView: string;
  /** Field names of a scene tile and its workflow history. */
  scene?: SceneTileFormat;
  /** Native names for mutations that use the general store adapter. */
  mutations?: ProjectMutationFormat;
}

/** Fields that identify the contents of a scene tile. */
export interface SceneTileFormat {
  /** Clip array on a scene tile. */
  clips: string;
  /** Workflow history map on a scene tile. */
  history: string;
}

/** Names of fields used by the general project mutations. */
export interface ProjectMutationFormat {
  /** Tile ID in a single-tile request. */
  tileId: string;
  /** Change in a single-tile request. */
  tileChange: string;
  /** Workflow IDs used to create a scene or add clips. */
  sceneWorkflows: string;
  /** Collection ID in a scene creation request. */
  sceneCollection: string;
  /** Scene tile in a successful creation response. */
  sceneCreated: string;
  /** Scene ID in a request to add workflows. */
  sceneId: string;
  /** Start time in a video trim request. */
  trimStart: string;
  /** End time in a video trim request. */
  trimEnd: string;
}

/** Verified media payload fields used during snapshot reads. */
export interface SnapshotMediaFormat {
  /** Primary media payload property on an image or video tile. */
  container: string;
  /** Direct media URL property on a media payload or history item. */
  url: string;
  /** Lifecycle status property on a media payload. */
  status: string;
  /** Error payload property on a media payload. */
  error: string;
  /** Dimensions object property on a media payload. */
  dimensions: string;
  /** Video duration property in seconds on a media payload. */
  duration: string;
  /** Creation date property on a tile or media payload. */
  date: string;
  /** Boolean property that is true on uploaded media that Flow finished. */
  uploaded: string;
  /** Namespace export with the source symbol of uploaded media. */
  uploadSource: string;
}

/** Verified character tile and entity protobuf fields used during snapshot reads. */
export interface SnapshotCharacterFormat {
  /** Serialized entity message property on a character tile. */
  entity: string;
  /** Look workflow map property on a character tile. */
  looks: string;
  /** Preview media ID property on a character tile. */
  previewMediaId: string;
  /** Protobuf field number for `entity_info` on the entity message. */
  entityInfoField: number;
  /** Protobuf field number for `character_info` on `entity_info`. */
  characterInfoField: number;
  /** Protobuf field number for `audio_references` on `character_info`. */
  audioReferencesField: number;
  /** Protobuf field number for a preset voice ID on an audio reference. */
  presetVoiceField: number;
  /** Protobuf field number for a custom voice workflow ID on an audio reference. */
  customVoiceField: number;
  /** Protobuf field number for `personality_notes` on `character_info`. */
  notesField: number;
}

/** Verified tile type discriminants in the project tile store. */
export interface SnapshotTileTypesFormat {
  /** Collection tile type value. */
  collection: string;
  /** Asset tile type values included in project asset lists. */
  assets: readonly string[];
  /** Non-asset tile type values excluded from project asset lists and counts. */
  ignored: readonly string[];
}

/** Verified account credits service and balance accessors. */
export interface SnapshotCreditsFormat {
  /** Exported credits service class on the Angular frontend namespace. */
  service: string;
  /** Signal method returning the spendable total credit balance. */
  total: string;
  /** Query property on the credits service. */
  query: string;
  /** Method on the credits query message returning total credits. */
  balanceMethod: string;
}

/** Verified tile fields that every project tile carries. */
export interface SnapshotTileFormat {
  /** Soft-trash flag on a tile. */
  trashed: string;
  /** Parent collection ID on a tile. */
  parentCollection: string;
}

/** Verified trim bounds on a video media payload and scene clip fields. */
export interface SnapshotTrimFormat {
  /** Trim start in seconds on a trimmed video media payload. */
  mediaStart: string;
  /** Trim end in seconds on a trimmed video media payload. */
  mediaEnd: string;
  /** Start of a scene clip in seconds. */
  clipStart: string;
  /** End of a scene clip in seconds. */
  clipEnd: string;
  /** Duration of a scene clip in seconds. */
  clipDuration: string;
}

/** Verified snapshot field map for one frontend build. */
export interface SnapshotFormat {
  /** Tile-level flags and references. */
  tile: SnapshotTileFormat;
  /** Trim and scene clip time fields. */
  trim: SnapshotTrimFormat;
  /** Media payload and URL properties. */
  media: SnapshotMediaFormat;
  /** Character look, preview, and entity properties. */
  character: SnapshotCharacterFormat;
  /** Tile type discriminants for assets, collections, and non-asset items. */
  tileTypes: SnapshotTileTypesFormat;
  /** Credits service class and balance accessors. */
  credits: SnapshotCreditsFormat;
}

/** Native names that read the ingredients attached to the prompt box, pick a project asset, and write the prompt text. */
export interface PromptItemsFormat {
  /** Field on the project page with the prompt store. */
  store: string;
  /** Field on the prompt store with the signals of the attached items. */
  group: string;
  /** Field on an attached item with its frame slot, `FIRST_FRAME` or `LAST_FRAME`. */
  slot: string;
  /** Field on an attached item with its validation state. */
  state: string;
  /** Signal of `flow-add-menu-popover-content` with the project assets that the menu lists. */
  pool: string;
  /** Method of `flow-add-menu-popover-content` that attaches a project asset. */
  pick: string;
  /** Method of the ProseMirror editor view that applies a transaction to the prompt text. */
  viewDispatch: string;
}

/** Verified operations and store format of one build. */
export interface FrontendBuild {
  /** Layout for the project store. */
  projectStore: ProjectStoreFormat;
  /** Snapshot field descriptors for verified store reads. */
  snapshot: SnapshotFormat;
  /** Native fields used to confirm a character voice assignment. */
  voiceConfirmation: VoiceConfirmationFormat;
  /** Native fields of the character preview panel and controls. */
  characterPreview: CharacterPreviewFormat;
  /** Native fields of the character voice form. */
  characterVoice: CharacterVoiceFormat;
  /** Native fields for character creation and store lifecycle checks. */
  characterCreate: CharacterCreateFormat;
  /** Native fields of editable project titles. */
  projectTitle: ProjectTitleFormat;
  /** Native names of the ingredients in the prompt box. */
  promptItems: PromptItemsFormat;
  /** Request formats of the managed operations. */
  operations: FrontendFormats;
  /** Browser exports of the Agent mode store. Builds without Agent modes omit it. */
  agentMode?: AgentModeFormat;
  /** Native names for the style packs of the account. Builds without style packs omit it. */
  stylePacks?: StylePackFormat;
}

/** Native names that build a style pack reference and change the prompt box items. */
export interface StylePackFormat {
  /** Export that builds a reference from `{ [id]: string, handle, displayName }`. */
  reference: string;
  /** Field of a reference with the style pack ID. */
  id: string;
  /** Method of the prompt store that adds one item: `({ [item]: reference, source })`. */
  add: string;
  /** Method of the prompt store that removes one item: `({ id })`. */
  remove: string;
  /** Field of the `add` argument with the reference. */
  item: string;
}

/**
 * Browser exports of the Agent mode store and the Deep thinking quota.
 *
 * Flow keeps the mode of each Agent session in browser storage. The Agent transport reads it
 * when it sends a turn: `standard` (Gemini Hydrogen) or `max` (Deep thinking, Gemini Neon).
 */
export interface AgentModeFormat {
  /** Injection token of the mode store. */
  store: string;
  /** Function that sets the mode of one session: `(store, { sessionId, mode })`. */
  setSession: string;
  /** Function that sets the default mode and the mode of one session: `(store, { sessionId, mode })`. */
  setDefault: string;
  /** Function that gives the mode that a turn uses: `(store, sessionId)`. */
  effective: string;
  /** Injection token of the Deep thinking quota service. */
  quota: string;
  /** Signal on the quota service with the quota state. */
  quotaView: string;
  /** Signal on the quota service that is true when the quota is used up. */
  exhausted: string;
  /** Remaining percent in the quota state. */
  percent: string;
  /** Reset time in the quota state. */
  resetsAt: string;
}

/** Build label and verified formats of one build. Each `ts/frontend_<month><day>.ts` file exports one entry. */
export type FrontendBuildEntry = readonly [label: string, build: FrontendBuild];

/** Native methods of the character preview panel and look controls. */
export interface CharacterPreviewFormat {
  /** Lifecycle controller on the panel. */
  lifecycle: string;
  /** Destroyed flag on the lifecycle controller. */
  destroyed: string;
  /** Method that opens the native file picker for the active slot. */
  upload: string;
  /** Method that identifies the preview panel. */
  marker: string;
  /** Signal with the portrait media record. */
  portrait: string;
  /** Signal with the body media record. */
  body: string;
  /** Signal with the active slot image URL. */
  source: string;
  /** Signal that reports whether the preview is busy. */
  busy: string;
  /** Footer signal that reports whether look generation is busy. */
  footerBusy: string;
  /** Popover method that lists project assets in the add menu. */
  pickerAssets: string;
  /** Popover method that selects a project asset in the add menu. */
  pickerSelect: string;
}

/** Native signals and outputs of the character voice form. */
export interface CharacterVoiceFormat {
  /** Lifecycle controller on the form component. */
  lifecycle: string;
  /** Destroyed flag on the lifecycle controller. */
  destroyed: string;
  /** Signal with the loaded voice map. */
  voiceMap: string;
  /** Signal with the selected voice ID. */
  selectedVoice: string;
  /** Signal with the selected raw voice entry. */
  selectedRecord: string;
  /** Output emitter that commits a voice change. */
  changeEmitter: string;
  /** Signal that reports whether the form is busy, when the build has one. */
  busy?: string;
  /** True when the build keeps the form voice map empty while idle. */
  emptyMap: boolean;
}

/** Field names for character creation and store lifecycle checks. */
export interface CharacterCreateFormat {
  /** Lifecycle controller on the bound store service. */
  lifecycle: string;
  /** Destroyed flag on the lifecycle controller. */
  destroyed: string;
  /** Entity kind fields set to `1` in a `create_entity` request. */
  entityKinds: readonly string[];
  /** Collection fields set to `undefined` in a `create_entity` request. */
  collections: readonly string[];
  /** Completion callback fields in a `create_entity` request. */
  completions: readonly string[];
  /** Created tile fields in a `create_entity` response. */
  created: readonly string[];
}

/** Native fields of `flow-editable-text` used to commit a project title. */
export interface ProjectTitleFormat {
  /** Output emitter that commits the edited title text. */
  saveEmitter: string;
  /** Signal that sets the component back to viewing mode. */
  stateSignal: string;
}

/** Character editor and query fields used to read the saved voice. */
export interface VoiceConfirmationFormat {
  /** Exported character editor class. */
  editor: string;
  /** Query that loads the character entity. */
  entityQuery: string;
  /** Editor method that reads the voice ID from that entity. */
  savedVoice: string;
  /** Form method that reads the locally selected voice ID. */
  selectedVoice: string;
  /** Event that reports the saved voice media and workflow IDs. */
  previewSaved: string;
  /** Signal with the voice that the picker will add to the character. */
  pickerSelection: string;
}

/** Request formats by exact build label, in release order. Each build has one file with one entry. */
const VERIFIED_BUILDS: ReadonlyMap<string, FrontendBuild> = new Map<string, FrontendBuild>([
  DECEMBER_08_BUILD,
  DECEMBER_10_BUILD,
  DECEMBER_10_P4_BUILD,
  DECEMBER_13_BUILD,
  DECEMBER_14_BUILD,
  DECEMBER_15_BUILD,
]);

/** Returns the exact label published by the active page. */
export function readBuildLabel(): string | null {
  const label = window.WIZ_global_data?.cfb2h;
  return typeof label === "string" ? label.trim() || null : null;
}

/** Returns the verified formats for an exact build label. */
export function frontendBuild(label: string | null): FrontendBuild | undefined {
  return label === null ? undefined : VERIFIED_BUILDS.get(label);
}

/**
 * Returns true when the active page runs a build in `VERIFIED_BUILDS`.
 *
 * An operation that changes data through page controls calls this in the page that it changes.
 * A page load after the check of the host can give a different build.
 */
export function onVerifiedBuild(): boolean {
  return frontendBuild(readBuildLabel()) !== undefined;
}

/** Returns the verified project store layout of the active build, or undefined. */
export function activeProjectStoreFormat(): ProjectStoreFormat | undefined {
  return frontendBuild(readBuildLabel())?.projectStore;
}

/** Adds the native fields used by the verified project store mutator. */
export function withMutationAliases(payload: Record<string, unknown>): Record<string, unknown> {
  const build = frontendBuild(readBuildLabel());
  const format = build?.projectStore.mutations;
  if (payload.type === "single_tile" && payload.Ve && typeof payload.Ve === "object") {
    const change = payload.Ve as Record<string, unknown>;
    if (format) {
      const native = change.type === "set_video_trim_seconds" ? {
        ...change, [format.trimStart]: change.Cg, [format.trimEnd]: change.Rf,
      } : change;
      return { ...payload, [format.tileId]: payload.Xc ?? payload.Uc, [format.tileChange]: native };
    }
    const collectionWrite = build?.operations.collection_write;
    if (collectionWrite) {
      return {
        ...payload,
        [collectionWrite.tileId]: payload.Xc ?? payload.Uc,
        [collectionWrite.tileChange]: change,
      };
    }
    return payload;
  }
  if (format && payload.type === "create_scene") {
    return { ...payload, [format.sceneWorkflows]: payload.rg, [format.sceneCollection]: payload.Fc };
  }
  if (format && payload.type === "add_workflows_to_scene") {
    return { ...payload, [format.sceneId]: payload.Lc, [format.sceneWorkflows]: payload.rg };
  }
  return payload;
}

/**
 * Returns the formats of the active build.
 *
 * Throws `unsupported_front_end` when the build is not in `VERIFIED_BUILDS`. The names of a
 * different build are not known, so an operation must stop and must not use other names.
 */
function requireBuild(): FrontendBuild {
  const build = frontendBuild(readBuildLabel());
  if (!build) throw new Error("unsupported_front_end");
  return build;
}

/** Returns the character preview field mapping for the active build. Throws on a build that is not verified. */
export function characterPreviewFormat(): CharacterPreviewFormat {
  return requireBuild().characterPreview;
}

/** Returns the character voice form mapping for the active build. Throws on a build that is not verified. */
export function characterVoiceFormat(): CharacterVoiceFormat {
  return requireBuild().characterVoice;
}

/** Returns the character creation and store lifecycle mapping for the active build. Throws on a build that is not verified. */
export function characterCreateFormat(): CharacterCreateFormat {
  return requireBuild().characterCreate;
}

/** Returns the editable project title mapping for the active build. Throws on a build that is not verified. */
export function projectTitleFormat(): ProjectTitleFormat {
  return requireBuild().projectTitle;
}

/** Returns the prompt ingredient names of the active build, or undefined on a build that is not verified. */
export function promptItemsFormat(): PromptItemsFormat | undefined {
  return frontendBuild(readBuildLabel())?.promptItems;
}

/** Returns the uploaded-media flag and source symbol names of the active build, or null on a build that is not verified. */
export function uploadMediaFields(): { uploaded: string; uploadSource: string } | null {
  const media = snapshotFormat()?.media;
  return media ? { uploaded: media.uploaded, uploadSource: media.uploadSource } : null;
}

/** Returns the Agent mode exports of the active build, or undefined when the build has no Agent modes. */
export function agentModeFormat(): AgentModeFormat | undefined {
  return frontendBuild(readBuildLabel())?.agentMode;
}

/** Returns the verified snapshot field descriptors for the active build. */
export function snapshotFormat(): SnapshotFormat | undefined {
  return frontendBuild(readBuildLabel())?.snapshot;
}
