// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

// Browser runtime bundle entrypoint registering window.__flowMcp once per document.

import { assetOps } from "./asset_ops";
import { trashAssetOp } from "./asset_trash";
import {
  agentAllocate,
  agentBound,
  agentBusy,
  agentOp,
  agentPrototype,
  agentStatus,
  bindAgent,
} from "./agent_chat";
import { bindAngularViews } from "./angular";
import { attachIngredients } from "./attach_ingredients";
import { characterBioOp } from "./character_bio";
import { characterExtraOp } from "./character_extra";
import { characterMediaOp } from "./character_media";
import { characterOp } from "./character_ops";
import { characterVoiceOp } from "./character_voices";
import { checkAuth } from "./check_auth";
import { collectionOps } from "./collection_ops";
import { bindProjectStore, projectStoreStatus } from "./project_store";
import { discoverStore } from "./discover_store";
import { beginMediaRead, closeMediaRead, readMediaChunk } from "./fetch_media";
import { readBuildLabel } from "./frontend_builds";
import { probeBuild, probeStore } from "./frontend_compatibility";
import { openEditAsset } from "./open_edit_asset";
import { uploadUiAction } from "./open_upload_trigger";
import { tileDomOp } from "./tile_dom";
import { locatePoint } from "./locate";
import { lookupMedia } from "./media_lookup";
import { generationNotices } from "./generation_notice";
import { listStylePacks } from "./style_packs";
import { projectNav } from "./project_nav";
import { projectUpload, stageMediaFiles } from "./project_upload";
import { projectsOp } from "./projects_ops";
import { readStoreSnapshot } from "./read_store_snapshot";
import { resolveVideoUrl } from "./resolve_video_url";
import { runtimeIdleState } from "./runtime_idle";
import { sceneOp } from "./scene_ops";
import { setupGeneration } from "./setup_generation";
import { submitGeneration } from "./submit_generation";
import { videoOp } from "./video_ops";

if (!window.__flowMcp) {
  window.__flowMcp = {
    checkAuth,
    buildLabel: readBuildLabel,
    probeBuild,
    probeStore,
    locatePoint,
    tileDomOp,
    discoverStore,
    readStoreSnapshot,
    projectNav,
    projectsOp,
    assetOps,
    trashAssetOp,
    stageMediaFiles,
    projectUpload,
    agentAllocate,
    agentBound,
    agentBusy,
    agentOp,
    agentPrototype,
    agentStatus,
    bindAgent,
    bindAngularViews,
    collectionOps,
    bindProjectStore,
    projectStoreStatus,
    beginMediaRead,
    readMediaChunk,
    closeMediaRead,
    runtimeIdleState,
    resolveVideoUrl,
    lookupMedia,
    generationNotices,
    listStylePacks,
    setupGeneration,
    attachIngredients,
    uploadUiAction,
    openEditAsset,
    submitGeneration,
    sceneOp,
    videoOp,
    characterOp,
    characterBioOp,
    characterVoiceOp,
    characterMediaOp,
    characterExtraOp,
  };
}
