// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

// Names of Flow front end build 20261215.16_p0.

import type {
  AgentAttachmentFormat,
  AgentChatFormat,
  AgentModeFormat,
  AgentSettingsFormat,
  AssetTrashFormat,
  CharacterBioFormat,
  CharacterCreateFormat,
  CharacterPreviewFormat,
  CharacterVoiceFormat,
  CollectionWriteFormat,
  FrontendBuildEntry,
  ProjectStoreFormat,
  PromptItemsFormat,
  ProjectUploadFormat,
  SnapshotFormat,
  VoiceConfirmationFormat,
} from "./frontend_builds";

/** Project store format of build 20261215.16_p0. */
const STORE: ProjectStoreFormat = {
  storeClass: "aN",
  lifecycle: "wa",
  destroyed: "Oa",
  projectId: "projectId",
  tilesService: "la",
  queryClient: "lb",
  dispatcher: "sO",
  rows: "nb",
  tileQuery: "Wa",
  mutator: "xh",
  componentSlots: ["ha", "la", "ka", "na", "Xa"],
  lContextView: "Ys",
  scene: { clips: "Tc", history: "Tg" },
  mutations: {
    tileId: "rc", tileChange: "Yg", sceneWorkflows: "nf", sceneCollection: "Cc",
    sceneCreated: "eBb", sceneId: "xc", trimStart: "Ah", trimEnd: "rh",
  },
};

/** Snapshot format of build 20261215.16_p0. */
const SNAPSHOT: SnapshotFormat = {
  tile: { trashed: "Cb", parentCollection: "Cc" },
  trim: { mediaStart: "Wc", mediaEnd: "Xc", clipStart: "qk", clipEnd: "ek", clipDuration: "Fc" },
  media: {
    container: "Bc",
    url: "Ec",
    status: "od",
    error: "Uf",
    dimensions: "Jc",
    duration: "yh",
    date: "oc",
    uploaded: "Ss",
    uploadSource: "Ls",
  },
  character: {
    entity: "Qc",
    looks: "Rg",
    previewMediaId: "Ud",
    entityInfoField: 4,
    characterInfoField: 3,
    audioReferencesField: 2,
    presetVoiceField: 2,
    customVoiceField: 1,
    notesField: 3,
  },
  tileTypes: {
    collection: "COLLECTION",
    assets: ["IMAGE", "VIDEO", "SCENE", "CHARACTER"],
    ignored: ["TEXT_TILE", "CUSTOM"],
  },
  credits: { service: "Lu", total: "zx", query: "query", balanceMethod: "q3" },
};

/** Collection write fields of build 20261215.16_p0. */
const COLLECTION: CollectionWriteFormat = {
  tileId: "rc", tileChange: "Yg", moveTarget: "dk", moveTiles: "nb", deleteCollections: "Fu",
};

/** Asset trash fields of build 20261215.16_p0. */
const TRASH: AssetTrashFormat = {
  entries: "Iy", tile: "Ea", trashed: "Cb", date: "kc", destination: "Wo", sceneWorkflows: "nf",
};

/** Character personality fields of build 20261215.16_p0. */
const BIO: CharacterBioFormat = { tileId: "rc", tileChange: "Yg", notes: "oE" };

/** Character creation fields of build 20261215.16_p0. */
const CREATE: CharacterCreateFormat = {
  lifecycle: "wa", destroyed: "Oa", entityKinds: ["qD"],
  collections: ["hb"], completions: ["hf"], created: ["VU"],
};

/** Character preview panel fields of build 20261215.16_p0. */
const PREVIEW: CharacterPreviewFormat = {
  lifecycle: "wa", destroyed: "Oa", upload: "N8", marker: "aua", portrait: "la", body: "ma",
  source: "tWa", busy: "rI", footerBusy: "Pi", pickerAssets: "ka", pickerSelect: "uta",
};

/** Character voice form fields of build 20261215.16_p0. */
const VOICE: CharacterVoiceFormat = {
  lifecycle: "wa", destroyed: "Oa", voiceMap: "nda", selectedVoice: "kia",
  selectedRecord: "dRa", changeEmitter: "jka", emptyMap: false,
};

