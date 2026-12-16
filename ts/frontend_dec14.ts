// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

// Names of Flow front end build 20261214.08_p0.

import type {
  AgentAttachmentFormat,
  AgentChatFormat,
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

/** Project store format of build 20261214.08_p0. */
const STORE: ProjectStoreFormat = {
  storeClass: "iN",
  lifecycle: "wa",
  destroyed: "Pa",
  projectId: "projectId",
  tilesService: "la",
  queryClient: "kb",
  dispatcher: "TN",
  rows: "nb",
  tileQuery: "Wa",
  mutator: "wh",
  componentSlots: ["ha", "la", "ka", "na", "Xa"],
  lContextView: "Os",
  scene: { clips: "Tc", history: "Rg" },
  mutations: {
    tileId: "Ic", tileChange: "Yg", sceneWorkflows: "lf", sceneCollection: "Bc",
    sceneCreated: "Gzb", sceneId: "wc", trimStart: "yh", trimEnd: "rh",
  },
};

/** Snapshot format of build 20261214.08_p0. */
const SNAPSHOT: SnapshotFormat = {
  tile: { trashed: "Bb", parentCollection: "Bc" },
  trim: { mediaStart: "Wc", mediaEnd: "Xc", clipStart: "lk", clipEnd: "Zj", clipDuration: "Ec" },
  media: {
    container: "yc",
    url: "Cc",
    status: "od",
    error: "Qf",
    dimensions: "Jc",
    duration: "xh",
    date: "oc",
    uploaded: "Is",
    uploadSource: "iJ",
  },
  character: {
    entity: "Pc",
    looks: "Qg",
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
  credits: { service: "Vu", total: "lx", query: "query", balanceMethod: "F2" },
};

/** Collection write fields of build 20261214.08_p0. */
const COLLECTION: CollectionWriteFormat = {
  tileId: "Ic", tileChange: "Yg", moveTarget: "Yj", moveTiles: "nb", deleteCollections: "xu",
};

/** Asset trash fields of build 20261214.08_p0. */
const TRASH: AssetTrashFormat = {
  entries: "vy", tile: "Ea", trashed: "Bb", date: "kc", destination: "Oo", sceneWorkflows: "lf",
};

/** Character personality fields of build 20261214.08_p0. */
const BIO: CharacterBioFormat = { tileId: "Ic", tileChange: "Yg", notes: "XD" };

/** Character creation fields of build 20261214.08_p0. */
const CREATE: CharacterCreateFormat = {
  lifecycle: "wa", destroyed: "Pa", entityKinds: ["YC"],
  collections: ["hb"], completions: ["df"], created: ["sU"],
};

/** Character preview panel fields of build 20261214.08_p0. */
const PREVIEW: CharacterPreviewFormat = {
  lifecycle: "wa", destroyed: "Pa", upload: "h8", marker: "mta", portrait: "la", body: "ma",
  source: "lVa", busy: "dI", footerBusy: "Ni", pickerAssets: "ka", pickerSelect: "Hsa",
};

/** Character voice form fields of build 20261214.08_p0. */
const VOICE: CharacterVoiceFormat = {
  lifecycle: "wa", destroyed: "Pa", voiceMap: "Fca", selectedVoice: "Dha",
  selectedRecord: "WPa", changeEmitter: "Bja", emptyMap: false,
};

/** Custom voice save confirmation fields of build 20261214.08_p0. */
const VOICE_CONFIRMATION: VoiceConfirmationFormat = {
  editor: "nv", entityQuery: "ma", savedVoice: "bTb", selectedVoice: "Dha",
  previewSaved: "TW", pickerSelection: "dr",
};

/** Agent chat format of build 20261214.08_p0. */
const AGENT: AgentChatFormat = {
  page: "rv",
  transport: "ua",
  injector: "Za",
  composer: "f1",
  canSend: "Db",
  permissions: "c1",
  questions: "g1",
  project: "projectId",
  lifecycle: "wa",
  destroyed: "Pa",
  exports: {
    allocate: "IH",
    init: "pwc",
    sessionList: "nwc",
    // Build 20261214.08_p0 reads a session with the transport method in `wire.sessionMethod`.
    readSession: "VH",
    resume: "Gwc",
    rows: "LR",
    metadata: "NR",
    string: "n",
    turnType: "aS",
    turns: "Wq",
    decode: "SR",
    hydrate: "iuc",
    reply: "zud",
    permission: "IAd",
    plan: "yAd",
    newEnvelope: "L0",
    setContent: "K0",
    mutable: "Gr",
    finish: "Ir",
    newContent: "BH",
    setParts: "AH",
    newPart: "yH",
    setText: "xH",
    errors: "wD",
    legacyDecision: "HAd",
    clearLegacyRequest: "Htc",
    oneOf: "Ur",
    toolEventType: "QR",
    toolEventGroup: "CR",
    toolResultType: "DR",
    resultItems: "BR",
    structFields: "EL",
    valueString: "AR",
  },
  wire: {
    methods: {
      stop: "sA",
      busy: "na",
      deleteSession: "XP",
      renameSession: "Vga",
      clearSession: "XP",
      permissions: "Ga",
      answer: "hI",
    },
    send: { Fb: "Cb", ua: "projectId", Oe: "userMessage", Gn: "Tp", hi: "Af", Aq: "Vq" },
    hydrate: { BF: "UN", hka: "OEa", xe: "qe" },
    resume: { Fb: "Cb", ua: "projectId", BF: "UN", TM: "fw" },
    formatTurn: { XJ: "Xr", yc: "vc" },
    permissionRequest: { Ig: "qg" },
    planRequest: { Fb: "Cb", ua: "projectId", VE: "wD", hi: "Af" },
    planChoice: { aja: "m2" },
    questionRequest: { Ig: "qg", Qj: "Bl", hi: "Af" },
    answer: { fk: "An", VN: "jZ", HY: "Jba" },
    session: { Vh: "Tf", xe: "qe" },
    turn: { Yu: "By", Tf: "Pe" },
    stream: { Oh: "eg", Bx: "ui" },
    user: { Gh: "yj", Uy: "_" },
    character: { Nc: "nc" },
    reply: { Oh: "eg", ci: "Lj", jna: "jIa" },
    permissionCard: { Vz: "jE", Ls: "Hs" },
    permissionSummary: { qsa: "gPa", joa: "LJa", loa: "NJa" },
    questionCard: { Qm: "Np", Qj: "Bl", Ls: "Hs" },
    question: { fk: "An", dt: "Ro", cj: "Sk" },
    option: { zq: "Rm", recommended: "mqa" },
    planBlock: "xz",
    plan: { XDa: "FZa", FOa: "ENa" },
    errors: { IC: "GE" },
    sessionMethod: "RI",
    decodeTurnObject: true,
  },
};

/** Agent settings format of build 20261214.08_p0. This build does not export three values, so `local` describes them. */
const AGENT_SETTINGS: AgentSettingsFormat = {
  queryClient: "kb",
  requestClient: "ka",
  exports: {
    projectService: "BJ", projectKey: "zJ", modelService: "RI", modelKey: "-",
    fetchModels: "-", serviceTier: "Vu", locale: "qj", modelOptions: "NN",
    defaultModel: "MN", selectModel: "Ibc", aspectLabels: "ED", videoAspects: "Ebc",
    imageAspect: "hdc", videoAspect: "idc", request: "Mz", settings: "uz",
    mask: "Lr", card: "BL", rpc: "My", updateMethod: "-", finish: "ic",
    message: "Gm", maskPaths: "Jr", string: "Bw", strings: "Dw", enumValue: "Fu",
    integer: "yw", boolean: "Wt", setCards: "Snc", setMemoryEnabled: "Rnc",
  },
  local: {
    modelKey: ["MODEL_CONFIG"],
    fetchModels: "Nv",
    updateMethod: {
      values: { ob: "Kcr7Ub", tb: false },
      exports: { ub: "Nz", yb: "Mz" },
      marker: "Gy",
    },
  },
  wire: {
    metadata: "jq", encode: "Hb",
    methods: {
      NL: "yQ", PH: "iM", QH: "HQ", rR: "K2", sR: "bW", Pg: "fi", bz: "JF",
      QY: "Vba", ZY: "Q2", YN: "nZ", cO: "sZ", ML: "UV", Ww: "Ov", xl: "Jm",
      Vl: "Co", mB: "OI", KH: "zQ", MH: "DQ",
    },
    groups: "jg", imageModels: "Ht", videoModels: "fo", tierDefaults: "gu",
    families: "FA", usages: "Uo", modelId: "Cf", preferredModel: "Rta",
  },
};

/** Agent attachment and upload format of build 20261214.08_p0. */
const ATTACHMENTS: AgentAttachmentFormat = {
  store: "Xa",
  tiles: "ka",
  tileQuery: "Wa",
  dispatcher: "If",
  injector: "Za",
  consent: "PP",
  exports: {
    reference: "wO", message: "Aqd", text: "gI", id: "IH", validateFiles: "NP",
    isVideo: "FP", mimeType: "jhc", imageSize: "LP", videoInfo: "phc", confirmUpload: "QP",
  },
  fields: {
    character: "nc", text: "Qc", references: "jc", accepted: "wH", errors: "Ku",
    duration: "tx", workflow: "Eg", media: "oj", file: "rq", date: "oc",
    dimensions: "Jc", completion: "Vp", project: "projectId",
  },
};

/** Project page class and lifecycle names of build 20261214.08_p0. */
const PAGE: ProjectUploadFormat["page"] = {
  page: "rv",
  lifecycle: "wa",
  destroyed: "Pa",
  project: "projectId",
};

/** Prompt ingredient names of build 20261214.08_p0. */
const PROMPT_ITEMS: PromptItemsFormat = {
  store: "La", group: "jc", slot: "te", state: "Iq", pool: "ka", pick: "Tua", viewDispatch: "de",
};

/** Verified formats of build 20261214.08_p0. */
export const DECEMBER_14_BUILD: FrontendBuildEntry = ["boq_labs-ai-sandbox-frontend_20261214.08_p0", {
  projectStore: STORE,
  snapshot: SNAPSHOT,
  voiceConfirmation: VOICE_CONFIRMATION,
  characterPreview: PREVIEW,
  characterVoice: VOICE,
  characterCreate: CREATE,
  promptItems: PROMPT_ITEMS,
  projectTitle: { saveEmitter: "hib", stateSignal: "state" },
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
