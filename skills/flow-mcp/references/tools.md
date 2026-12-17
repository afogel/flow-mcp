# Tool quick reference

All parameters are in `docs/en/tools-reference.md` of the repository. This page lists the parameters that agents use most.

## Session

- `flow_status`: `{}` reads the state. `flow.frontend` is present only on a Flow page. `{"probe": true}` checks the active page without navigation. When `frontend_pin.pinned_build` is set, the page uses a saved front-end build and the tools operate as usual.
- `flow_login`: `{"action": "login", "wait": true, "timeout_secs": 180}`. Other actions: `status`, `logout`, `sync_cookies`, `save_cookies`. Use `"force": true` to start from a clean profile.
- `flow_projects`: `{"action": "list"}`.
- `flow_new_project`: `{"title": "My project"}`.

## Generation

`flow_generate` takes `prompt` (required) and these options:

| Option | Meaning |
| :--- | :--- |
| `mode` | `"video"` (default) or `"image"` |
| `count` | 1 to 4, default 2 |
| `aspect` | `"16:9"` (default), `"9:16"`, `"1:1"` |
| `model` | Model name as Flow shows it, for example `Nano Banana 3`. Omit it to keep the model of the project. An unknown name fails with `model_not_found`. |
| `duration`, `resolution` | Video only, for example `"8s"` and `"1080p"` |
| `characters` | Character IDs or names to attach |
| `style_pack` | One style pack name, such as `"Golden hour"`. Images only |
| `asset_ids`, `frames` | Reference assets or local image paths |
| `download` | `true` by default |

Example image job:

```json
{"prompt": "a red paper lantern on a wooden table", "mode": "image", "count": 1, "aspect": "1:1"}
```

`flow_edit` takes `match` (asset ID, media ID, name, or prompt text) and `prompt`. An edit changes the same asset.

If Flow refuses the prompt, the job fails at once with `generation_refused` and Flow's message. Flow charges no credits.

## Style packs

A style pack is a preset look from Flow, such as "Golden hour", "Low angle", "VHS", or "Low poly". The account has the list. A project does not need to be open.

- List them: `flow_assets` `{"kind": "style_pack"}`. Add `"query": "lighting"` to filter by name or group (Film, Lighting, Effect, Camera angle, Visualize).
- Use the exact name (case and spaces do not count), the `handle`, or the `id`. "Backlit" does not match "Backlit subject".
- Flow takes one style pack for each image prompt, and none for video. For a styled video, make the image with the style pack, then use it as the start frame of the video.

```json
{"prompt": "a detective in a rainy diner booth", "mode": "image", "count": 1, "aspect": "9:16", "style_pack": "Midnight grain"}
```

## Characters and voices

- `flow_voices` lists the 30 Flow voices.
- `flow_character` takes `name` (required), and optional `prompt`, `bio`, `voice`, `refs`, `asset_ids`.
- `flow_voice_preview` takes `character` (required) and optional `voice` to audition a base voice without saving it. Add `voice_sample` (120 characters at most) for custom text. Custom text takes 20 to 60 seconds.

## Jobs

- `flow_wait`: `{"id": "<job id>"}` or `{"ids": [...]}`. Each call waits about 45 seconds.
- `flow_cancel` and `flow_retry`: `{"id": "<job id>"}`.

## Flow Agent

`flow_agent` always needs `project_id`. Actions: `get_settings`, `update_settings`, `list_sessions`, `create_session` (needs `message`), `send_message`, `list_messages`, `get_turn`, `wait`, `respond`, `stop`, `resume`, `rename_session`, `delete_session`.

- `mode`: `"standard"` (fast) or `"deep_thinking"` (plans multi-shot videos; it has a quota, `get_settings` shows `remaining_percent`). Use it with `create_session` or `send_message`.
- `asset_ids`: attach images, videos, and characters. For a character, give the character ID from `flow_characters`. The Agent then uses the face, clothes, bio, and voice of the character.
- `style_packs`: attach style packs by name, such as `["Golden hour"]`. The Agent uses them for images. The user turn shows them in `attachment_style_pack_ids`.
- `wait`: waits up to `timeout_secs` (default 45, at most 300) and returns `wait.state`: `needs_response`, `working`, or `finished`. Without `turn`, it waits for the latest turn. Add `"wait": true` to `create_session`, `send_message`, or `respond` to wait in the same call.
- A turn with status `action_required` waits for you. Call `respond` with the `action_id` from `pending_actions`.
- Turn results are short: reply `text`, `pending_actions`, and `assistant.media`. Add `"verbose": true` to get the raw `rich_content` too.
- Each media item has `media_id`, `kind`, `label`, `status`, and `asset_id` when known. `status` is the live state from Flow, not the state at the end of the turn:

| `status` | Meaning |
| :--- | :--- |
| `done` | Ready. Download it with `flow_download` `{"match": "<media_id>"}` |
| `pending` | Flow still makes it. Call `wait` again |
| `not_found` | Flow has no media with this ID now. Usually a refusal. `wait` confirms it |
| `not_created` | Flow did not make it (two checks after the turn ended). Usually a content-policy refusal. No credits were charged |

- `confirm_before_generating: "never"` lets the Agent use credits without approval. Do not set it unless the user asks.
- Memory cards (`update_settings` with `memory`) keep facts for all sessions of the project. Put `character_ids` on a card so the Agent always uses the same characters. Change one card in each call.

## Files

- `flow_assets`: `{"query": "...", "kind": "video"}`. Add `"refresh": true` to open the project again, so assets that the Agent made appear. `"kind": "style_pack"` lists the style packs of the account.
- `flow_download`: `{"match": "<asset ID, media ID, or name>", "save_as": "ep01/shot03.mp4"}`. `match` takes the `media_id` from an Agent turn. If no asset matches, the tool opens the project again and then looks up the media ID. A media ID works even when no project is open. `save_as` is relative to the downloads folder; the tool refuses an absolute path and `..`. Without `save_as`, the file goes to the downloads folder with its natural name. A file with the same name gets a short ID suffix. `flow_downloads` deletes only files in the downloads folder.