/** Custom voice save confirmation fields of build 20261215.16_p0. */
const VOICE_CONFIRMATION: VoiceConfirmationFormat = {
  editor: "dv", entityQuery: "ma", savedVoice: "FUb", selectedVoice: "kia",
  previewSaved: "zX", pickerSelection: "Gq",
};

/** Agent chat format of build 20261215.16_p0. */
const AGENT: AgentChatFormat = {
  page: "hv",
  transport: "ua",
  injector: "kb",
  composer: "a1",
  canSend: "Eb",
  permissions: "Y0",
  questions: "b1",
  project: "projectId",
  lifecycle: "wa",
  destroyed: "Oa",
  exports: {
    allocate: "zH",
    init: "Qwc",
    sessionList: "Owc",
    // Build 20261215.16_p0 reads a session with the transport method in `wire.sessionMethod`.
    readSession: "NH",
    resume: "gxc",
    rows: "CR",
    metadata: "ER",
    string: "n",
    turnType: "RR",
    turns: "Fq",
    decode: "JR",
    hydrate: "Huc",
    reply: "lud",
    permission: "Zyd",
    plan: "Xyd",
    newEnvelope: "M0",
    setContent: "L0",
    mutable: "qr",
    finish: "sr",
    newContent: "sH",
    setParts: "rH",
    newPart: "pH",
    setText: "oH",
    errors: "lD",
    legacyDecision: "Yyd",
    clearLegacyRequest: "fuc",
    oneOf: "Er",
    toolEventType: "HR",
    toolEventGroup: "qR",
    toolResultType: "rR",
    resultItems: "pR",
    structFields: "vL",
    valueString: "oR",
  },
  wire: {
    methods: {
      stop: "GA",
      busy: "na",
      deleteSession: "xQ",
      renameSession: "Cha",
      clearSession: "xQ",
      permissions: "Ga",
      answer: "xI",
    },
    send: { Fb: "Bb", ua: "projectId", Oe: "userMessage", Gn: "eq", hi: "We", Aq: "Vp" },
    hydrate: { BF: "tO", hka: "EFa", xe: "oe" },
    resume: { Fb: "Bb", ua: "projectId", BF: "tO", TM: "sw" },
    formatTurn: { XJ: "wr", yc: "wc" },
    permissionRequest: { Ig: "Ff" },
    planRequest: { Fb: "Bb", ua: "projectId", VE: "LD", hi: "We" },
    planChoice: { aja: "X2" },
    questionRequest: { Ig: "Ff", Qj: "Kl", hi: "We" },
    answer: { fk: "Hk", VN: "PZ", HY: "oca" },
    session: { Vh: "Mf", xe: "oe" },
    turn: { Yu: "Py", Tf: "Qe" },
    stream: { Oh: "hg", Bx: "ui" },
    // The chat view model of this build keeps character (entity) references in `gz`.
    // Style pack references are in `ME`. Each reference keeps the style pack ID in `zm`.
    user: { Gh: "Bj", Uy: "gz", stylePacks: "ME" },
    character: { Nc: "nc" },
    stylePack: { id: "zm" },
    reply: { Oh: "hg", ci: "Pj", jna: "cJa" },
    permissionCard: { Vz: "CE", Ls: "Rs" },
    permissionSummary: { qsa: "nQa", joa: "GKa", loa: "IKa" },
    questionCard: { Qm: "Zo", Qj: "Kl", Ls: "Rs" },
    question: { fk: "Hk", dt: "Ym", cj: "Xk" },
    option: { zq: "Ek", recommended: "Zqa" },
    planBlock: "Mz",
    // The plan card of this build has no ID field, so the tool uses the action ID `plan`.
    plan: { FOa: "JOa" },
    errors: { IC: "YE" },
    sessionMethod: "hJ",
    decodeTurnObject: true,
  },
};

