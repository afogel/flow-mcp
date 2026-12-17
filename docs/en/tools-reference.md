# Tools Reference

This page documents CLI subcommands, flags, environment variables, MCP resources, response objects, and all MCP tools in `flow-mcp` (`v0.2.0`).

## CLI options

```text
flow-mcp [OPTIONS] <COMMAND>
```

`flow-mcp` has no default subcommand. If you start `flow-mcp` without a subcommand, it prints help and exits with status `2`.

### Subcommands

| Subcommand | Effect |
| :--- | :--- |
| `serve` | Serve the MCP tools and resources over standard input and output. With `--http`, serve them over Streamable HTTP. MCP clients use this subcommand. |
| `login [--timeout <SECS>] [--force] [--json]` | Open a visible Chrome window for Google Sign-In and wait until sign-in completes. `--timeout` sets the maximum wait in seconds (`180` default, `15..=3600`). `--force` clears the saved cookies and session first. |
| `status [--json]` | Show the sign-in status. If a saved session exists, this subcommand starts background Chrome. |
| `logout [--json]` | Delete `<home>/chrome-profile` and `<home>/cookies.json`. |
| `doctor [--json]` | Check the Chrome binary, `<home>` and file permissions, the instance lock, the live Google Flow front-end build, and the sign-in status. |

`login`, `status`, and `logout` use the same actions as `flow_login`. They write one `key: value` line for each result field. With `--json`, they write the `flow_login` result object. `doctor` writes one line for each check with the status `ok`, `warn`, `fail`, or `skip`.

The exit status is `0` when the subcommand runs to completion and no `doctor` check reports `fail`. A `warn` or `skip` result (for example when you are not signed in) still exits with status `0`. The exit status is `1` when any `doctor` check reports `fail` or when an error occurs, for example a sign-in timeout or a Chrome profile that another running `flow-mcp` uses. The exit status is `2` when a flag value is not valid.

### Check for front-end drift

Google Flow ships a new front-end build often, and each build renames the minified names that `flow-mcp` reads. Three checks find such a change. None of them starts a generation or spends credits.

| Check | Command | Sign-in | What it checks |
| :--- | :--- | :--- | :--- |
| Build formats | `cargo xtask contracts` | Not necessary, offline | Each build in `VERIFIED_BUILDS` defines the seven managed operations and all required names. `cargo xtask check` and `cargo xtask ci` include this check. |
| `flow-build` | `flow-mcp doctor` | Not necessary | The build label of the live Google Flow page is in `VERIFIED_BUILDS`. On a pinned page, the result is `warn`. |
| Operation probe | `flow_status` with `{"probe": true}` on a project page | Necessary | `flow.frontend.operations` shows each of the seven operations and its `failed_checks` on the live page. |

The `Flow Contracts` workflow runs the build format check and `doctor` without sign-in every 6 hours. It writes the result table to the run summary. When a scheduled run fails, it opens or updates the issue `Google Flow front-end drift`. It closes the issue when a later run passes. To add a new build, follow `.claude/skills/flow-frontend-compat/SKILL.md`.

### Front-end pin

`flow-mcp` saves each verified Flow front-end build on your computer. When Google ships a build that is not verified, `flow-mcp` loads the newest saved build instead, and the tools continue to operate.

- **Save**: When a signed-in Flow page loads a verified build, `flow-mcp` downloads the base script and all lazy modules of that build from Google. It saves them with the page document in `<home>/frontend-snapshots/<build>/` (`0600` files on Unix). It removes the session values in `WIZ_global_data` from the saved page, and it keeps the three newest snapshots. The saved page still holds the account name and email address in the Google account bar.
- **Pin**: When a signed-in Flow page loads a build that is not verified, `flow-mcp` answers the page request and the script requests of that page from the newest saved build that is verified. The pinned page uses the session values and the cookies of the live page. Requests to the Flow backend go to Google as usual. The Chrome cache is off on a pinned page.
- **State**: The `frontend_pin` field of `flow_status` shows the state. On a pinned page, `flow.frontend.build` is the saved build, and `flow-mcp doctor` reports `flow-build` as `warn` with the two build labels.
- **Limits**: The pin needs a snapshot, so a new installation cannot pin a page before it loads one verified build. The pin does not change a signed-out page. If the Flow backend stops support for the saved front-end, the tools can fail. Then update `flow-mcp`.
- **Build that is not verified**: When the page runs a build that is not verified and the pin did not load a saved build, each operation that changes data fails with `unsupported_front_end` before it changes the page, and it uses no credits. This applies to the media, character, and video jobs, and to `flow_new_project`, `flow_projects` (`create`, `rename`, `delete`), `flow_assets` (`upload`), `flow_rename`, `flow_trash`, `flow_scenes` and `flow_collections` (each action but `list`), and `flow_video` (`trim`). `flow-mcp` does not use the names of a different build for these operations. The operations that read the content of a project also fail with `unsupported_front_end` on such a build, because the names of the project store are different in each build: `flow_projects` (`open`), `flow_assets` (`list`), and `flow_download`. `flow_status` and `flow_projects` (`list`) continue to operate. Update `flow-mcp` to get support for the new build.
- **Off switch**: Start `flow-mcp` with `--no-frontend-pin` (or `FLOW_MCP_NO_FRONTEND_PIN=1`) to use the live build always. Use this option when you verify a new build.

