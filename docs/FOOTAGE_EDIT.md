# Cut, check and revise a recording

The source build's `footage.edit` command uses the existing session store,
frame preview and render queue. Use Windows or Linux with FFmpeg and
ffprobe available. Use `cutbolt cut --help` for the short syntax.

## From recording to MP4

Run this in the folder with a supported recording at least ten seconds long.

```text
cutbolt cut demo --from talk.mp4 --keep answer 8 10 --keep intro 1 3 --out delivery.mp4
```

Each `--keep NAME START END` selects source seconds from START up to, excluding,
END. Use unique names in playback order. Here the first two seconds come
from the answer and the next two from the introduction. Times accept whole
seconds, decimals and fractions. Both ends must fall on whole video frames
and 48 kHz samples. A later `--rev 1 --keep intro 1 2` trims the saved intro
using the same source clock. Existing frame-based flags still use counts.

For JSON use this request. On compact MCP pass `footage.edit` as the
`cutbolt_run` command and the remaining fields as `arguments`.

```json
{"command":"footage.edit","project_id":"demo","request_id":"select","path":"talk.mp4","edits":[{"target":"answer","start":8,"end":10},{"target":"intro","start":1,"end":3}],"output":"delivery.mp4"}
```

- Import keeps the native frame rate and canvas. Use one video stream and
  at most one audio stream. [Eligible H.264/HEVC](DIRECT_SOURCES.md) uses
  indexed decoding. Other supported constant-rate originals can use the
  [normalization cache](AUTOMATIC_PREPARATION.md) when the entire source
  fits the same size, duration and clock. This may prepare the whole recording
  before preview. It uses the existing SDR recipe, including BT.709 defaults
  for missing tags. For explicit interpretation, rotation, resizing or other
  clocks, use [media preparation](USAGE.md#preparing-camera-and-phone-files).
- A fresh `.mp4` requests the [H.264 High preset](EXPORT.md#fixed-delivery-preset)
  at CRF 18, BT.709, stereo 48 kHz AAC with a 320 kb/s encoder target.
  Use even dimensions up to 1920 × 1080. If the canvas is too large,
  the command stops before preparing a conversion. Choose a reference MKV
  to keep the source dimensions or resize explicitly during preparation.
  The default timeline transfer is BT.709 unless the saved project declares
  another one.
  For sequential, native-size 4:2:0 cuts, `profile.chroma_filter` reports
  `block_2x2`. This averages the four pixels that shared each source color
  sample, reducing color bleed at edges. Other layouts keep bilinear filtering.
- The MP4 check decodes the export, validates stream profiles, frame timing,
  audio duration and padding, and rechecks source identities. The PNG shows
  the selected timeline frame before lossy encoding. `decoded_check.compared`
  is false for MP4 because decoded pixels and samples can differ. The shell
  returns a short MP4 summary with the checked profiles, color and duration
  in `checked`. JSON and MCP also include the job ID,
  hash, ranges and check details. A pending job still needs a wait or retry.
- Choose a fresh `.mkv` for a lossless FFV1/PCM master. The exact independent
  comparison below applies to short reference-to-reference cuts.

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
For a sequential FFV1/PCM source and MKV export with up to 128 MiB of decoded source and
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
The shell waits up to 120 seconds for the queue. If pending, repeat the
same command in the same workspace. JSON and MCP wait ten seconds by
default (set `wait_seconds` from 1 through 120). Follow `next` with
`job.wait` using the same workspace or explicit `job_root`. A queued
ticket alone does not confirm delivery. If a reply is lost, retry the
identical request. A replay can report an older revision than the current
head. Inspect `session.history` before making another change.

An occupied destination is never overwritten. If a file changed or a job
failed, check the error, fix the cause and change only `output` to a new
MP4 or MKV filename with a free PNG sibling. This delivers the saved revision
again without reapplying the cut. Keep the same workspace, project ID,
request ID and original input. A changed recording needs a new import.

## First-attempt shell check

On 28 December 2026, fresh Codex agents each made one export attempt,
using either `cutbolt cut` or plain FFmpeg and ffprobe on Linux. This small
development check used the [pilot](FOOTAGE_BENCHMARK.md) source generator
and independent auditor, with identical synthetic files in each workspace.
Both arms had the same edit and delivery requirements, including CRF 18
and a 320 kb/s AAC target. The agents could read help and verify the result
but could not repair it. The October pilot and its results are separate.

| Edit and tool | Shell calls | Command + reply tokens | Audit | Worst / median frame PSNR (dB) | Audio RMS error (PCM16) | Video kb/s |
| --- | ---: | ---: | --- | ---: | ---: | ---: |
| Trim with Cutbolt | 2 | 27 + 235 | Pass | 44.08 / 47.46 | 6.50 | 179.6 |
| Trim with FFmpeg | 1 | 168 + 136 | Missing tags | 45.42 / 47.68 | 7.59 | 156.0 |
| Reorder with Cutbolt | 2 | 41 + 240 | Pass | 43.96 / 47.60 | 7.62 | 179.3 |
| Reorder with FFmpeg | 2 | 358 + 62 | Missing tags | 43.16 / 47.93 | 7.89 | 158.5 |

The counts estimate visible shell traffic with `o200k_base` (external
`js-tiktoken` 1.0.21, MIT). They include help and follow-ups. Both Cutbolt
agents relied on the completed receipt. Both FFmpeg agents used ffprobe,
one in the same shell call. Prompts, tool wrappers, model reasoning and
answers are excluded. Billing and total model usage were unavailable.

All four files preserved source hashes, frame order and audio timing.
FFmpeg 7.1.5 left transfer and primaries unspecified on the plain attempts
despite explicit output options. Cutbolt also set them on the encoder input
frames. Cutbolt had lower audio error. Plain FFmpeg had higher median
picture similarity to the auditor's FFmpeg RGB decode and used fewer
video bits. These two examples cannot establish general cost, speed
or visual quality across footage.

Two earlier Cutbolt reorder attempts during development also passed the
media audit. The first needed four shell calls and 4,282 command and reply
bytes after a short wait expired and a follow-up lacked its workspace.
Its bilinear conversion scored 37.64 / 43.39 dB. After the wait and chroma
changes, a three-call attempt including ffprobe took 355 estimated tokens.
Making the checked profile and duration visible in the receipt preceded
the two final Cutbolt trials above.