/** Agent settings format of build 20261215.16_p0. This build does not export three values, so `local` describes them. */
const AGENT_SETTINGS: AgentSettingsFormat = {
  queryClient: "lb",
  requestClient: "ka",
  exports: {
    projectService: "rJ", projectKey: "pJ", modelService: "II", modelKey: "-",
    fetchModels: "-", serviceTier: "Lu", locale: "vj", modelOptions: "FN",
    defaultModel: "EN", selectModel: "ecc", aspectLabels: "tD", videoAspects: "acc",
    imageAspect: "Edc", videoAspect: "Fdc", request: "Bz", settings: "jz",
    mask: "vr", card: "sL", rpc: "By", updateMethod: "-", finish: "hc",
    message: "um", maskPaths: "tr", string: "qw", strings: "sw", enumValue: "uu",
    integer: "nw", boolean: "Lt", setCards: "noc", setMemoryEnabled: "moc",
  },
  local: {
    modelKey: ["MODEL_CONFIG"],
    fetchModels: "Zv",
    updateMethod: {
      values: { rb: "Kcr7Ub", ub: false },
      exports: { wb: "Cz", Ab: "Bz" },
      marker: "vy",
    },
  },
  wire: {
    metadata: "rq", encode: "Hb",
    methods: {
      NL: "UQ", PH: "AM", QH: "eR", rR: "v3", sR: "HW", Pg: "fi", bz: "bG",
      QY: "Cca", ZY: "B3", YN: "TZ", cO: "YZ", ML: "AW", Ww: "bw", xl: "Om",
      Vl: "Lo", mB: "fJ", KH: "VQ", MH: "ZQ",
    },
    groups: "lg", imageModels: "Qt", videoModels: "ro", tierDefaults: "nu",
    families: "SA", usages: "fp", modelId: "Cf", preferredModel: "Fua",
  },
};

/** Agent attachment and upload format of build 20261215.16_p0. */
const ATTACHMENTS: AgentAttachmentFormat = {
  store: "Xa",
  tiles: "ka",
  tileQuery: "Wa",
  dispatcher: "Lf",
  injector: "kb",
  consent: "CP",
  exports: {
    reference: "mO", message: "Qrd", text: "cI", id: "zH", validateFiles: "AP",
    isVideo: "rP", mimeType: "Fhc", imageSize: "yP", videoInfo: "Khc", confirmUpload: "DP",
  },
  fields: {
    character: "nc", text: "Oc", references: "Zb", accepted: "JH", errors: "Ru",
    duration: "Ex", workflow: "Fg", media: "vj", file: "zq", date: "oc",
    dimensions: "Jc", completion: "fq", project: "projectId",
  },
};

/** Project page class and lifecycle names of build 20261215.16_p0. */
const PAGE: ProjectUploadFormat["page"] = {
  page: "hv",
  lifecycle: "wa",
  destroyed: "Oa",
  project: "projectId",
};

/** Prompt ingredient names of build 20261215.16_p0. */
const PROMPT_ITEMS: PromptItemsFormat = {
  store: "Ha", group: "Zb", slot: "te", state: "Sq", pool: "ka", pick: "Jva", viewDispatch: "de",
};

/** Agent mode store and Deep thinking quota names of build 20261215.16_p0. */
const AGENT_MODE: AgentModeFormat = {
  store: "vN", setSession: "kbc", setDefault: "uN", effective: "jbc",
  quota: "tN", quotaView: "ha", exhausted: "hN", percent: "BWb", resetsAt: "Ffb",
};

/** Verified formats of build 20261215.16_p0. */
export const DECEMBER_15_BUILD: FrontendBuildEntry = ["boq_labs-ai-sandbox-frontend_20261215.16_p0", {
  projectStore: STORE,
  snapshot: SNAPSHOT,
  voiceConfirmation: VOICE_CONFIRMATION,
  characterPreview: PREVIEW,
  characterVoice: VOICE,
  characterCreate: CREATE,
  promptItems: PROMPT_ITEMS,
  agentMode: AGENT_MODE,
  stylePacks: { reference: "Shc", id: "zm", add: "Dh", remove: "Dw", item: "Ic" },
  projectTitle: { saveEmitter: "Ajb", stateSignal: "state" },
  operations: {
    collection_write: COLLECTION,
    asset_trash_store: TRASH,
    character_bio: BIO,
    agent_chat: AGENT,
    agent_attachments: ATTACHMENTS,
    project_upload: { page: PAGE, media: ATTACHMENTS },
    agent_settings: AGENT_SETTINGS,
  },
}];