The snapshots hold scripts that Google owns. Do not publish them.

### HTTP transport

`flow-mcp serve --http <IP:PORT>` serves MCP over Streamable HTTP at `http://<IP:PORT>/mcp` instead of standard input and output. All HTTP clients share one Chrome process and one job queue.

| `serve` option | Environment variable | Effect |
| :--- | :--- | :--- |
| `--http <IP:PORT>` | `FLOW_MCP_HTTP` | Listen on this address, for example `127.0.0.1:8765` or `0.0.0.0:8765` |
| `--http-token <TOKEN>` | `FLOW_MCP_HTTP_TOKEN` | Require `Authorization: Bearer <TOKEN>` on each request |

- Without a token, `flow-mcp` listens only on a loopback address and accepts only a loopback `Host` header.
- To accept connections from other computers, set a token. With a token, `flow-mcp` accepts any address and any `Host` header. If the address is not a loopback address and you do not set a token, `flow-mcp` stops with an error.
- Set the token in `FLOW_MCP_HTTP_TOKEN` instead of on the command line, because other users of the computer can see command lines. Use a long random value.
- The server uses plain HTTP. Use it only on a network that you trust, such as a VPN, or put a TLS proxy in front of it.

### Global options

You can write these options before or after the subcommand. A flag has priority over its environment variable.

