# Cut, check and revise a recording

The source build's `footage.edit` command uses the existing session store,
frame preview and render queue. Use Windows or Linux with FFmpeg and
ffprobe available. The example uses a 25 fps lossless reference recording.
For other sources see [media preparation](USAGE.md).

## Shell arguments

Use `cut PROJECT` in the folder containing the recording or put
`--workspace DIR` before `cut`. For the sample below, run these commands
in a fresh directory.

```text
cutbolt cut review --from source.mkv --clip intro 0 10 --clip detail 15 10 --out one.mkv
cutbolt cut review --rev 1 --move detail 0 --out two.mkv
cutbolt cut review --rev 2 --trim intro 1 9 --out three.mkv
```

Use `--from FILE` for the initial cut. Each `--clip` takes a unique name,
first source frame and frame count. For saved edits use `--rev NUMBER`.
`--move` takes a name and destination index. `--trim` takes a name, source
start and count. The CLI derives a stable request ID from the project,
source or revision and operations. Repeat the same edit with a different
`--out` filename to deliver the original revision again. Check `ranges`
for the saved source slices of small sequential cuts and `decoded_check`
for the independent media comparison. Use JSON for explicit IDs,
expected frame counts, custom preview frames or a guard on clip order.

## Make the two-second sample

Run this in a fresh directory. It makes 25 frames of day followed by
25 frames of night, with different audio in each half.

```text
ffmpeg -n -v error -f lavfi -i "color=c=0xe69152:s=160x90:r=25:d=1" -f lavfi -i "color=c=0x162851:s=160x90:r=25:d=1" -f lavfi -i "sine=f=440:r=48000:d=1" -f lavfi -i "sine=f=660:r=48000:d=1" -filter_complex "[0:v][1:v]concat=n=2:v=1:a=0,format=bgr0[v];[2:a][3:a]concat=n=2:v=0:a=1[a]" -map "[v]" -map "[a]" -ac 2 -c:v ffv1 -c:a pcm_s16le source.mkv
```

With the executable on PATH, send each JSON object separately to
`cutbolt --workspace "$PWD"` on stdin. For MCP use `cutbolt_run` with
`command` set to `footage.edit` and the remaining fields inside `arguments`.
The full catalog also exposes `cutbolt_footage_edit`. Both return a PNG.

For a focused MCP session, launch `cutbolt --workspace "$PWD" mcp --tools edit`.
Use `cutbolt_footage_edit` with the fields below except `command`. This catalog
also lists session read, history, receipt, undo, schema and job status tools.
It uses workspace-relative filenames by default. You can revise the first
cut directly with `expected_revision` set to 1. To move clips when you
know their current order, give `expected_order` instead. If neither is
known, read `cutbolt_session_get`.

```json
{"command":"footage.edit","project_id":"show","request_id":"select","path":"source.mkv","edits":[{"target":"night","start_frame":25,"frames":15},{"target":"day","start_frame":5,"frames":10}],"expect_frames":25,"output":"first.mkv"}
```

The edit starts at source frame 25 and plays 15 frames, then plays
10 frames starting at frame 5. The result has 25 frames and 48,000 stereo
sample pairs. `preview_frame` selects a zero-based output frame and defaults
to zero. Source ranges must start and end on whole video frames and exact
48 kHz sample boundaries. Import pins the source bytes. Revision zero
contains the whole recording.

On a completed export, `reopened_revisions` lists the two checked states.
For a direct, single-source sequence with up to 128 MiB of decoded source and
output RGB and stereo PCM combined, `decoded_check` compares every selected
frame and sample with the source and checks the PNG against the requested
output frame. For larger or transformed projects, read `compared` and
`reason` to see which checks ran. A pending job has no decoded comparison
yet. Retry the identical edit after completion to obtain it.

## Revise the cut

```json
{"command":"footage.edit","project_id":"show","request_id":"reorder","expected_revision":1,"edits":[{"target":"day","to_index":0}],"expect_frames":25,"output":"second.mkv"}
```

Open `second.png`. Day now leads. You can replace `"expected_revision":1`
in that request with `"expected_order":["night","day"]`. Choose one guard.
The order check requires all names of a sequential cut in their original
playback order. It moves whole clips on the current version, preserving
any trims already saved. A name mismatch or a concurrent change between
reading and committing stops the move. On retry the original request's
parent is checked, even after undo. Use the numeric revision whenever
you need an exact version or want to trim a clip with `target`,
`start_frame` and `frames`. To undo the reorder use a new request ID.

```json
{"command":"session.undo","project_id":"show","expected_revision":2,"request_id":"back"}
```

The undo saves revision 3. Both previous exports remain on disk.

## Recovery

An edit, preview file and queued movie have separate commit points.
If the queue needs over ten seconds, follow `next` with `job.wait`. A queued
ticket alone does not confirm delivery. If a reply is lost, retry the
identical request. A replay can report an older revision than the current
head. Inspect `session.history` before making another change.

An occupied destination is never overwritten. If a file changed or a job
failed, check the error, fix the cause and change only `output` to a new
MKV filename with a free PNG sibling. This delivers the saved revision
again without reapplying the cut. Keep the same workspace, project ID,
request ID and original input. A changed recording needs a new import.
