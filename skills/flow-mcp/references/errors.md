# Errors and next actions

| Symptom | Meaning | Next action |
| :--- | :--- | :--- |
| `flow_*` tool does not exist | The MCP server is not active | Ask the user to register the server: `claude mcp add flow-mcp -- npx -y @flow-mcp/cli@latest serve` `codex mcp add flow-mcp -- npx -y @flow-mcp/cli@latest serve`, or `agy mcp add flow-mcp -- npx -y @flow-mcp/cli@latest serve` |
| `unsupported_front_end` and `flow_status` shows `flow.url` `about:blank` or no `flow.frontend` | The main page has no Flow project open, for example after a restart or when only the Flow Agent opened the project | Call `flow_projects` `{"action": "open", "id": "<project id>"}`, then try again. `flow_download` of a media ID works without this |
| `flow.frontend.ok` is `false`, or `unsupported_front_end` on an open project | The live Flow build is not verified | Stop. Report the build label and the failed checks |
| `signed_in` is `false` | No Google session | Follow section 2 of `SKILL.md` |
| `style_pack_not_found` | No style pack has this exact name, handle, or ID | List them with `flow_assets` `{"kind": "style_pack"}` and use an exact name |
| `style_pack_not_allowed` or "style_pack works only with mode image" | Flow accepts style packs for images only, one for each prompt | Make a styled image, then animate it as the start frame of the video |
| `style_pack_unsupported` | The Flow build or page has no style pack support (Agent page or edit page) | Use `flow_generate` in the project, or the Agent `style_packs`. On another Flow build, report the build label |
| Job fails with "unusual activity" | Flow blocked the request. No credits are charged | Retry one time. If it repeats, report it and stop |
| `outcome_unknown` | The change may have happened | Read the state (`flow_assets`, `flow_characters`, `flow_agent get_settings`), then decide |
| `voice_not_found:<name>` | The voice list was not ready or the name is wrong | Check the name with `flow_voices`, then retry one time |
| `voice_audition_audio_not_found` | Custom text audio was not ready in time | Retry one time. Custom text can take 20 to 60 seconds |
| Lock error on start | Another `flow-mcp` process uses the profile | Ask the user to close it |
| Job `pending` for a long time | Jobs run one at a time, with a random pause between jobs | Keep calling `flow_wait`. Use `flow_cancel` only when the user asks |
| `flow_wait` returns before the job ends | One call waits about 45 seconds | Call `flow_wait` again |
| `generation_refused` | Flow refused the prompt or a reference image under its content policy. No credits are charged | Do not send the same request again. Change the words (no violence, injury, or distress words), or use a different keyframe. If neutral words also fail, the keyframe is the problem |
| Agent media `not_created` | Flow did not make the media, usually because of a content-policy refusal. No credits are charged | Ask the Agent why in the same session, then change the prompt or keyframe |
| Agent media `not_found` | One check found no media. It can be a refusal | Call `flow_agent` `wait` to confirm |
| Agent media `pending` for many minutes | Veo videos take 1 to 5 minutes | Call `wait` again. Do not send the request again |
| `wait.timed_out: true` | One `wait` call has a time limit | Call `wait` again |
| `No asset matches` for an Agent asset | The main page did not read the new Agent assets | Use the `media_id` with `flow_download`, or call `flow_assets` with `"refresh": true` |
| `A media job or Agent turn is active` | `refresh` or a project change cannot run during a job | Wait for the job, then try again |