| Option | Environment variable | Effect | Default and bounds |
| :--- | :--- | :--- | :--- |
| `--home <PATH>` | `FLOW_MCP_HOME` | Set the root directory for `flow-mcp.db`, `downloads/`, `cookies.json`, `chrome-profile/`, and `frontend-snapshots/` | `~/.flow-mcp` |
| `--chrome <PATH>` | `FLOW_MCP_CHROME` | Set the Chrome or Chromium binary path | OS paths and Playwright cache |
| `--cdp-port <PORT>` | `FLOW_MCP_CDP_PORT` | Set a fixed local Chrome DevTools Protocol TCP port | Ephemeral port; `1..=65535` |
| `--pause <MIN[,MAX]>` | `FLOW_MCP_PAUSE` | Set the random pause in seconds between queued jobs. One value sets a fixed pause. `0` disables the pause. | `25,70`; `0..=86400`, `MIN` not greater than `MAX` |
| `--headless` | `FLOW_MCP_HEADLESS` | Run background Chrome with `--headless=new` instead of a visible window. Use it on a computer without a display. Google Flow can reject generations from headless Chrome as unusual activity. | Off: Chrome shows a window. Do not close or use that window while jobs run. |
| `--browser-idle-secs <SECS>` | `FLOW_MCP_BROWSER_IDLE_SECS` | Park owned Flow pages after a safe idle period. Set 0 to disable parking. | `120`; `0..=86400` |
| `--no-frontend-pin` | `FLOW_MCP_NO_FRONTEND_PIN` | Do not save verified Flow front-end builds, and do not pin pages to a saved build. Refer to [Front-end pin](#front-end-pin). | Off: the pin is active. |
| `-h`, `--help` | — | Print help and exit | — |
| `-V`, `--version` | — | Print the version and exit | — |

If a value is not valid, `flow-mcp` writes an error to standard error and stops before it starts Chrome.

### Upgrade from 0.3

- Add `serve` to the `"args"` of your MCP client configuration.
- Replace `FLOW_MCP_CHROME_CDP_PORT` with `FLOW_MCP_CDP_PORT`.
- Replace `FLOW_MCP_PAUSE_MIN_S` and `FLOW_MCP_PAUSE_MAX_S` with `FLOW_MCP_PAUSE` (for example `25,70`).

## MCP resources specification

- **`resources/list`**: Returns existing files in `<home>/downloads` (`100` entries per page, `cursor` integer offset string) with `flow://downloads/<id>` URIs, MIME types, and byte sizes.
- **`resources/templates/list`**: Exposes `flow://downloads/{id}` (SQLite row ID) and `flow://downloads/asset/{asset_id}` (latest download for a Flow asset ID).
- **`resources/read`**: Returns Base64 `blob` payloads and MIME type for files up to `64 MiB`. For larger files, it returns an invalid-params error pointing to `flow_downloads` `action="read_chunk"`.
- **`resource_link` blocks**: When the client negotiates MCP protocol `2025-06-18` or newer (or omits the version), `flow_download` adds a `resource_link` block alongside the JSON payload.

## Shared response objects

![JobQueue lifecycle and 45-second inline wait](../assets/en/job-queue-lifecycle.svg)

- **`JobView`** (`flow_generate`, `flow_edit`, `flow_video` extend, `flow_character`, `flow_character_edit`, `flow_wait`, `flow_cancel`, `flow_retry`):
  - Fields: `id` (`8`-char string), `status` (`"queued"`, `"running"`, `"done"`, `"failed"`, `"cancelled"`), `prompt`, `name?`, `mode?`, `model?`, `created_at?`, `started_at?`, `finished_at?` (Unix ms), `progress?`, `files?`, `created?`, `resources?`, `error?`, `retried_from?`.
- **`DownloadRecord`** (`flow_download`, `flow_downloads`):
  - Fields: `id`, `asset_id`, `project_id?`, `project_title?`, `name`, `kind`, `prompt?`, `source_url?`, `file_path`, `file_name`, `mime_type?`, `size_bytes`, `asset_created_at?`, `downloaded_at` (Unix ms), `exists` (bool), `resource_uri` (`flow://downloads/<id>`).

---

## 1. Session & project tools

### `flow_status`

Check Google Flow authentication state, active project, `JobQueue`, SQLite index count, and Chrome readiness.

A tool that waits for a slow operation returns `pending: true` and a `task_id` after 45 seconds, and the operation continues. `flow_status` shows the last 20 of these tasks in `background_tasks`: each entry has `task_id`, `tool`, `state` (`running`, `done`, or `failed`), and the `result` or the `error` of the tool. The list is in memory and is empty after a restart.

| Parameter | Type | Required | Description |
| :--- | :--- | :--- | :--- |
| `probe` | `boolean` | No | Set `true` to check the active Chrome page without navigation. Default `false`. |
| `local` | `boolean` | No | Set `true` to read lifecycle state without starting or probing Chrome. Default `false`. |

Returns `{ flow: FlowStatus, jobs: [...], jobs_omitted, downloads_count, home, db_path, downloads_dir, cookies_saved, profile_dir, ... }`. Does not open or create projects.

`jobs` is short: it gives the active jobs and the 10 newest finished jobs, newest first. Each job gives `id`, `status`, `prompt` and `error` (each cut to 160 characters), `name`, `mode`, `progress` (active jobs only), and `files`. `jobs_omitted` is the number of older finished jobs that the list does not show. Use `flow_wait` with a job ID for the full job.

On any Google Flow page, `flow.frontend` holds `build` (the Flow front-end build label, or `null`), `ok`, `checks`, and `operations`. Each check has `name`, `ok`, and `detail`, and the checks do not change the page or project. The `operations` field reports `agent_chat`, `agent_attachments`, `agent_settings`, `project_upload`, `collection_write`, `character_bio`, and `asset_trash_store`, each with `ok` and `failed_checks`. Outside `/project/<id>`, `flow.frontend` checks whether the active Flow build is verified for all seven operations. Inside `/project/<id>`, it also checks the runtime project store, media tile URLs, the attached prompt items, and Agent and upload exports and page services. Top-level `ok` is `true` only when the build is verified, all checks pass, and all seven operations report `ok: true`.

`frontend_pin` holds `enabled`. When the pin is enabled, it also holds `live_build` (the build label that Google served last, or `null`), `pinned_build` (the saved build that answers page requests now, or `null`), `snapshots` (the saved build labels, newest first), `capturing` (the build that `flow-mcp` saves now, or `null`), `last_error`, `skip_reason`, and `script_misses`. `skip_reason` tells why the newest page with a build that is not verified did not get a saved build: `no_build_label`, `signed_out`, or `no_snapshot`, each with a sentence. It is `null` when the live build is verified or the page is pinned. `script_misses` is the number of script requests on pinned pages that the snapshot did not hold. `frontend_snapshots_dir` is the snapshot directory. Refer to [Front-end pin](#front-end-pin).

With `local: true`, `flow_status` returns `runtime` lifecycle state and does not start Chrome or reset the idle clock. `runtime` includes `state`, `idle_enabled`, `idle_timeout_secs`, `idle_seconds`, `active_leases`, `blocked_reason`, `park_skip_reason`, `park_count`, `wake_count`, `last_wake_ms`, `profile_preserved`, and `chrome_pid`. Read [Runtime efficiency](runtime-efficiency.md).

### `flow_login`

Sign in through Chrome or manage Flow cookies.

| Parameter | Type | Required | Description |
| :--- | :--- | :--- | :--- |
| `action` | `string` | No | `"login"` (`"start"`, default), `"sync_cookies"` (`"import_cookies"`), `"save_cookies"`, `"status"`, or `"logout"` (`"reset_session"`, `"clear_cookies"`). |
| `wait` | `boolean` | No | For `"login"`, poll Chrome until sign-in finishes. Default `true`. |
| `timeout_secs` | `integer` | No | Maximum wait seconds when `wait=true`. Default `180`. |
| `force` | `boolean` | No | Delete saved cookies and profile before `LoginChrome` starts. Default `false`. |
| `cookies` | `object[]` | No | Cookie array for `"sync_cookies"`. If you omit this field, `flow-mcp` loads `<home>/cookies.json`. |

### `flow_new_project`

Open the Flow home page, create a project, and set a title if needed. Returns `created`, `clicked`, `project_id`, `title`, and `url`.

| Parameter | Type | Required | Description |
| :--- | :--- | :--- | :--- |
| `title` | `string` | No | Project title that `flow-mcp` applies after creation. |

### `flow_projects`

List, create, open, rename, or delete Google Flow projects.

`"list"` and `"delete"` use the Flow home page. Then the page opens again the project that was open before, unless that project is the deleted one. If the project does not open, the result has a `restore_error` field. `flow_projects` and `flow_new_project` fail while a media job or an Agent turn is active, because they move the page away from the project of that job.

| Parameter | Type | Required | Description |
| :--- | :--- | :--- | :--- |
| `action` | `string` | No | `"list"` (default), `"create"`, `"open"`, `"rename"`, or `"delete"`. |
| `id` | `string` | No | Target project ID for `"open"`, `"rename"`, or `"delete"`. |
| `title` | `string` | No | New title for `"create"` or `"rename"`, or case-insensitive title match for `"open"` or `"delete"`. If more than one project has the title, `"delete"` gives an `ambiguous_project` error. Use `id` then. |

---

## 2. Characters & voice tools

### `flow_voices`

Open the character voice picker in Google Flow, scroll the full voice list, and list all voices. Saved custom voices have `"custom": true`.

| Parameter | Type | Required | Description |
| :--- | :--- | :--- | :--- |
| `character` | `string` | No | Optional existing character ID or name to open the voice picker. |

### `flow_character`

Queue a character creation job on `JobQueue` and save metadata (`id`, `project_id`, `name`, `bio`, `voice`, `ref_asset_ids`) in SQLite. Returns a `JobView`.

| Parameter | Type | Required | Description |
| :--- | :--- | :--- | :--- |
| `name` | `string` | Yes | Character display name. |
| `description` | `string` | No | Visual look description. If you omit `bio`, `flow-mcp` uses this text as `bio`. |
| `bio` | `string` | No | Introduction or personality notes. |
| `voice` | `string` | No | Voice name (for example `"Kore"`, `"Charon"`, or a name from `flow_voices`). |
| `voice_sample` | `string` | No | Sample dialogue of a custom voice, 120 characters at most. Needs `voice` as the base voice. |
| `voice_performance` | `string` | No | Customize performance text of a custom voice (language, age, tone, pace). Needs `voice` as the base voice. |
| `voice_name` | `string` | No | Name of the custom voice to save. The default is the character name. |
| `asset_ids` | `string[]` | No | Existing project image asset IDs to attach as character looks. |
| `refs` | `string[]` | No | Local reference image file paths to upload as looks. |
| `prompt` | `string` | No | Prompt to generate a character look inside the editor. |

When you set `voice_sample` or `voice_performance`, `flow-mcp` selects the base `voice`, fills the Sample dialogue and Customize performance fields, saves a custom voice, and adds it to the character. Google Flow generates the voice preview first, so this step can take 30 to 60 seconds. If you give sample dialogue only, the tool uses a neutral instruction to read naturally in the selected voice.

### `flow_character_edit`

Queue an update job for `/character/<id>` and update SQLite character metadata. Returns a `JobView`.

| Parameter | Type | Required | Description |
| :--- | :--- | :--- | :--- |
| `name` | `string` | Yes | Existing character ID or name substring to match. More than one match gives an `ambiguous_asset` error. |
| `new_name` | `string` | No | Updated display name. |
| `bio` | `string` | No | Updated biography or notes. |
| `voice` | `string` | No | Updated voice name. |
| `voice_sample` | `string` | No | Sample dialogue of a custom voice, 120 characters at most. Needs `voice` as the base voice. |
| `voice_performance` | `string` | No | Customize performance text of a custom voice (language, age, tone, pace). Needs `voice` as the base voice. |
| `voice_name` | `string` | No | Name of the custom voice to save. The default is the character name. |
| `asset_ids` | `string[]` | No | Project image asset IDs to attach as looks. |
| `refs` | `string[]` | No | Local reference image paths to upload. |
| `prompt` | `string` | No | Edit or look generation prompt inside the character editor. |
| `replace_portrait` | `boolean` | No | Delete the current portrait before `asset_ids` attaches a new portrait. |

### `flow_characters`

List characters in the active project. Merges live Flow tiles with stored SQLite `bio`, `voice`, and `ref_asset_ids` fields. Takes no parameters.

Set `bio` to an empty string to clear the notes. To edit only the notes, open the project first. The tool writes and checks the notes through the project store.

### `flow_voice_preview`

Open the character editor, play the voice preview (or audition `voice` with sample and performance text without saving it), and save the audio as `<home>/downloads/voice-<character id>-<saved or voice name>-<epoch ms>.<ext>`. Returns `file`, `mime_type`, `bytes`, and the voice text that the character page shows.

| Parameter | Type | Required | Description |
| :--- | :--- | :--- | :--- |
| `character` | `string` | Yes | Character ID or name substring. |
| `voice` | `string` | No | Base voice to audition. With this parameter, `flow-mcp` generates a preview in the voice dialog and saves no voice. |
| `voice_sample` | `string` | No | Sample dialogue to audition with `voice`, 120 characters at most. |
| `voice_performance` | `string` | No | Customize performance text to audition with `voice`. |

---

## 3. Generation & editing tools

### `flow_generate`

Queue a Veo video or Imagen image generation job on `JobQueue`. Returns a `JobView`.

Before the submit, `flow-mcp` reads the settings panel. If the panel does not show a value that you gave for `mode`, `aspect`, `count`, `video_type`, `duration`, or `resolution`, or if it marks a different value as selected, the job fails with `setting_not_applied` and uses no credits. A parameter that you omit does not cause this error. If the page leaves the project while the job waits for its outputs, the job fails with `project_changed`. Flow continues the submitted job, so open the project and list its assets. Do not submit the job again.

| Parameter | Type | Required | Description |
| :--- | :--- | :--- | :--- |
| `prompt` | `string` | Yes | Text prompt that `flow-mcp` sends to Google Flow. |
| `mode` | `string` | No | `"video"` (default) or `"image"`. A different value gives an error. |
| `model` | `string` | No | Model name as Flow shows it, for example `"Nano Banana 3"`. Case, spaces, and hyphens do not matter, so `"nano-banana-3"` works. Omit it to keep the model of the project. If the name matches no option, the job fails with `model_not_found:<names>`. If it matches more than one option, the job fails with `model_ambiguous:<names>`. Use the full name then, for example `"Nano Banana 2.1"`. `flow_agent` `get_settings` lists the available models. |
| `aspect` | `string` | No | Aspect ratio, for example `"16:9"` (default), `"9:16"`, or `"1:1"`. A video accepts `"16:9"` and `"9:16"`. An image accepts each ratio that the Flow aspect ratio menu shows. |
| `count` | `integer` | No | Output batch count in `1..=4`. Default `2`. |
| `frames` | `string[]` | No | Local reference or keyframe image paths to upload before submission. |
| `asset_ids` | `string[]` | No | Existing project image asset IDs to attach as ingredients or frames. |
| `characters` | `string[]` | No | Character IDs or names to attach to the prompt controls. |
| `style_pack` | `string` | No | Name, handle, or ID of one account style pack (a preset look such as `"Golden hour"`). Only with `mode: "image"`: Flow accepts one style pack for each image prompt and none for video. The name must match exactly; case, spaces, and punctuation do not count. A job without `style_pack` removes a style pack that an earlier job left in the prompt box. `flow_retry` keeps it. |
| `video_type` | `string` | No | Video generation mode: `"frames"` or `"ingredients"`. |
| `duration` | `string` | No | Video duration setting (for example `"5s"` or `"8s"`). |
| `resolution` | `string` | No | Video resolution setting (for example `"720p"`, `"1080p"`, or `"4K"`). |
| `name` | `string` | No | Optional scene or asset label for the job. |
| `download` | `boolean` | No | Download generated assets into `<home>/downloads` on completion. Default `true`. |
| `character_role` | `string` | No | Key in SQLite `character_looks` that appends `", character {role}: {look}"` to `prompt`. |
| `character_look` | `string` | No | Saves look text under `character_role` in SQLite and appends it to `prompt`. |

If Flow shows a refusal or failure notice after the submission (for example, "This generation might violate our policies"), the job fails at once with `generation_refused` and the text of the notice. Flow charges no credits for a refused generation. Do not submit the same request again.

### `flow_agent`

Manage Flow Agent settings and chat in a Google Flow project. Each call requires `project_id`. Use `session_id` for an existing session. Flow saves a new session when it accepts the first message.

Use `asset_ids` with `create_session` or `send_message` to attach existing project images, videos, or characters. Supply asset IDs, primary media IDs, ready media IDs from edit history, or ready upsampled video IDs for images and videos. Supply the character ID from `flow_characters` for a character. You can mix all three types in one message. Use `files` with local image or video paths to upload and attach files in the same call. Trim local videos to 30 seconds or less. Video uploads wait until transcoding finishes. The tool can return `uploaded_asset_ids` after it saves files in the project. Turn results show the references in `user.attachment_media_ids` and `user.attachment_character_ids`. Use `style_packs` with names, handles, or IDs of account style packs to attach preset looks; turn results show them in `user.attachment_style_pack_ids`.

If an upload times out, the error shows the IDs of files that Flow has confirmed. Check the project for `file_in_progress` before you upload that file again. Flow does not send the message when attachment preparation times out.

| Action | Other required fields | Result |
| :--- | :--- | :--- |
| `get_settings` | | Project settings, memory cards, and available models |
| `update_settings` | `settings` | Settings read from Flow after the update and `confirmed: true` |
| `list_sessions` | | Session IDs, titles, and `can_send` for the project |
| `create_session` | `message` | Session ID and first turn |
| `rename_session` | `session_id`, `title` | Updated session title |
| `delete_session` | `session_id` | Confirmation of chat deletion. Generated project assets stay in the project. |
| `send_message` | `session_id`, `message` | New turn |
| `list_messages` | `session_id` | Recent turns in order. Use `limit` (1 to 100, default 20) and `before_turn` to get earlier turns. The result gives `next_before_turn` for the next page. |
| `get_turn` | `session_id`, `turn` | Latest state and response of the specified turn |
| `wait` | `session_id` | Waits for the turn (or the latest turn when `turn` is absent), then returns it with `wait` and `credits` |
| `respond` | `session_id`, `turn`, `action_id`, `decision` or `answers` | Updated turn or new plan execution turn |
| `stop` | `session_id`, `turn` | Stopped turn |
| `resume` | `session_id`, `turn` | Reconnects to a saved turn that is still in progress |

Other parameters:

| Parameter | Type | Use with | Description |
| :--- | :--- | :--- | :--- |
| `mode` | `string` | `create_session`, `send_message` | `standard` (Gemini Hydrogen) or `deep_thinking` (Gemini Neon). Deep thinking has a quota. Omit it to keep the mode of the session. |
| `style_packs` | `string[]` | `create_session`, `send_message` | Names, handles, or IDs of account style packs, such as `["Golden hour"]`. The Agent uses them for images. |
| `wait` | `boolean` | `create_session`, `send_message`, `respond` | Wait for the turn as the `wait` action does before the result returns. |
| `timeout_secs` | `integer` | `wait`, `wait: true` | Time limit in seconds, 1 to 300. Default `45`. |
| `verbose` | `boolean` | Turn results | Include the raw rich content (A2UI) of each turn. Default `false`. |

The `wait` action returns when the turn needs a response, or when the turn and all of its media are finished, or when the time limit ends. The result has `wait.state` (`needs_response`, `working`, or `finished`), `wait.timed_out`, and `wait.waited_secs`. It also has `credits` when the main Flow page has a project open (the Agent page does not load Flow's credit service). When `wait.timed_out` is `true`, call `wait` again. A wait does not block `stop` or `respond`.

Turn results are short. `assistant.text` has the reply text, and a reply that Flow repeats is shown one time. `assistant.rich_content` is present only with `verbose: true`. Each item in `assistant.media` has `media_id`, `kind`, `label` (usually the prompt), and `status`:

| `status` | Meaning |
| :--- | :--- |
| `done` | Flow made the media and it is ready to download. |
| `pending` | Flow still makes the media, or the turn is still in progress. |
| `not_found` | One lookup after the turn ended found no media with this ID. Flow gives this answer for a refused generation. The `wait` action checks again. |
| `not_created` | Two lookups after the turn ended found no media with this ID. Flow did not make it, usually because of a content-policy refusal, and charged no credits. |
| `failed` | Flow reported an error for the media. |

After a lookup, `stored_status` keeps the status that Flow stored when the turn ended. Flow does not change that value after the turn ends, so a finished video can show `scheduled` there. Media items also give `asset_id` when Flow gives it, and `note` for `not_found` and `not_created`.

Use `get_settings` and `update_settings` without a `session_id`. These settings apply to all Agent sessions in the project. Send only the fields to change in `settings`.

- Set `confirm_before_generating` to `always` or `never`. With `never`, the Agent can use credits without approval.
- Set `image_defaults` or `video_defaults` with `model`, `aspect_ratio`, or `output_count` (1 to 4). Use a model ID and aspect ratio from `available_models`.
- Set `memory` to `{"action":"create","card":{...}}`, `{"action":"update","id":"<card_id>","card":{...}}`, or `{"action":"delete","id":"<card_id>"}`. The result includes `memory_id` for the card that the request changes.
- Card fields are `title`, `description`, `enabled`, `image_media_ids`, `character_ids`, and `likeness_ids`. New cards are enabled by default. Use image `primary_media_id` values from `flow_assets`. Supply an empty reference list to clear that list.

If a settings update returns `outcome_unknown`, call `get_settings` to check the result before you send the update again.

Turn numbers start at 1. A turn can contain partial text, media IDs, and pending actions.

- While the status is `in_progress`, use `get_turn` to read the current response. If the result shows `connected: false`, use `resume` to reconnect.
- When the status is `action_required`, use `respond` with the `action_id` in `pending_actions`.
  - For a permission request, set `decision` to `approve`, `approve_and_remember`, or `deny`.
  - For a plan, set `decision` to `run_full_plan` or `previz`.
  - For a question, set `answers` to a list of objects with a `question_id`, `option_ids`, and optional write-in `text`, or supply `[]` to skip the question card.
- An unanswered permission or question request that expires without later output marks the turn status as `failed`. A later reply block in the same turn clears an earlier proposed plan from `pending_actions`.

`persisted: false` shows that the new session is still absent from the Flow session list. If the result of a change is `outcome_unknown`, read the session or turn before you repeat the operation. The tool returns `unsupported_front_end` if the Flow build or its runtime checks fail.

### `flow_edit`

Queue an edit job for an existing image or video asset through the UI edit trigger or `/edit/<id>`. Returns a `JobView`.

| Parameter | Type | Required | Description |
| :--- | :--- | :--- | :--- |
| `match` | `string` | Yes | Case-insensitive asset ID, name, or prompt substring matching the source asset. More than one match gives an `ambiguous_asset` error. |
| `prompt` | `string` | Yes | Edit instruction for the matched asset. |

---

## 4. Video & scene tools

### `flow_video`

Apply non-destructive trims or queue a video extension job.

| Parameter | Type | Required | Description |
| :--- | :--- | :--- | :--- |
| `action` | `string` | Yes | `"trim"` (immediate RPC update) or `"extend"` (queues a `JobQueue` job returning `JobView`). |
| `match` | `string` | Yes | Video asset ID, exact name, or case-insensitive substring. More than one match gives an `ambiguous_asset` error. |
| `start_seconds` | `number` | No | Trim start timestamp in seconds for `"trim"` (`null` clears start bound). |
| `end_seconds` | `number` | No | Trim end timestamp in seconds for `"trim"` (`null` clears end bound). |
| `prompt` | `string` | No | Continuation prompt for `"extend"`. |
| `scene_id` | `string` | No | Optional existing scene ID to extend inside. |

### `flow_scenes`

List, create, populate, rename, or trash Flow scene timelines.

| Parameter | Type | Required | Description |
| :--- | :--- | :--- | :--- |
| `action` | `string` | No | `"list"` (default), `"create"`, `"add_clips"`, `"rename"`, or `"trash"`. |
| `id` | `string` | No | Target scene ID (`"add_clips"` and `"rename"` need this field; optional for `"trash"`). |
| `name` | `string` | No | Scene name for `"create"`, `"rename"`, or optional match for `"trash"`. |
| `asset_ids` | `string[]` | No | Source clip asset IDs (optional for `"create"`, non-empty for `"add_clips"`). |
| `position` | `integer` | No | Insertion clip index for `"add_clips"`. |

---

## 5. Queue control tools

### `flow_wait`

Wait for queued or running jobs to finish. Blocks up to `45` seconds per call (`PATIENCE_MS`) and returns `{"pending": true, "jobs": [...]}` if still active.

| Parameter | Type | Required | Description |
| :--- | :--- | :--- | :--- |
| `ids` | `string[]` | No | Specific 8-character job IDs to wait on. If you omit `ids` and `id`, `flow-mcp` waits on all jobs. |
| `id` | `string` | No | Single job ID when you omit `ids`. |
| `timeout` | `integer` | No | Maximum total wait target in seconds. Default `600`; internal limit `24` hours. |

### `flow_cancel`

Remove a `"queued"` job at once or stop a `"running"` job. Fails on unknown IDs.

| Parameter | Type | Required | Description |
| :--- | :--- | :--- | :--- |
| `id` | `string` | Yes | Eight-character job ID from `JobQueue`. |

### `flow_retry`

Queue a failed or cancelled job again with `retried_from` set to `id`. Fails on unknown IDs.

| Parameter | Type | Required | Description |
| :--- | :--- | :--- | :--- |
| `id` | `string` | Yes | Original eight-character job ID. |

---

## 6. Library, collections & download tools

### `flow_assets`

List project assets or upload local images and videos to the active project.

| Parameter | Type | Required | Description |
| :--- | :--- | :--- | :--- |
| `action` | `string` | No | `list` (default) or `upload`. |
| `files` | `string[]` | For `upload` | Local image or video paths on the server. |
| `query` | `string` | No | Case-insensitive substring matching asset ID, name, or prompt. |
| `kind` | `string` | No | Filter by `"image"`, `"video"`, `"audio"`, `"scene"`, `"character"`, or `"all"` (default). `"style_pack"` lists the style packs of the account instead; see below. |
| `collection` | `string` | No | Filter by collection ID, name substring, `"all"`, `"none"`, or `"uncollected"`. |
| `limit` | `integer` | No | Maximum items to return (`>= 1`). |
| `resolve_urls` | `boolean` | No | Get missing media URLs. For image or audio requests, the tool resolves assets with an unknown media type before it applies the result limit. Default is `true`. The lookup has a 10-second limit. |
| `refresh` | `boolean` | No | Open the project again before the list, so that assets that the Flow Agent made appear. The Agent works in a different page, and the main page does not read its new assets until the project opens again. Fails while a media job or Agent turn is active. Default `false`. |

Open the target project workspace before you upload. Upload works from the project root or a `/collection/<id>` view, and it returns to the project root from scene, character, edit, chat, or tool views. Use the filters with `list`. Flow checks file types and sizes. Trim videos to 30 seconds or less. Video uploads wait until transcoding finishes. Chrome can activate the project tab to read video metadata.

```json
{
  "action": "upload",
  "files": ["/abs/path/reference.png", "/abs/path/clip.mp4"]
}
```

The result gives `project_id`, `count`, and `assets`. Each asset gives its `id`, `name`, `kind`, and `primary_media_id` when available.

With `"kind": "style_pack"`, the tool lists the style packs of the account: the preset looks that the Flow add menu shows under "Style" (for example "Golden hour", "Low angle", "VHS"). No project needs to be open. `query` filters by name, handle, or group (`Film`, `Lighting`, `Effect`, `Camera angle`, `Visualize`), and `limit` applies. Each entry gives `id`, `name`, `handle`, and `category`. Pass a name to `flow_generate` `style_pack` or `flow_agent` `style_packs`.

If the batch stops, the error gives the assets that Flow confirms before the failure. It also gives `file` if the tool can identify the file in progress. If you get `outcome_unknown`, check the project before you retry.

### `flow_rename`

Rename assets, characters, scenes, or collections in batches and confirm through RPC or snapshot.

| Parameter | Type | Required | Description |
| :--- | :--- | :--- | :--- |
| `items` | `object[]` | Yes | Non-empty array of `{"id": "...", "name": "..."}` entries. |

For an image or video tile that the page shows, `flow-mcp` first uses the **Rename** item of the tile menu and types the new name into the rename control of the page. In all other cases it sends the store mutation. Each entry of `items` in the result has `method`: `menu:rename` or `mutation`. For collections, the tool confirms the result in a new read of the project store.

### `flow_collections`

List, create, rename, populate, remove items from, or delete project collections.

| Parameter | Type | Required | Description |
| :--- | :--- | :--- | :--- |
| `action` | `string` | Yes | `"list"`, `"create"`, `"rename"`, `"add"`, `"remove"`, or `"delete"`. |
| `name` | `string` | No | Collection name for `"create"` or `"delete"`. |
| `from` | `string` | No | Existing collection ID or name for `"rename"` or `"delete"`. |
| `to` | `string` | No | New collection name for `"rename"`. |
| `collection` | `string` | No | Target collection ID or name for `"add"` or `"delete"` (`"add"` creates missing collections). |
| `ids` | `string[]` | No | Exact asset or character IDs to move into (`"add"`) or out of (`"remove"`) a collection. |

Open a Google Flow project first. The tool uses the project store for all collection operations. Use the collection ID if a name matches more than one collection.

The tool checks the result of each write in a new read of the same project. The supported Flow build creates a collection with a default name, then the tool sets the requested name. If the tool cannot verify a write, it returns `outcome_unknown` with the operation and IDs. It returns `unsupported_front_end` when the Flow build has an unverified write format.

`"delete"` moves the members to the parent collection or to the project root. It deletes the collection after it confirms the move. If Flow does not confirm a request, the tool returns `outcome_unknown` with the stage. For a build without a verified deletion request, the tool returns `collection_delete_unavailable` before it moves any member.

### `flow_download`

Download a matching project media asset (image, video, audio, or character look) to `<home>/downloads` and index it in `flow-mcp.db`. Waits up to `45` seconds (`pending: true` on timeout) and returns `{"file", "resource_uri", "record"}`. If the client supports MCP `2025-06-18` or newer, it also returns a `resource_link`.

| Parameter | Type | Required | Description |
| :--- | :--- | :--- | :--- |
| `match` | `string` | Yes | Asset ID, media ID (for example, `media_id` from a Flow Agent turn), exact name, or case-insensitive name substring. |
| `save_as` | `string` | No | File path for the download, relative to `<home>/downloads`, such as `ep01/shot03.mp4`. The tool refuses an absolute path and `..`. A name without an extension gets the extension of the media. The tool makes missing folders with private permissions. It does not replace a file of a different asset: it adds a short ID to the name. |

When the main page shows no project (for example, after a restart, when only the Flow Agent opened the project), `match` must be a media ID: the tool opens Flow and downloads the media directly. When no asset matches, the tool opens the project again (if no job is active) and tries again. If still no asset matches, it looks up `match` as a media ID in Flow and downloads the media directly. For media that Flow still makes, the error tells you to wait. For a media ID that Flow does not have, the error tells you that Flow probably refused it.

Without `save_as`, the file keeps its natural name: from `Content-Disposition`, the URL path, or `<asset_id>.<ext>`. `flow_downloads` deletes and prunes only files in `<home>/downloads`. MCP resource reads also work only for files in that folder.

### `flow_downloads`

Query, check, stream Base64 slices from, prune, delete, or clear indexed downloads inside `<home>/downloads` and `flow-mcp.db`.

| Parameter | Type | Required | Description |
| :--- | :--- | :--- | :--- |
| `action` | `string` | No | `"list"` (default), `"get"`, `"read_chunk"`, `"delete"`, `"prune"`, or `"clear"`. |
| `id` | `integer` | No | SQLite download row ID (`>= 1`) for `"get"`, `"read_chunk"`, or `"delete"`. |
| `asset_id` | `string` | No | Flow asset ID for `"get"`, `"read_chunk"`, or `"delete"`. |
| `query` | `string` | No | Case-insensitive substring matching ID, name, prompt, file name, or path (`"list"`). |
| `kind` | `string` | No | Filter for `"list"`: `"image"`, `"video"`, `"audio"`, `"scene"`, `"character"`, or `"all"` (default). |
| `project_id` | `string` | No | Filter by project ID for `"list"`. |
| `existing_only` | `boolean` | No | Return only rows whose file exists on disk for `"list"`. Default `false`. |
| `limit` | `integer` | No | Page limit for `"list"` (`1..=500`, default `50`). |
| `offset` | `integer` | No | Starting byte offset for `"read_chunk"`. Default `0`. |
| `length` | `integer` | No | Slice byte length for `"read_chunk"` (`1..=4194304`, default `1048576` / `1 MiB`). |
| `older_than_days` | `integer` | No | Age filter in days when `action="clear"`. |

### `flow_trash`

Move a matching asset, character, scene, or collection to trash in Google Flow.

| Parameter | Type | Required | Description |
| :--- | :--- | :--- | :--- |
| `match` | `string` | Yes | Case-insensitive asset or collection ID, name, or prompt substring. More than one match gives an `ambiguous_asset` or `ambiguous_collection` error. |

`flow-mcp` first uses **Move to trash** in the tile menu. It uses the project store if it cannot confirm the result from the menu. The store path requires a verified request format and confirms the result with a fresh read. On success, the result includes `method` and `confirmed`. For a collection, the tool uses the same deletion procedure as `flow_collections`.
