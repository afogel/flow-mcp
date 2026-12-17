# Production workflow: a story with the same characters in each shot

Use this order for a short drama, an ad, or a series. Each step gives the tool calls. Do the checks of `SKILL.md` sections 1 to 3 first.

## 1. Plan on paper

1. Write the script and a shot list. Give each shot a number, a duration (4 or 8 seconds), the characters, the action, and the dialogue.
2. Choose one aspect ratio for all shots, for example `9:16` for phones.
3. Tell the user the number of clips and the approximate credit cost before you start. The Agent shows the cost of each batch in its permission request.

## 2. Make one Flow project

`flow_new_project` with `{"title": "My Drama - Ep 01"}`. Keep all shots of an episode in one project. Characters belong to a project.

## 3. Make the characters (the consistency format)

A Flow character keeps the face, hair, clothes, and voice the same in all shots. Make one character for each person who speaks or shows in more than one shot.

1. `flow_voices` lists the voices. Pick one voice for each character.
2. `flow_character` with `name`, `prompt` (the look: age, face, hair, clothes), `bio` (who the person is and how they speak), and `voice`. Wait for the job with `flow_wait`.
3. Check the look: `flow_download` with the character name. If the look is wrong, use `flow_character_edit`.
4. Check the voice: `flow_voice_preview` with `{"character": "<name>"}`.
5. `flow_characters` lists the character IDs. Keep them for the next steps.
6. Pick one style pack for the look of the episode (optional): `flow_assets` with `{"kind": "style_pack"}` lists preset looks, such as "Midnight grain" or "Golden hour". Use the same one for every keyframe. Flow applies style packs to images only, so the keyframes carry the look into the clips.

## 4. Give the Agent memory (optional, but it helps)

Memory cards apply to all Agent sessions of the project.

1. Make one card for each character: `flow_agent` with `{"action": "update_settings", "project_id": "...", "settings": {"memory": {"action": "create", "card": {"title": "Character: Meera", "description": "...", "character_ids": ["<id>"]}}}}`. Change one card in each call.
2. Make one card for the style: lighting, colors, camera, mood, aspect ratio, and the style pack name.
3. Set the video defaults: `{"settings": {"video_defaults": {"model": "<id>", "aspect_ratio": "9:16"}}}`. `get_settings` lists the model IDs in `available_models`.

## 5a. Make the shots with the Agent (fewer calls)

First open the project in the main page with `flow_projects` `{"action": "open", "id": "<project id>"}`. Then `wait` results give `credits`, and `flow_download` can also match names.

1. `flow_agent` with `{"action": "create_session", "project_id": "...", "mode": "deep_thinking", "asset_ids": ["<character id>", "..."], "style_packs": ["<style pack name>"], "message": "<full brief>", "wait": true}`.
   - In the brief, give the whole shot list, the style, the aspect ratio, and the rule "make a keyframe image for each shot first, then animate each keyframe".
   - Deep thinking has a quota. `get_settings` shows `remaining_percent`. When it is used up, Flow uses Standard.
2. Read `wait.state`:
   - `needs_response`: read `turn.pending_actions`. For a plan, `respond` with `decision: "run_full_plan"`. For a permission, read the cost, then `respond` with `decision: "approve"`. For a question, `respond` with `answers`. Add `"wait": true`.
   - `working`: call `{"action": "wait", ...}` again.
   - `finished`: go to step 3.
3. For each media item in `turn.assistant.media`:
   - `done`: `flow_download` with `{"match": "<media_id>", "save_as": "ep01/shot03.mp4"}`.
   - `not_created`: Flow refused it. Go to section 6.
4. Send the next part of the shot list with `send_message` in the same session, so the Agent keeps the context.

## 5b. Make the shots directly (more control)

1. Keyframe: `flow_generate` with `{"mode": "image", "count": 1, "aspect": "9:16", "characters": ["Meera"], "style_pack": "<style pack name>", "prompt": "..."}`. Wait with `flow_wait`. The finished job gives the new asset IDs in `created`.
2. Clip: `flow_generate` with `{"mode": "video", "count": 1, "aspect": "9:16", "asset_ids": ["<keyframe asset id>"], "video_type": "frames", "prompt": "<action and dialogue>"}`. Wait with `flow_wait`.
3. The job downloads its output: `files` in the job gives the paths. To put a clip in the episode folder, call `flow_download` with `{"match": "<asset id from created>", "save_as": "ep01/shot03.mp4"}`.
4. Rename the assets with `flow_rename` (for example `S03 clip`), so the project stays easy to read.

## 6. When Flow refuses a shot

Flow refuses some prompts and reference images under its content policy. Flow charges no credits for a refusal.

- Signs: `flow_generate` fails with `generation_refused`, or Agent media has status `not_created`.
- Do not send the same request again.
- Describe the action in neutral words. Do not use words about violence, injury, humiliation, or distress. Show the emotion with the face and the light, not with the action.
- If neutral words also fail, the keyframe image is the problem. Make a new keyframe with a different pose or framing, or keep the still image in the edit.

## 7. Assemble the episode (outside flow-mcp)

flow-mcp makes and downloads the clips. Join them with ffmpeg on the computer, for example:

```bash
ffmpeg -f concat -safe 0 -i shots.txt -c:v libx264 -c:a aac -movflags +faststart ep01.mp4
```

`shots.txt` has one line for each clip: `file '/abs/path/ep01/shot01.mp4'`. Add titles, subtitles, and music in the same step.

## 8. Checks before you report

- Each shot in the shot list has a downloaded file.
- `flow_status` `flow.credits` before and after: report the credits used.
- Report the shots that Flow refused, and what you did instead.
