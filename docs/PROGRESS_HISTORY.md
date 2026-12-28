# Progress history

## 28 December 2026 — Reject oversized MP4 cuts before preparation

An unsupported MP4 canvas now fails on the initial recording probe.
Saved revisions also check the H.264 level and dimensions before
normalization. A 1922 × 64 Main10 fixture with a one-byte conversion
budget used to report a storage limit. It now reports the actual size
and 1920 × 1080 limit without creating the conversion cache or a
delivery. A manual check reproduced the early refusal on a saved MKV
project and confirmed the MKV hash stayed unchanged. The full verifier
and progress evidence remain at the earlier milestone. No points change.

## 28 December 2026 — Preserve color detail on native-size cuts

Sequential 4:2:0 cuts use a centered two-by-two average when converting
the decoded image back to H.264. General exports keep bilinear filtering.
Replaying an existing job keeps the original filter and file. The MP4
shell summary reports checked profiles, color and exact duration.

The [two shell examples](FOOTAGE_EDIT.md#first-attempt-shell-check)
passed the independent trim and reorder audits. Both used fewer estimated
command and reply tokens than the plain FFmpeg attempts. The same-snapshot
regression checks mean and worst-frame error and identical decoded audio.
The full verifier and progress evidence remain at the earlier milestone.
No points change.

## 28 December 2026 — One-call recording cuts and MP4 delivery

The source build accepts half-open, sample-aligned source seconds on
`footage.edit` and `cut --keep`. It imports indexed video or prepares an
eligible full-length normalization at the same clock and dimensions. It
preflights H.264/AAC output before saving the edit. The MP4 and normalized
master paths tag encoder frames to retain BT.709 metadata on FFmpeg 7.1.5.
The shell waits up to 120 seconds and offers a same-command retry. JSON
and MCP retain full receipts with a configurable wait.

A development build passed 262 Rust tests, the delivery and agent-cost
fixtures and the independent reorder output audit. The first fresh shell
trial needed extra calls after the earlier ten-second wait. It exposed
a missing workspace in the attempted follow-up. The longer shell wait
and compact help are subsequent changes. The agent ergonomics fixture
now exercises MP4 trim and reorder through the independent pilot auditor.
The full verifier and progress evidence remain at the earlier milestone.
No editing points or broader model-cost claim.

## 14 October 2026: complete the direct-footage and agent-cost plans

The final strict thorough run at `5d91c46` passes all 86 registered fixtures in
4,374.5 seconds, with no failures, skips, reused passes or deferred checks.
Formatting, all-target lint and Rust tests pass. The complete 30-minute 4K output,
every precise-footage workflow, repeated H.264 output, automatic normalization,
generated scenes and all five agent-cost budgets pass. Sustained recording passes
once in 914.1 seconds without a verifier retry. This closes the final
milestone left open by the preceding history entries.

The [milestone record](../verification/final-plans-milestone-2026-10-14.json)
identifies the observed executable, commit, complete source fingerprints and raw
report/log hashes. `verification/latest.json` and the generated progress documents
are refreshed only by this successful thorough run. The capability definition and
v1 denominator remain unchanged; no v2 or agent-only editing points are awarded.

The [requirement audit](plans/PLAN_COMPLETION_AUDIT.md) closes every stage in both
plans against implementation and scoped evidence, including earlier Windows/Linux
checks and fresh-agent trials. The separate placed-footage comparison retains its
slower preview medians, nearly unchanged lossless export times and exact decoded
equality. No general speed win, unrestricted compatibility or HDR timeline claim
is made. Release binaries and broader distribution remain a separate track.

This closing commit contains evidence and documentation; the tested engine source
is unchanged. It ships through the normal gate, whose result and background status
must be checked before the thread goal is declared complete.

## 14 October 2026: close placed-footage comparison and schema regression checks

The final retained-release comparison passes its predeclared exactness and
ten-second plain-preview ceiling: forty alternating observations, twenty exact
previews and twenty exact lossless exports across plain and neutral-grade paths.
Every request opens one original video decoder with a late input seek; the original
twenty-minute 1080p30 source hash is unchanged. Both final-build H.264 direct/conform
pairs also match, including decoded AAC padding. Timing uses unchanged lossless
encoding, with profile-4 H.264 checked separately. The before/after builds are
f13453d/04255ee. Preview medians are 16.7% and 7.9% slower; lossless export medians
are 0.02% and 1.02% slower. The [measurement record](PLACED_FOOTAGE_PERFORMANCE.md)
retains all samples, ranges and load, without claiming a general speed win.

The description correction at 06fe784 passes formatting, six MCP-filter tests,
seventeen schema-filter tests (possibly overlapping) and all three strict workflow
fixtures in 36 seconds, with no failures/skips/reuse/defer. This closes the preceding
history entry's required post-commit checks. Catalog and workflow budgets still pass;
the [focused record](../verification/schema-description-2026-10-14.json) identifies
the actual tested source, while the earlier complete quick gate remains at 26cb066.

The requirement audit and both plans now distinguish completed implementation,
targeted checks and measurement from the remaining final thorough milestone. No
editing points or full milestone claim are added. The final thorough run must use
the committed, pushed implementation and all 86 current fixtures; its result and
any background failures must be inspected before declaring the goal complete.

## 14 October 2026: name working precision in the snapshot schema description

The final requirement audit found that Project.schema_version still named only
clip effects and generated scenes as version-2 features. Its schema description
now also names an explicit working-space setting, matching validation and the
existing operation that upgrades only the new saved revision. This includes an
explicit 8-bit encoded setting. Older snapshots remain preserved.

The frozen placed-footage comparison continues with its original retained
binaries. Focused catalog/schema tests and the three agent workflow fixtures are
queued after the comparison, so compilation cannot affect measured intervals.
Their results must be checked before shipping this commit. The final thorough
milestone remains pending and must use this corrected description; no points or
new milestone claim are made. The earlier waiting shipment coordinator was
superseded before it shipped or started verification.

## 14 October 2026: complete default-path regression gate and plan audit

The frozen 26cb066 checkout passes all 85 registered quick fixtures with no
failures, skips or reuse in 2,864 seconds. Its all-target build and 261 Rust tests
pass. Recording completes once in 42 seconds; direct sources and every working
color, scene, timeline, banding and footage fixture pass. This run predates the
profile-4 H.264 fix at 04255ee, whose separate Windows/Linux targeted checks
remain recorded. The final thorough milestone must include all 86 current
fixtures. [Full-gate evidence](../verification/stage6-full-quick-2026-10-14.json)
pins the tested commit and retained external report/log hashes. The clean frozen
verification checkout was archived after both processes ended.

The [requirement audit](plans/PLAN_COMPLETION_AUDIT.md) maps both plans' stages
to implementation and independent assertions. It distinguishes historical
checkpoint limits from later acceptance, including the approved audio/identity
cache changes and peak-request token metric. It records the current 236 error
codes, 41 skill examples, 18-tool/22,726-byte workspace catalog and two-call,
775-byte title. Documentation now explains SDK omission semantics and identifies
the later H.264 repeatability fix instead of calling that investigation unresolved.
All audit links resolve and the repository material check passes.

The final placed-footage comparison is running on retained f13453d/04255ee
releases. No new speed result is claimed. The final thorough milestone and
complete goal closure remain open; generated PROGRESS stays stale and no points
are awarded. Verifier status reports no unresolved failure. This documentation
commit will be shipped after the comparison, keeping compilation out of its
measured intervals.

## 14 October 2026: repeatable H.264 delivery and placed-comparison preparation

The new long placed-footage driver's short smoke check found different H.264
outputs for identical timeline RGB/PCM digests. A standalone encoder reproducer
confirmed it on Windows FFmpeg 7.0: eight default runs produced three decoded
results. Fixed slice threads and separately constrained lookahead did not remove
the variation. `cpu-independent=1` produced one result across 24 runs while
retaining macroblock-tree rate control. H.264 video now reports profile version 4
and the explicit CPU-independent setting; pictures can differ from older lossy
profiles. Two actual profile-3 completed jobs replay their saved receipts and
unchanged output hashes through the corrected engine.

The registered repeatability fixture passes on Windows and Linux: 48 exports and
1,440 frames per platform across default/Main/Baseline/two-pass settings, original
direct versus explicit conform, and plain versus neutral-grade clips. Every
repetition has identical encoder inputs, decoded RGB and decoded PCM including
AAC padding. Seven Windows and six Linux targeted suites pass, including export
quality, integration and agent cost; Rust 261/260, all-target lint and formatting
pass. [Evidence](../verification/export-repeatability-2026-10-14.json) retains
the measured scope, prior standalone losses and original-source checks.

`tests/placed_long.py` now defines five interleaved measurements per build for
late previews and lossless exports from the original twenty-minute source,
under a predeclared load gate. Lossless delivery uses the same encoding policy
in both builds; final-build H.264 equality is checked separately. A corrected
short smoke passes both paths, including source seek/launch checks. Counter logs
now append complete records to prevent concurrent entries from interleaving.
No long timings have been taken or claimed. The full stage-six quick run on
26cb066 is still running and predates this fix. Final comparison, complete audit
and thorough milestone remain open. PROGRESS evidence is stale; no points awarded.

## 14 October 2026: precise footage, proxies and publication checks

The new registered `working_footage` fixture checks all three nondefault working
modes on original FFV1, direct H.264/HEVC and cached 10-bit footage. Its 93 render
cases and 1,044 frames per platform match exactly: animated grade/LUT/key/spatial
stacks, source-clock trim/slip/split, nested direct clips, previews, ranges and
queued preparation. Independent Fraction references cover block-floor shrink,
authored byte-alpha rounding, feathered masks and native straight alpha.

Reference-master proxies retain original coordinates and reduced-canvas dither;
final renders use originals. Automatic BT.709 preparation agrees with both the
explicit declaration and precise-mode fallback. Generated PCM and audio-only
windows remain sample-exact. Cache keys separate working contexts; changed LUTs
reject both cache hits and completed PNG encoding before publication. All original
fixture bytes are restored and verified. No engine behavior changed in this checkpoint.

Nine existing strict regression suites passed on Windows/Linux, followed by the
corrected registered footage fixture (246/139 seconds).
Rust tests (261/260), all-target lint and formatting pass. Initial fixture drafts
incorrectly assumed automatic sRGB normalization and direct proxy generation,
expected the wrong delivery error code, omitted mandatory scene layers, and
changed the decoder without refreshing its index. The final fixture follows the
existing contracts. [Evidence](../verification/working-footage-2026-10-14.json)
retains both numerical reports, hashes and the bounded acceptance scope.

The previous `b24a712` checkpoint shipped: 27 fixtures plus Rust passed, seven
unchanged passes were reused and 50 fixtures deferred, with no failures or skips.
Its background transcription and direct-source checks passed; remaining results
must be checked forward. This checkpoint needs its own ship gate. The complete default-path quick
gate, final placed-track performance comparison and whole-plan audit remain open.
The last thorough evidence remains unchanged; no points or milestone are awarded.

## 13 October 2026: saved working precision and banding references

Projects now opt into 8/16-bit encoded/linear working storage through
`project.working_space`. Omission, null or explicit 8-bit encoded keeps the existing
byte renderer. Other modes retain working pixels through generated sources,
recursive sequences, saved effects, layers and transitions. Sequential timelines
use a transient arrangement without changing saved clips. Preview and render
delivery use ordered dither; H.264 converts directly to BT.709 at the final store.
Shared scene caches include the context, and active buffer estimates charge wide
frames and recursive children under the unchanged 1 GiB payload bound.

Independent f64 references pass all 27 saved-timeline cases (324 frames), including
all nondefault modes, four transitions, grades/opacity, generated/nested pictures,
frame/range previews, actual H.264 encoder input and PNG delivery. Both platforms
report zero observed channel differences. The registered banding fixture adds a
1,024-frame temporal ramp and 33 frames of a 256-level spatial gradient through
a grade and saved opacity fade. Linear16 retains 1,024 distinct temporal tile means
and every spatial level in every tested frame, with no added plateau and exact
reference bytes. Encoded and linear brightness differ by design; this is bounded
precision evidence, not a subjective quality or source-detail claim.

Windows/Linux reports agree exactly. Fifteen strict quick suites pass in
360/235 seconds, followed by the separately registered banding check on both.
Rust tests (261/260), all-target lint and formatting pass. Saved-history tests
cover schema promotion, semantic receipts, retry, undo, restore and clearing.
[Evidence](../verification/working-timelines-2026-10-13.json) records inputs and bounds.

The previous `63eb1c7` checkpoint shipped: its gate passed 22 fixtures plus Rust,
reused 13 unchanged passes and deferred 47 in 186 seconds without failures/skips.
Its background run has passed direct sources, transcription, color and
acceleration; the remaining work is still running and must be checked forward.
This checkpoint needs its own ship gate. Broader precise-mode direct/structural/
proxy/queue coverage, the complete default-path quick gate, final placed-track
performance comparison and whole-goal requirement audit remain open. No new
thorough milestone, stage-six completion, throughput or points claim.

## 13 October 2026: precise prepared scene frames

The library now prepares complete scene frames in straight-linear UNORM16,
sharing original input validation, exact scene clocks, expressions, geometry and
PCM soundtracks with the default path. Held images, binary mattes, graphics,
tiles, fractional opacity, ordered effects, spatial masks and shutter samples
retain wide pixels. 3D planes share the existing intersection/depth code and
preserve the declared encoded-color Lambert response continuously. Static
prefix caching does not mistake matching byte controls for identical wide frames.

Independent Fraction/Decimal/f64 references cover 36 cases, 214 frames
and 91,050 pixels on each platform, with zero observed differences and matching
Windows/Linux numerical reports. The declared final-channel tolerance is two
UNORM16 codes. Nine strict quick fixtures pass on Windows/Linux
(432/284 seconds), plus 260/259 Rust tests, all-target lint and formatting.
A mutation test confirms prepared image/LUT/PCM data stay pinned while full
publication verification rejects changed content. [Evidence](../verification/working-scene-frames-2026-10-13.json)
records the exact sources, checks and bounds. Payload and frame-buffer estimates
remain separate from process RSS and a future complete render-plan charge.

The previous `bd51b0c` checkpoint shipped to main: its gate passed five fixtures
plus Rust, reused 26 unchanged passes and deferred 50 fixtures to the background
in 194 seconds, with no failures/skips. This checkpoint still needs its own ship
gate. Ordinary agent commands retain the existing renderer; saved precision
settings, generated/nested track wiring, final output conversion, the complete
stage-six gate and final two-plan performance/requirements audit remain open.
No points, throughput improvement or new thorough milestone is claimed.

## 13 October 2026: precise working-layer frames

The library layer compositor now draws straight-linear working images through
source masks, integer transforms, filtered spatial mapping and animated opacity
onto transparent or opaque working canvases. Filtered taps retain associated
color and coverage through blending, with one final UNORM16 store. It shares
validated geometry, clocks and destination bounds with the existing renderer;
the encoded default keeps its byte arithmetic. Image offsets, anchors, fitting,
mirroring, viewports and stabilization compensation retain their established meanings.

An independent Decimal/Fraction/f64 oracle covers 52 frame cases and 27,742 pixels
per platform. Observed differences are zero, and Windows/Linux reports match.
A 4,096-level graded layer gradient retains every level with alpha 5/65535, below
one byte; this is a component check, not the final saved-timeline banding gate.
Nine strict quick regressions pass on Windows/Linux (257/168 seconds), alongside
259/258 Rust tests, all-target lint and formatting. [Evidence](../verification/working-layer-frames-2026-10-13.json)
records the source hashes, cases, bounds and reports. Source/destination pixel
buffers share a 1 GiB bound; full render-plan accounting remains with the caller.

This checkpoint needs its ship gate. Agent commands still use the existing render
path. Saved settings, complete scenes and 3D planes, generated/nested/track frames,
delivery-only conversion, stage-six acceptance and final performance/requirements
audits remain open. No new points, throughput or thorough milestone claim.

## 13 October 2026: generated-scene stage-five full gate

The frozen 1b7f269 checkout passed every one of its 78 registered quick fixtures
in 2,792 seconds, with no failures, skips, reuse or deferrals. Its isolated build
and 255 Rust tests also pass. The report's fixture set matches the verifier in that
commit and the tested executable reports that unchanged source commit. Recording
passed its quick capture run on the first attempt. [Evidence](../verification/generated-scenes-stage5-gate-2026-10-13.json)
records the report/log/build hashes, exact fixture set and supporting migration,
caption, resource and fresh-agent evidence. The temporary verification checkout
was archived after its report and logs were preserved externally.

This closes the stage-five correctness gate. It does not refresh sustained
long-form or thorough evidence, measure the final placed-track A/B, or complete
stage six. No points change; PROGRESS.md keeps its 338e114 thorough milestone.

The preceding effect component and README cleanup shipped through e82ca71: 17 gate
fixtures plus Rust passed, 13 passes were reused and 50 fixtures deferred, in
169 seconds. Remote main was verified at that commit. Background verification
continues; status reports no unresolved failure. The README remains a concise
workflow overview with licensing and provenance records intact.

## 13 October 2026: concise product overview

The README now introduces Cutbolt through footage-editing workflows, a source
installation quickstart and an example agent request. Detailed feature contracts,
verification reports and development plans remain linked rather than reproduced
as a checklist. Obsolete status paragraphs and machine-specific checkout notes
were removed. Public wording focuses on the project's own capabilities; licensing,
dependency attribution and research/publication records remain intact.

All 18 local README links resolve. This documentation change adds no features,
coverage points or verification milestone. The working-effects checkpoint 8a69780
and this cleanup are awaiting the normal ship gate together; the full stage-five
quick check remains active in its frozen checkout. PROGRESS.md retains its last
thorough evidence.

## 13 October 2026: precise effect and property components

Validated library effect stacks now retain floating-point linear RGB and coverage
until their UNORM16 store. HSL selection, LUT sampling and keys use continuous
encoded sRGB; animated controls keep their fractional values. Exact rational curve
sampling can scale opacity before rounding. Existing byte processing keeps its
original rules. Project and scene commands do not expose this precise path yet.

Independent references cover 43,408 pixels across ordered effects and a soft-key
ramp, plus 6,207 curve samples per platform. Observed channel and continuous-curve
errors are zero. Both the opacity and key ramps retain 4,096 distinct coverage
levels; this is component evidence, not the rendered grade/fade acceptance gate.
Windows and Linux reports match, including numerical and complete response hashes.
Rust tests pass (259/258), all-target lint and formatting pass, and nine relevant
strict quick fixtures pass on each platform (169/100 seconds). A reporting-only
follow-up also passes on both systems. [Evidence](../verification/working-effects-components-2026-10-13.json)
records source hashes, oracle bounds and the corrected rejection assertion.

The prior arithmetic checkpoint 13727d1 shipped to main: four gate fixtures plus
Rust, 11 reused and 64 deferred in 197 seconds. Its background run waits for the
frozen stage-five full quick gate, which is still active. These new changes need
their own ship gate. Renderer integration, saved settings, the stage-six exit and
final requirements/performance audit remain open. No new points, speed or thorough
claim; PROGRESS.md retains the verified 338e114 milestone.

## 13 October 2026: linear working-color arithmetic foundation

The library now stores straight linear SDR pixels as UNORM16. Transparent normal,
multiply and screen source-over retain alpha/opacity/mask products until the final
store. Associated interpolation excludes hidden color. Transfer encoding and a
canvas-fixed 8 by 8 ordered dither are separate delivery operations. Project and
scene rendering still follow the existing default path; working_space is not exposed.

An independent Python f64 fixture compares 110,304 operation cases per platform,
including every legal premultiplied byte-channel/alpha pair under sRGB and BT.709.
Another 131,072 delivery samples retain all 1,024 distinct ramp tile means per transfer,
within 1/128 delivery code of the quantized linear input. Working-operation errors
are zero except interpolation half ties (at most one UNORM16 code); delivery is exact.
Windows/Linux responses are identical. Rust tests pass (258/257), formatting and
all-target lint pass, and strict quick color plus working_color pass on both systems.
[Evidence](../verification/working-color-foundation-2026-10-13.json) records the initial
adapter-build and unit-expectation corrections. [The contract](WORKING_COLOR.md)
distinguishes this arithmetic ramp from the required timeline grade/fade banding gate.

The prior production checkpoint 1b7f269 shipped to main: 21 gate fixture passes plus
Rust, five reused and 52 deferred in 182 seconds. Its full stage-five quick run is
active in a frozen checkout. This foundation's commit still needs its own ship gate.
Renderer integration, saved settings, precise generated/nested pictures, the stage-six
exit and final requirements/performance audit remain open. No points, HDR, speed,
new rendering-mode or thorough claim; PROGRESS.md keeps the verified 338e114 milestone.

## 13 October 2026: production titles and captions use generated scenes

Production picture stages now validate and retain editable recipes. Caption stages
prepare generated window edits. The cut combines these with its mixed audio snapshot
and reconciles source or placement changes in one saved revision. Representation keys
distinguish old compiled receipts; old assets and history survive. Immutable workspace
documents carry scene-rich snapshots and operation batches through the existing limits.

Windows/Linux production fixtures pass (51/38 seconds), retaining template, cue-clock,
source-change, selective reuse, transition and mix checks. Both also migrate actual
cuts and receipts made by the older project-owned coordinator and 4bf1191 engine:
357 frames and 685,440 stereo sample frames match per platform. These two comparisons
use silent PCM; existing mix tests and separate generated-source audio evidence retain
nonzero coverage. Repeat builds reuse every active stage; a lost cut receipt adds no
revision, and old files/revisions survive. [Production evidence](../verification/generated-production-2026-10-13.json)
records identities, clean final runs and three external harness corrections.

The 918ad9b checkpoint shipped to main: nine gate fixture passes plus Rust, one reuse,
68 deferred in 197 seconds; remote main was independently confirmed. Its background
is pending. The 0d953da background completed: five passes, zero failures, 57 superseded
skips, zero unstarted in 1,647 seconds. Stage-five full quick, stage six and the final
requirement/performance audit remain open. No companion-inference, human-review,
long-export, speed, points or thorough milestone claim; PROGRESS.md retains 338e114.

## 13 October 2026: generated caption skills and client schema repair

The caption and talking-head recipes now attach editable scene operations from a
JSON proposal. Scripted workflows still use 14 editing calls and compare their
final RGB/PCM against the compiled reference; no caption movie is created by the
workflow. Windows/Linux passed 255/254 Rust tests and all three affected strict
quick fixtures (skills, integration/MCP, agent costs) in 46/30 seconds. Both skill
files pass the skill validator; source copies match across platforms.

A fresh plugin-only model run found an interface bug missed by the old replay:
the engine accepted operation-file references, but its dedicated MCP tool schema
allowed arrays only. The agent recovered in 16 calls, with correct output. Workspace
MCP listings now describe the reference, and skill tests validate every request
against the advertised schema. The unchanged-prompt rerun uses 15 calls, no failures
or schema lookups, and 33,441 peak input tokens (323,339 cumulative with cache reads).
All 20 independent output checks pass; the delivered sheet was inspected. Both
attempts and separate preflight/harness corrections are retained in
[workflow evidence](../verification/generated-caption-skills-2026-10-13.json).

The preceding 0d953da shipment passed four gate fixtures plus Rust, reused 12 and
deferred 62 in 196 seconds; remote main was independently confirmed. Its background
is pending. The 2ae9be2 background finished: 12 passes, zero failures, 49 superseded
skips, zero unstarted in 2,198 seconds. Production migration, stage-five full quick,
stage six and the final requirement/performance audit remain open. No new points,
repeatability or thorough milestone claim; PROGRESS.md retains 338e114 evidence.

## 13 October 2026: repair shorthand placement oracle

The 9e048b6 push gate stopped with 21 fixture passes and one `scene_short`
failure in 172 seconds; nothing was pushed. Its graphics placement check still
expected a compiled `asset` after the earlier generated-clip migration.

The fixture now requires the saved scene recipe and absence of a compiled movie,
renders the saved timeline, and compares every output pixel with the separately
compiled transparent oracle independently flattened onto black. Exact PCM,
raw-alpha/full-scene, fractional-clock, source-preservation and retry checks remain.
Windows and Linux focused checks passed in 6/5 seconds; [shorthand evidence](../verification/generated-shorthand-2026-10-13.json)
records the failure and repair. No production code changed. The caption commit
and this fix still require a successful ship; no new points or stage exit.

## 13 October 2026: generated caption edit documents

`captions.render` now accepts `mode: "generated"`: it publishes a JSON proposal
containing bounded scene clips and a small receipt pointing to its operations.
The existing compiled default stays compatible. The planner keeps the same exact
caption windows and trims the final placed scene to requested coverage. Before
publication, the command validates the whole edit against the supplied project,
checks the existing transaction/document bounds and fully re-hashes source files.
The normal session command applies it with revision checks, retries and undo.

Windows/Linux passed 255/254 Rust tests and all 13 affected strict quick fixtures
(254/138 seconds), with zero failures or skips. Both compared 1,805 frames and
3,368,488 stereo sample frames exactly with an older 4bf1191 engine, including
nonzero starts and NTSC padding. Actual old compiled-job receipts replayed in
separate legacy queues. Running cancellation, changed fonts, reserved outputs,
file-reference edits and scratch cleanup passed; synchronous generated preparation
also passed with unavailable codec executables. [Caption evidence](../verification/generated-captions-2026-10-13.json)
records the harness corrections and a restored pre-existing command comment;
both final source copies subsequently passed lint, MCP tests and cost replays.

The memory checkpoint 2ae9be2 was pushed and independently confirmed on remote
main. Its gate passed five fixtures plus Rust, reused 12 and deferred 61 in 197
seconds; its background remains pending. The older 61b5397 background finished
with 13 passes, zero failures and 48 superseded skips in 2,664 seconds. Default
skill and production-title/caption workflow migration, stage-five full quick,
stage six and final requirement/performance audits remain open. No new points,
long-export or fresh-agent claim; PROGRESS.md keeps the 338e114 thorough evidence.

## 13 October 2026: bound prepared caption-scene memory

Generated sources now retain one RGB value for uniform cached planes and an exact
sample count for silent PCM. Dense pictures and nonzero audio keep their original
buffers. Source pins, cached-layer work charges, clocks, scene caps and the 1 GiB
shared retained-payload bound are unchanged. Zero-valued external WAV dependencies
still invalidate cache hits when changed.

Windows/Linux passed 255/254 Rust tests, formatting, warnings-denied lint,
all-target builds and all 14 affected strict quick fixtures (301/154 seconds,
zero failures or skips). Each platform also matched the older 4bf1191 scene
renderer on 110 frames and 211,200 stereo sample frames, including trimmed windows,
uniform alpha, dense pictures and silence. [Resource evidence](../verification/generated-scene-resources-2026-10-13.json)
records source hashes, both old-engine identities and external report hashes.

On the same ten-minute HD caption project, retained payload fell from 893,800,160
to 32,104,520 bytes; sampled engine peak RSS fell from 799,469,568 to 64,557,056
bytes. The twenty-minute plan previously exceeded the 1 GiB bound; it now passes
with 64,209,520 retained bytes and 94,769,152 bytes peak RSS. These are planning
measurements under uncontrolled concurrent load, not a full twenty-minute export
or a speed benchmark. No general scene eviction cache is claimed.

The preceding 61b5397 shipment passed its gate and was independently confirmed on
remote main. Older d04a362/c25f308 backgrounds are terminal with 4/5 passes, zero
failures and 60/58 superseded skips; the 61b5397 background is still pending.
Caption and production-title migration, the complete stage-five quick gate,
stage six and final requirement/performance audits remain open. No new points or
thorough claim; PROGRESS.md retains the 338e114 milestone evidence.

## 13 October 2026: complete stage-four correctness gate

A frozen, clean 73e2b2a checkout completed all 77 strict quick fixtures in 2,930
seconds, with zero failures, skips, reuse or unstarted checks. Recording passed
in 44 seconds and transcription in 771 seconds. The isolated all-target build
and every implementation hash match the native-only renderer checkpoint. Paired
with the recorded Windows/Linux scene/integer layering oracles, structural
property checks and compatibility suites, this closes the declared stage-four
correctness exit. [Full quick evidence](../verification/stage4-full-quick-2026-10-13.json)
identifies the frozen commit and retained reports; it does not cover later
generated-clip changes or replace the last thorough milestone. The completed
managed verification checkout was archived after its processes ended.

The transcription test fix c25f308 was pushed successfully and its remote main
identity independently confirmed. Its gate passed six fixtures (plus Rust),
reused nine passes and deferred 63; zero failures. Its background and the older
d04a362 background remain pending. Stage 5 now needs bounded long-caption resource
handling and caption/production-title migration; stage 6 and the complete-plan
and before/after placed-footage performance audits remain open. No progress
points or speed claim; PROGRESS.md retains 338e114.

## 13 October 2026: pin transcription cleanup test identities

A 4bf1191 background finished with two passes, one transcription failure and 55
superseded skips. Its final guard scan reported two live processes using saved PID
namespace numbers. An original controlled probe reproduced a false positive:
a later unrelated namespace reused an exited namespace's number. The historical
processes had already exited when inspected, so that log cannot prove their
identity or attribute the original failure conclusively.

The fixture now holds namespace descriptors from live supervisors/workers through
the final scan. This prevents identity reuse while still checking every descendant,
including detached processes without a project path in their command. Both native
cancellation paths use the same check; request rejections are covered before input.
Production transcription code is unchanged.

All 254 Rust tests and the complete pinned transcription suite pass (805 seconds,
zero skips/reuse/failures). A standalone guard checks eleven namespaces; two parallel
guards check another 22. Positive controls detect live owned processes and detached
children, preserve a concurrent unrelated namespace, and prevent identity reuse
during 32 replacement namespace creations. The verifier reports no unresolved
failures. [Investigation and evidence](../verification/transcription-namespace-lifetime-2026-10-13.json)
record the exact source identities and the limit on historical attribution.

The d04a362 graphics shipment succeeded and its main-branch push was independently
confirmed. Its background and the frozen stage-four full quick run remain live;
this fix's shipment/background also need terminal audits. Candidate generated
1080p caption-window planning retained 893,800,160 bytes at ten minutes and hit
the shared 1 GiB bound at twenty minutes. Resource handling must be corrected
before migrating long caption workflows. Stage 5, stage 6 and the final plan audit
remain open. No points or new thorough claim; PROGRESS.md retains 338e114.

## 13 October 2026: place graphics as saved scene clips

`graphics.place` now instantiates and pins a scene, then saves its native clip in
one optimistic edit. No codec process or intermediate movie is required. Request
serialization stays stable so actual older compiled receipts replay exactly,
including after undo; their existing files remain part of saved history.

Windows passed 254 Rust tests and Linux 253, with formatting and warnings-denied
lint. Eight targeted suites pass on each platform (125 and 83 seconds), including
graphics placement, generated sources, templates, skills, integration/MCP and
the agent-cost replay. Explicit previous-engine receipt tests pass on both systems.
Every picture and stereo sample matches the separately compiled reference, with
70 frames and 112,016 stereo sample frames across integer/fractional clocks.
Cancellation with a write-locked store, concurrent edits, source failures, bounds
and history checks preserve their contracts. The title still takes two calls and
775 SDK sent bytes, with no schema lookup. [Evidence](../verification/generated-graphics-2026-10-13.json)
records the identities, measurements and corrected test-launch configuration.

The 73e2b2a background finished with 20 passes, zero failures and 39 superseded
skips. Its frozen full stage-4 quick check is now running. The 4bf1191 shipment
pushed successfully; its background and this commit's shipment/background still
require their terminal audits. Caption and production-title migration remain in
stage 5. No points, new thorough claim or stage exit; PROGRESS.md retains 338e114.

## 13 October 2026: generated scene sources in the native timeline

Track clips now save a scene as their third exclusive source. Workspace document
references resolve to a pinned recipe before saving; later authoring-file edits do
not change old revisions. The native compositor samples scene pictures directly,
including transparency, source trims, child sequences, saved clip properties and
proxy previews. Scene audio uses exact PCM windows on audio tracks. Identical
recipes share bounded prepared resources across the whole export and its chunks.

Windows passed 254 Rust tests and Linux 253, with formatting and warnings-denied
lint. Thirteen targeted suites passed on each platform (350
and 186 seconds). Review then corrected empty media-ID
handling in static checks and text edits. Four final suites, including generated
sources, transcripts, the integration/MCP checks and agent ergonomics, passed on
both systems (59 and 38 seconds).
The fixture compares exact pictures and PCM with independently compiled scenes,
including multiple render chunks, cache invalidation, queued export and undo.
The document fixture also caught and fixed response metadata that broke the next
strict project input. [Evidence](../verification/generated-clips-core-2026-10-13.json)
records source identities, the exact test scopes and development failures.

The 1486cd7 background finished with 16 passes, zero failures and 51 explicit
superseded skips. The 73e2b2a shipment pushed successfully; its background and the
frozen complete stage-4 quick gate still require their terminal audit. This commit's
shipment/background must also be checked. Caption, graphics-placement and
production-title migration remain next within stage 5. No points, stage exit or
new thorough claim; PROGRESS.md retains the 338e114 milestone evidence.

## 13 October 2026: remove the former timeline video graphs

The root and nested timeline paths now always use the ordered native frame stack.
The old FFmpeg video graph compiler, legacy decoder scheduler and private A/B
selector are deleted. Audio graphs, exact audio transitions and bounded decoder/
encoder transport remain. The independent overlay reference test now exercises
the production transform/opacity sugar. Plan reports contain the native stack;
obsolete empty base/layer fields are removed.

Before removal, the legacy overlay/track/transition/sequence fixtures passed on
Windows (104 seconds) and Linux (56 seconds), against the same independent
references as the native path. After removal, 254 Windows and 253 Linux Rust
tests, formatting and warnings-denied lint pass. Eleven targeted media suites
pass on each system, alongside the scene, spatial, compositing and tracking
fixtures covering the plan's named compatibility requirements. This is bounded
correctness evidence, with no speed claim. [Evidence](../verification/native-only-timeline-2026-10-13.json)
records source identities, test results and the stage-4 requirement audit.

The 3f853c0 background finished with eight passes, zero failures and 56 explicit
superseded skips. The 1486cd7 background and this commit's shipment/background
must still be checked. Stage 4 awaits the full frozen quick gate. Documentation
also now acknowledges the already completed f13453d full gate for stage 2;
the historical automatic-preparation checkpoint is preserved. No points or new
thorough claim; PROGRESS.md retains the 338e114 milestone evidence.

## 13 October 2026: saved spatial properties on native clips

Native video clips and sequence instances now save transform, opacity, rectangle
mask and blend properties alongside their ordered pixel effects. The shared scene
sampler evaluates source-clock curves per frame. Duplicate owners are rejected.
Legacy overlay placement is normalized to explicit box-floor transform and
byte-alpha opacity sugar, preserving its crop and rounding. Proxy geometry keeps
original-canvas coordinates and accounts for its temporary buffers in the existing
1 GiB frame bound. Lower tracks remain available whenever a property can expose them.

Windows passed 254 Rust tests and all seven targeted media fixtures in 314 seconds;
Linux passed 253 Rust tests and the same seven fixtures in 152 seconds. Formatting
and lint checks passed. Direct H.264 and FFV1 properties match multi-layer scene
oracles exactly, including PIP, keyed PIP, animated spatial mapping and feathered
reveals, nested boundaries, transitions, trims/slips/splits, previews, proxy output
and queued renders. Independent integer blend equations and fractional-alpha
legacy sugar checks pass. Final schema/MCP tests pass on both platforms; three
Windows interface fixtures pass in 50 seconds. The agent-cost replay remains a
scripted regression check. [Evidence](../verification/clip-properties-2026-10-13.json)
records identities, corrected test/schema issues and precise remaining scope.

Prior backgrounds 00c8d70 and ef5c98b finished with zero failures; their 48 and 61
superseded checks are skips, not passes. The current commit's shipment/background
must be checked after shipping. Stage 4 remains open for the restriction audit,
legacy-graph removal and full quick exit. No new points or thorough claims;
PROGRESS.md retains the 338e114 milestone evidence.

## 13 October 2026: complete the frozen stage-3 verification gate

The clean f13453d verification checkout finished all 76 stages of its complete
strict quick run: no failures, skips, reused passes or unstarted fixtures, in
2,905 seconds. Recording passed in 44 seconds. Together with the previously
recorded Windows/Linux pixel-effect fixtures, Rust and lint checks, this satisfies
the stage-3 exit. [Full-gate evidence](../verification/stage3-full-quick-2026-10-13.json)
identifies the exact frozen commit and retained report/log hashes. The run's
agent-cost section remains a scripted replay, not a fresh-agent result.

Both verification processes finished and the clean managed checkout is archived;
the original evidence and isolated build are retained externally. The
338e114 thorough milestone evidence remains unchanged. No points or stage-4
completion are claimed. The later ef5c98b render-invariant fixes are pushed to main
after a gate with seven passes, five reused checks and 65 deferred fixtures. Those
background results must still be audited independently, as must this evidence-only
commit's shipment results.

## 13 October 2026: whole-export LUT bound and transition recipe consistency

Long native renders now share one retained LUT pool across all render chunks,
closing a gap where each chunk could independently consume the documented 128 MiB
limit. Chunk summaries expose only the shared allocation totals; internal graphs
remain omitted. Reference and range/delivery planning use the same shared context.
Video transitions spanning source-continuous split fragments now reject differing
effect/placement recipes rather than silently rendering an endpoint's recipe across
those fragments. Removing the transition, editing the fragments and restoring it
within one atomic batch retains the existing intermediate-validity rule.

[Targeted evidence](../verification/render-invariants-2026-10-13.json): 253 Windows
and 252 Linux Rust tests and warnings-denied lint pass. Six suites pass on each
platform: clip effects, track edits, transitions, sequences, large imports and
render failure handling. All 259 compared source, fixture, build-input and verifier
files are byte-identical. A 65-cut, two-chunk case proves shared two-table allocation
and exact scene-reference pixels through both reference render and range delivery.
The transaction test checks rejection without mutation and successful matching
fragment updates; existing split, transition and resource-budget tests still pass.

The initial test runs found two test assumptions to correct: intermediate edits
must remain valid, and chunk graphs are intentionally omitted from plan responses.
The final runs use a valid transaction and the new compact allocation summaries.
These are fixes within the partial stage-4 renderer, not completion of structural
clip properties, generated clips or precise working color. No points, speed claim
or full-thorough evidence change. The 295ee83 background run finished 19 passes,
no failures and 50 explicit superseded skips; descendant verification and the
frozen f13453d full quick run remain separate. This commit's shipment gate and
background checks must be audited after commit and any failures fixed forward.

## 13 October 2026: nested clip effects with complete saved-catalog checks

Video clips inside child definitions and video sequence instances now accept the
shared pixel-effect stack. Child clips and instances retain their own source clocks;
each instance processes the child's composited RGB8 frame. The first effect anywhere
in the saved sequence catalog upgrades the new revision to schema 2. Definition
diffs, retry/undo/restore and direct/transitive parent locks keep their existing
semantics. Cache dependency checks now include LUTs throughout the saved catalog,
including unused definitions; used child LUTs also remain publication sources.

[Targeted evidence](../verification/nested-effects-2026-10-13.json): all 252 Windows
and 251 Linux Rust tests and warnings-denied lint pass. Five suites pass on each
platform: clip effects, native layers, sequences, multicamera and cached previews.
All 259 compared source, fixture, build-input and verifier files are byte-identical.
The clip-effect fixture adds four zero-tolerance renders (24 frames), using separate
scene references at each nested boundary, plus nested frame/range previews, split
clocks, cache miss/hit equality and changed-LUT rejection before publication.

This remains partial stage 4: spatial/opacity/mask/blend properties and exact legacy
overlay sugar are open, as are stages 5-6. Child gaps remain opaque black before
instance effects. No speed claim, points or full-thorough evidence change. The
295ee83 layer checkpoint is pushed after a passing gate; its 69 deferred checks and
the separate frozen f13453d full quick run remain active. This checkpoint's shipment
gate and deferred checks must also be audited and failures fixed forward.

## 13 October 2026: ordered native layers and retained key transparency

Native track pictures now use an ordered Rust frame stream, including recursively
rendered child sequences. Chroma-key alpha reveals lower tracks. Opaque full-frame
clips retain a direct frame path and omit hidden lower render windows. Transitions
combine endpoint views over the same lower backdrop with the existing integer
equations. Legacy crop, shrink and opacity rounding remain unchanged; keyed shrink
uses associated-color box averaging. The former nested FFmpeg video graphs remain
available as an internal A/B oracle during stage-4 implementation.

[Targeted evidence](../verification/native-layers-2026-10-13.json): 251 Windows and
250 Linux Rust tests and warnings-denied lint pass. The final default implementation
passes five Windows and seven Linux suites. An earlier opt-in run also passed the
five Windows track, overlay, transition, sequence and clip-effect suites; it preceded
the default switch and grade-table acceleration. All 259 compared source, fixture,
build-input and verifier files are byte-identical between the final working trees.
The new original fixture checks eight cases and 96 frames with zero RGB tolerance,
multi-layer scene and independent integer references, previews, ranges, nested
direct pictures and complete/partial occlusion of render decoder windows.

This is partial stage 4. Saved spatial/opacity/mask/blend properties, legacy overlay
sugar and nested effect editing remain open, as do stages 5-6. Source inspection and
publication identity checks still include hidden media. No points, speed claim or
full-thorough evidence change. The preceding 4020bf1 shipment finished all 60 deferred
checks with no failures or skips, including recording. The frozen f13453d stage-3
complete quick check has started. This checkpoint's own shipment gate and deferred
checks must be audited after commit and failures fixed forward.

## 13 October 2026: shared single-frame layer compositor prerequisite

Scene property sampling and pixel composition now live in `layer_composite`, with
borrowed recipes, a prepared curve sampler and one-frame drawing onto a supplied
backdrop. The scene renderer uses this shared path. The sampler accepts exact
owner-clock times without building a duration-sized table, so the upcoming native
clip stack can use the same transform, mask, key and blend arithmetic. Scene
expression overrides still apply before spatial mapping. Legacy overlay rounding
remains in its existing path.

[Targeted evidence](../verification/shared-layer-2026-10-13.json): all 251 Windows
and 250 Linux Rust tests and warnings-denied lint pass. Eleven targeted suites pass
on each platform: scenes, animation, compositing, easing, spatial, grading,
selection, keying, expressions, temporal and clip effects. All 257 compared source,
fixture, build-input and verifier files are byte-identical across the two working
checkouts. New tests cover random-access samples through a two-hour source,
expression mapping order and the fractional-alpha rounding difference. Linux's
first fixture invocation selected system Python without psutil; rerunning only the
fixtures with the already prepared environment passed.

This is an internal stage-4 prerequisite, not acceptance of native spatial effects
or lower-track transparency. Stages 4-6 remain open. No points or milestone evidence
change. The frozen f13453d stage-3 complete quick check remains queued behind active
verification. This checkpoint's shipment gate and deferred results must be audited
after commit and any failures fixed forward.

## 13 October 2026: saved source-clock clip pixel effects

Native asset video clips now save up to eight ordered grade, selective-grade, LUT or
chroma-key recipes through `tracks.edit clip_effects`. Schema 2 is introduced only in
the new revision that first carries effects; version-1 snapshots and prior revisions
are preserved. Diffs, retries, undo, restore and locked/audio/nested rejection have
explicit tests. An older external engine rejects schema 2 with `UNSUPPORTED_SCHEMA`.

The native compositor uses the shared scene processor on decoded frames before
transition mixing and overlay crop/shrink. Curves use source time without a
whole-duration sample table. All decoder branches share bounded LUT resources;
render publications and preview-cache hits verify the table files. Tests caught and
fixed an incorrect interpretation of the processor's unchanged-pixel result and a
single-frame preview shortcut that omitted effects.

[Targeted evidence](../verification/clip-effects-2026-10-13.json): 249 Windows and
248 Linux Rust tests, warnings-denied lint, eight Windows and five Linux fixture
suites pass. The new fixture compares 29 reference renders (186 frames) with zero
RGB tolerance, including direct H.264, every pixel-effect type, animated masks/keys,
slipped/split clips, transitions and cropped overlays. It also checks MCP edits,
previews, proxies, range/queued exports, H.264 equality against scene output and
changed-LUT cache rejection. The compared source files are byte-identical between
the Windows and Linux working checkouts; Linux's older checkout commit alone does
not identify the tested implementation.

This is stage-3 pixel behavior: key coverage is flattened onto black within the
clip, preserving the existing track visibility rule. Generalized transparency,
spatial properties and nested effects remain stage 4; generated clips and the
optional precise linear-light path remain stages 5-6. See [the contract](CLIP_EFFECTS.md).
No v2 points, long-source performance or new full-thorough evidence are claimed.
The previous eabf014 background verification completed with all 44 deferred fixtures
passing, including recording. This commit's own foreground and background shipment
checks must be checked after commit and any failures fixed forward.

## 13 October 2026: complete the stage-2 gate and first comparative pilot

The fixed 546cac4 checkout finished its complete strict quick run: 74 stages passed, no
failures, no skips and no reused passes, in 2,924 seconds. Recording passed. Together with
the recorded Windows/Linux automatic-preparation and direct-binding fixtures and Rust/lint
checks, this satisfies stage 2's declared exit. The managed verification checkout is no
longer needed and was queued for archival after both processes finished. The 338e114 full
milestone evidence stays unchanged; short-mode checks do not replace thorough acceptance.

The [fresh-agent pilot](FOOTAGE_BENCHMARK_RESULTS.md) completed all 36 frozen baseline
attempts: Cutbolt 18/18, ordinary FFmpeg 14/18 against the original output oracle. All source,
frozen-material and final-output identities match. Every final CRF setting and AAC target
was checked separately. Failures remain in the denominator: three AAC timing/content
failures and an inset trial with both AAC timing and one extra B-roll frame. The prompt's
320 kb/s wording encouraged attempts to match actual rather than target bitrate; this and
shared temporary-directory use limit the comparison. Opus used fewer calls and less context
with FFmpeg in all three categories. Speed was observed under unequal background load and
is provisional. No broad superiority or draft-G2 adoption is claimed.

Six separately frozen f76b3ad skill follow-ups all passed without tool errors. They are
single attempts, not additional baseline repeats. Inset still used 23/18 calls and
43,870/66,128 peak tokens for Opus/Sonnet, with two/nine schema lookups. Native clip effects
and later stages stay in scope, with remaining discovery costs measured explicitly.

The shared scene-LUT prerequisite a9969bd is pushed to main. Its shipment gate passed five
stages and reused 19 unchanged passes; 51 deferred stages are running in the background and
still require terminal review. This documentation/report update needs its own ship check.
No editing points or generated milestone evidence change.

## 13 October 2026: shared LUT effects for the scene reference

Stage 3 requires native clip effects to match a scene reference, but scene layers previously
had no LUT effect. They now accept ordered identity-bound 1D/3D `.cube` tables alongside
grades and keys. The shared processor keeps floating-point colors between effects, preserves
alpha, and applies LUTs before spatial filtering. Identical file/interpolation declarations
share a loaded table. Retained table allocations are bounded at 128 MiB per render, with
8 MiB input files and one additional bounded parsing allocation. Movie and still publication
fully re-hash LUT sources; conflicting table identities reject. Existing scenes without LUTs
keep their report shape and processing behavior.

[Targeted evidence](../verification/scene-luts-2026-10-13.json) records six checks and 75
decoded frames on each platform, covering all interpolation modes, clipping/domain bounds,
ordered and animated grades, keys, premultiplied alpha, static/moving layers, bilinear spatial
filtering, MCP schemas/path-only identities and queued rendering. The Fraction/60-digit
Decimal reference permits at most one RGB code value; every case's decoded digest matches
between Windows and Linux. Seven invalid recipes publish nothing and preserve sources. Two
new Rust tests cover allocation/deduplication, encoded ties, optimized/uncached equality and
same-size table changes before publication. All 246 Windows / 245 Linux Rust tests, all-target
lint and ten affected verifier fixtures per platform pass. Early fixture/setup mistakes are
retained in the evidence notes.

This is a prerequisite, not completion of native clip effects or stage 3. The stage-2 full
quick run is still running. The frozen 36-attempt comparative baseline has just finished;
its final audit and separate revised-skill follow-ups remain open. Shipment f76b3ad finished
with nine passes, zero failures and 27 superseded stages; its successor 4297d1d finished with
35 passes, zero failures and no skipped/unstarted work. No unresolved verifier failure is
currently reported. This new commit's shipment checks still need terminal review. The
338e114 full milestone evidence and all editing points remain unchanged.

## 13 October 2026: preserve frozen benchmark evidence during aggregation

A read-only summary command checks the frozen engine, harness, protocol, originals, prompts
and skill copies before aggregating trials. It retains unsuccessful completed attempts,
reports per-model/task/arm ranges and medians, checks final output identities and records
CRF settings separately from the original pixel/clock auditor. Matching-output Cutbolt AAC
receipts and manually reviewed FFmpeg target settings remain supplemental delivery evidence;
actual AAC bitrate is not equated to its requested target. Incomplete matrices require an
explicit partial-report flag, and reports cannot overwrite existing files.

The command was exercised against 21 completed baseline attempts: identities match, the
two recorded failed outputs remain included, the known two-run trim call median is 12.5,
and every inspected H.264 output declares CRF 18. The default incomplete-matrix call refused
without creating a report. No complete comparative outcome or statistical lead is claimed.
Six revised-skill follow-ups were selected and frozen before model starts, separately from
the unchanged 36-attempt baseline. Their results are still pending.

Shipment 546cac4 is terminal: 26 passed, zero failed, 28 superseded by the newer background
run, none unstarted. Its fixed checkout has started the full stage-2 quick check. Shipment
f76b3ad passed its gate (five ran, 33 reused) and is on main; its deferred checks still need
terminal review. DIRECT_SOURCES now correctly distinguishes the completed 338e114 stage-1
milestone from later unverified work and the unresolved intermittent delivery comparison.
No editing points or milestone evidence change. This commit's shipping checks remain pending.

## 13 October 2026: teach automatic preparation and complete simple footage recipes

The frozen comparative pilot exposed schema discovery and explicit-conversion detours in
ordinary footage tasks. Current skills now explain automatic media.add binding, show a complete
queued MP4 export, and include B-roll/inset placement without changing narration. The original
ready-source talking-head path remains intact. README and agent/installation docs describe the
current behavior. The pilot continues against its earlier frozen copies; these changes do not
replace any failed trial or establish improved fresh-model performance yet.

All 41 JSON examples pass through the compact MCP catalog in eight bounded workflows on
Windows and Linux, with original files preserved. New normalization and B-roll/inset recipes
use five and six scripted calls respectively. Their pre-encoding frame/PCM hashes match an
independently assembled explicit-conversion reference. Initial recipe/fixture errors (default
rate, empty-track creation and dual base/overlay use) were corrected and all cases rerun.
See verification/skills-stage2-2026-10-13.json. All 244 Windows Rust tests pass. Fresh-model
retests remain pending; this commit's shipping gate/deferred result must still be checked.

The earlier 2dbab3c shipment is terminal: 27 passed, one obsolete direct_sources expectation
failed, 28 were superseded, none unstarted. The corrected complete fixture passes on both
platforms and in 546cac4's deferred run. That shipment's other checks and the queued full
stage-2 run still need terminal review. No points or refreshed milestone evidence.

## 13 October 2026: preserve direct rejection while accepting automatic conversion

The 2dbab3c background run exposed an obsolete direct_sources expectation: its stage-1
binding fixture rejected every non-direct file at media.add. Stage 2 intentionally accepts
supported normalization, and the fixture's arbitrary one-second duration instead failed
with INVALID_MEDIA. The fixture now requests an explicit direct binding and still requires
UNSUPPORTED_MEDIA, then checks automatic converted binding and original provenance using
the inspected duration. No engine behavior or comparison tolerance changed.

The complete direct_sources fixture passes on Windows (907 seconds) and Linux (462 seconds),
including all qualified-profile preview, composition, timeline and lifecycle comparisons.
See verification/stage2-direct-bindings-2026-10-13.json. The prior background run continues
its other fixtures; its terminal result and this shipment's checks must still be checked.
Stage 2's full quick run remains pending. No points or refreshed full milestone evidence.

## 13 October 2026: preregistered footage comparison and independent auditor

The first comparative pilot now has an explicit protocol: three footage tasks, Cutbolt's
local plugin against ordinary FFmpeg scripting, two model selections and three repetitions
per pairing (36 fresh trials). Each arm gets identical original MOV inputs and output
requirements. Input/skill/prompt/engine identities are frozen; model outputs are never repaired
by the coordinator. All calls, errors, peak context, cumulative provider input, reported cost
and observed machine load are recorded. Raw profiles, transcripts and media remain external.

The output-only auditor checks every source/frame counter, inset counter, exact video clock,
AAC presentation duration, audio correspondence and original hashes. It accepts all six
hand-authored calibration outputs from the two arms and rejects deliberate frame, audio,
inset and missing-output errors. These ten calibration checks are not model successes.
See docs/FOOTAGE_BENCHMARK.md and verification/footage-benchmark-calibration-2026-10-13.json.

The fresh-agent matrix is running. It will report failures and per-category observations;
no comparative lead, rate-distortion lead, statistical reliability or G2 completion is claimed.
The draft roadmap/gates and all remaining implementation requirements are unchanged. Full
milestone evidence remains at 338e114; no points are awarded. This documentation/harness
checkpoint still requires the ship gate and its deferred verification follow-up.

## 13 October 2026: automatic preparation of saved converted sources

media.add with input_root now retains supported originals and binds either a direct source
or an explicit converted-source recipe to the project canvas/rate. Converted assets save
original provenance; preparation receipts add the verified conversion identity without a
new project revision. Queued exports and background reference renders prepare missing
sources in a cancellable preparing-sources phase. Synchronous misses name the actual asset
and return a runnable preparation ticket, including its created job root and fresh request
ID. Workspace caches remain together even with a narrower input root; explicit configuration
wins. Inspection reports an estimated payload and conversion enforces the configured cap.

Preparing the whole referenced working set before taking shared leases prevents sources
from evicting each other or deadlocking later render chunks. Full original/tool checks still
precede publication. Retry manifests retain original identity, recipe key and decoded digests,
while ignoring rebuilt container bytes and ordering by original source paths. No compatibility
or editing points change; audio-only normalization remains explicitly prepared.

Windows/Linux pass 244/243 Rust tests, strict all-target lint and eight existing fixtures:
conform_cache, queue_recovery, tracks, overlays, transitions, delivery, agent_costs and
integration. The final automatic_prepare fixture passes 11 checks on both systems: VFR,
rotated H.264, HEVC Main10 and ProRes 422 match explicit conform/export decoded frames and
PCM, with one cold conversion encoder and zero warm ones. Transparent ProRes overlays,
saved recipes, complete repair requests, two-source leases, precise eviction errors,
background frame progress, cancellation, workspace defaults and budget/source preservation
are also checked. Initial fixture/schema mistakes and their corrections are recorded in
verification/automatic-prepare-2026-10-13.json, alongside exact source/binary/log identities.

The preceding 9aa89a1 shipment completed all 57 deferred fixtures in 2603 seconds with no
failures, skips or unstarted work, including recording. The new checkpoint still requires
its ship gate and deferred checks; check their terminal results. Stage 2's full quick run
remains pending. Full milestone evidence stays at 338e114 and no points are awarded. The
historical intermittent H.264 mismatch remains unexplained; failure retention stays enabled.
Comparative measurements precede the expensive remaining stages 3-6.

## 13 October 2026: explicit file-backed conversion cache

cache.run now accepts a conform task, with immutable MKV/WAV payloads, a small owned
index, full encoded/decoded verification and cross-process reader leases. Source, recipe,
LUT, selected tool identities and engine producer bind the key. Asset IDs and locations
can change without encoding again. Positive explicit policies support up to 1 TiB and
4096 entries; LRU reservations bound ready plus in-flight encoded bytes. Raw decode
scratch and delivery copies remain separately bounded. Failed work may already have
evicted derived entries. cache.inspect/prune kind conform exposes this family; existing
artifact limits stay unchanged. Workspace defaults and persisted MCP jobs are covered.

Windows/Linux pass 242/241 Rust tests, strict all-target lint and six targeted fixtures.
The new fixture passes 13 checks, including exact RGB/PCM and hidden straight-alpha RGB,
source/recipe/LUT/tool changes, corrupted bytes/metadata/decoded digests, concurrent
processes, LRU/limits, audio-only output and queued compact-MCP work. Counted launches
show one cold encoder, zero warm encoders and one after a changed tool identity.
Six storage tests include cross-process lease exclusion and simulated interrupted
publication recovery. The initial Windows concurrent test exposed a range-lock read;
reading the ownership marker after acquiring the lock fixes it. Final cache-only reruns
on both systems verify the last error-path correction. Exact identities and limitations
are recorded in verification/conform-cache-2026-10-13.json.

This is a stage-2 checkpoint, not its exit: automatic media.add preparation, provenance,
source-preparation phases and PREPARATION_REQUIRED remain pending. Full milestone evidence
stays at 338e114; no points are awarded. The preceding 93c9abb background run was still
active without reported failures when this entry was written. This commit requires the
ship gate and deferred checks afterward; their terminal results must be checked.

## 13 October 2026: agent-cost stage 5 acceptance under the approved token metric

The user clarified the 40,000-token target as maximum context per request. Cumulative provider
input remains visible; historical measurements and excluded trials are unchanged. Trial 07
thus meets the approved 15-call/32,221-peak-token/no-schema exit. The requirement audit tightened
standalone platform boundaries and the router's footage/captions/loudness/delivery wording.
All 35 executable examples remain unchanged and pass on Windows and Linux.

Fresh trial 08 confirms talking head/tutorial with exact 19-tool/six-skill isolation and zero
failed calls or schema lookups. Talking head uses 15 total calls and 32,180 peak input tokens;
cumulative input is 331,682. Handoff recovers five setup errors and finishes using a sequential
timeline. Its original auditor stopped at a tracks-only assumption; a bounded independent
sequential oracle passes the same 21 content/timing/OTIO/source checks without output changes.
The five failed calls and original audit are retained, not excluded from the record.

The delivery skill now routes missing-project setup explicitly. Fresh handoff trial 09 uses
ten calls, two skill loads and no failed calls/schema requests; 21 independent checks and the
actual delivered sheet pass. Talking head/tutorial pass 19/17 checks and visual inspection.
Claude Code 2.1.280/claude-opus-5-5[1m] is recorded with exact source/skill/binary identities.
An initial expired-credential preflight and separate normal-client renewal probe are disclosed
outside workflow measurements. Raw traces/media stay external. No inputs/model outputs were repaired.

Stage 5's listed acceptance is satisfied; verification/agent-cost-stage5-2026-10-13.json maps
requirements to evidence and AGENT_COSTS compares stage-0 counts. This remains bounded
single-model evidence, not a comparative lead or recognition/reliability claim. Direct stages
2-6 and distribution releases remain open. Full milestone evidence stays at 338e114; no editing
points are awarded. These commits require the ship gate and deferred checks afterward.

## 13 October 2026: bounded encoded output for conversion-cache preparation

Explicit media.conform accepts an optional positive max_output_bytes ceiling, also forwarded
by persisted jobs. The limited Matroska encoder streams through a checked sink that never
writes a block beyond the ceiling; WAV uses its exact header/sample size before conversion.
Over-budget work returns structured LIMIT_EXCEEDED, cancels the encoder and removes scratch
without publishing. Existing temporary decoded-window bounds are separate. Legacy requests
retain the original encoding path; decoded RGB/RGBA/PCM equality is checked before publication.
Receipts expose the verified decoded hashes/counts for future content-verified cache entries.

Windows and Linux pass conform, color, integration (including agents.py), agent_ergonomics,
agent_costs and skills; no failures or skips. Rust tests pass 236/235 respectively, clippy
is warning-free, and formatting/material checks pass. Bounded tests cover RGB, fractional and
variable timing, silent picture, exact WAV size, alpha with display geometry, direct/queued
failures, source preservation and partial-output cleanup. See the source/binary identities and
scope in verification/conform-budget-2026-10-13.json. An initial Windows build collided with a
fixture holding the executable; checks were rerun using the verifier's copied engine. An
initial targeted invocation used the obsolete agents fixture name; integration ran the actual
agents.py checks successfully in the corrected selection.

The previous e668c16 shipment completed all 54 deferred checks, with zero failures, skips or
unstarted fixtures, including recording and direct_sources. This new commit still needs its
ship gate and deferred follow-up. The historical H.264 mismatch remains unexplained; retention
stays enabled. Automatic cached conversion, provenance and preparing-source phases remain
open. Full milestone evidence stays at 338e114; no points, G2 or plan scope changes.

## 12 October 2026: explicit display rotation and sample-aspect normalization

SDR conform accepts an explicit `source.geometry.fit` policy: contain, cover or stretch.
Canonical quarter-turn matrices and fixed positive rational SAR are interpreted with exact
integer coordinates. Receipts disclose the interpretation, fitting, rounding and padding.
Opaque padding is black; straight-alpha padding is transparent black. RGB beneath zero alpha
is preserved. The mapping stays bounded by the output canvas, including extreme SAR values.
Missing policy retains legacy resizing and rejection rules. Explicit `media.prepare` proposes
an oriented contain canvas; automatic cached preparation and the rest of stage 2 remain open.

Windows and Linux pass cargo test (236/235 tests), warning-free clippy and the targeted color,
conform, remapping and agent_costs fixtures (four passes each, no skips or failures). The color
fixture now includes 44 independently checked geometry renders, exact PCM/alpha, legacy resize
equality, explicit preparation and five invalid cases with source/output preservation. Rust
tests additionally reject changing decoded geometry, malformed metadata and excessive bounds.
The first bounds test used an already-unsupported 4096x2160 source; it was corrected to remain
inside the existing eight-million-pixel limit. See verification/display-geometry-2026-10-12.json.

The completed background run for 5f7b3aa passed all 47 deferred checks, including direct_sources
and recording. This supersedes those historical failed checks in verification status; the
intermittent H.264 comparison's cause is still unproven, and failure-artifact retention remains
enabled. This commit must also pass its ship gate and its deferred results must be checked.
Full milestone evidence remains the 12 October run at 338e114, before this change; no generated
progress evidence, points, acceptance criteria, G2 or scope was changed.

## 12 October 2026: initial review coverage and measured talking-head call budget

The standalone skill requests 16 delivered-file frames and checks cue coverage before review.
Windows/Linux examples pass; both cues are covered away from boundaries for native and direct
sources. The fixture now checks this explicitly. All 35 examples remain executable.

Fresh trial 07 keeps the exact 19-tool/six-skill inventory and original prompts/inputs.
Independent output checks and actual delivery sheets pass for all three workflows, with no
failed calls, schema requests or manual repairs. Talking head uses 15 all-tool calls
(1 skill / 14 MCP), which meets the approved 15-call target. Its cumulative
input is 313,036, and peak request input is 32,221; token accounting has not
been redefined while the clarification is pending. Detailed comparison and tested identities
are in AGENT_COSTS and verification/agent-cost-trials-2026-10-12-sampling.json.

Commit 7b66f2b was gated and pushed to main. Its background direct_sources and transcription
fixtures pass in 769/776 seconds. A separately instrumented complete direct-source run also
passes all nine checks (26 sources, 21 eligible timeline cases), with the suspect uninstrumented
pair retained independently. Earlier 32 paired captured-YUV exports match. The earlier H.264
difference remains an open investigation; repeated passing attempts do not clear that failure.
Optional CUTBOLT_FAILURE_ARTIFACTS now retains bounded failed comparison media/receipts/snapshots
outside verifier cleanup. A four-file retained-pair exercise verifies exact copies and rejects
a destination inside the fixture; the original assertion remains unchanged. No new editing points,
comparative lead or full stage-5 completion is claimed. Full milestone evidence stays at
338e114. This commit's shipping gate and deferred background results must be checked.

## 12 October 2026: standalone talking-head skill and another isolated trial

Setup now uses the existing validated initial snapshot with inspected source identity and
linked picture/sound tracks. The talking-head skill includes the complete workflow; modular
caption reuse remains tested. All 35 fenced examples across six cases pass on Windows and
Linux, including direct H.264 footage and independent RGB/PCM/caption composition checks.

Fresh plugin trial 06 uses unchanged prompts/originals, f5fe95f and exactly 18 MCP tools,
Skill and six plugin skills. Talking head/tutorial/handoff pass 19/17/21 independent checks
and visual review with unchanged sources, zero failed calls and zero schema requests.
All-tool counts are 17/15/10. Talking head loads one skill, then adds a denser delivered-file
review because the first sheet misses a cue. The 15-call target remains open; cumulative
input is 376172/304795/150626 and the token metric clarification is still pending.
Detailed metrics and tested identities are in the standalone trial summary and AGENT_COSTS.

The f5fe95f shipping gate passed (10 fixtures, five reused, 57 deferred); background
direct_sources subsequently failed again for the HEVC/Opus H.264 range. Its new diagnostics
show identical pre-conversion RGB and PCM hashes but different decoded H.264 pixels, also
confirmed in native YUV. Source decoding is not the failing boundary. Encoder-input YUV
capture is in progress to distinguish color conversion from encoding. This is unresolved,
not waived as flaky. Other background fixtures and this commit's shipping run must be checked.
Full milestone evidence remains pinned to 338e114; no score or scope changes.

## 12 October 2026: valid isolated plugin workflows and strict comparison diagnostics

Fresh trial 05 exposes exactly eighteen Cutbolt MCP tools, Skill and six plugin skills, with
no unrelated invocation. All three workflows pass their independent 19/17/21 output checks
and visual review without manual repair or source changes. Same prompts and original inputs;
Claude Code 2.1.280, claude-opus-5-5[1m], frozen engine identifying d6f2367. Machine-readable
results are in verification/agent-cost-trials-2026-10-12.json; raw media and traces stay external.

Talking head / tutorial / handoff use 19/16/11 all-tool calls, including 4/3/2 skill loads,
with zero failed calls and zero schema requests. Cumulative input including cache rereads is
384627/307050/151321 tokens; peak request input is 34247/29561/23901. Bounded workflow
completion passes, while the talking-head call and declared cumulative-token exits remain
open. The user has been asked to clarify the token metric; neither it nor call counting has
been changed. No comparative lead, long-form quality, recognition or new points are claimed.

The detailed direct-source comparison passes all eight cases on the retained HEVC/Opus
fixture with exact RGB/PCM equality and unchanged sources. Diagnostic-only changes preserve
the failure condition while logging hashes and encoder receipts for any recurrence. Windows
232 Rust tests and four affected agent fixtures, Linux six MCP tests and two agent fixtures,
format/lint and repository material checks support this change. The shipping gate and remaining
background fixtures must still be checked. Full generated milestone evidence stays at 338e114.

## 12 October 2026: correction to fresh-client isolation and context attribution

The initial fresh-workflow and context-probe reports missed 58 unrelated connected-app tools
in the client's initialization inventory. Permission allow rules did not remove their schemas.
No unrelated tool was invoked and the independent output audits remain valid, but trials 02
and 03 do not satisfy the plugin-only exit. Their raw records and measured costs are retained
with this exclusion. The earlier 56507-to-13637 startup reduction was confounded by different
tool inventories; it cannot be attributed to shortening Cutbolt instructions. This corrects
the interpretation recorded in d6f2367 before it is pushed to main.

The compact bootstrap's measured wire reduction and Windows/Linux regression checks stand.
An actual changed-engine workflow still began at roughly 56300 input tokens with extra tools;
a subsequent 19-tool no-edit probe used 13746 tokens. The corrected trial configuration disables
connected-app tools and bundled client skills locally, checks the entire visible inventory,
and retains every invocation. A built-in doctor skill survived the first correction; the
strict inventory check rejected that run. DISABLE_DOCTOR_COMMAND=1 removes it. The corrected
19-tool/six-skill no-edit A/B measures 12178 input tokens for 6c3447a and 11646 for the changed
bootstrap: 532 tokens (4.4%), not 42870. No target is relaxed; workflow acceptance remains open.

The sporadic direct-source export comparison now logs byte counts, digests, first/differing
byte positions, native-YUV digests and encoder verification receipts on a mismatch. Equality
requirements are unchanged. The newest full fixture and twelve isolated pairs pass, but the
earlier mismatch's cause remains unproven. Full milestone evidence still identifies 338e114;
these diagnostics and the client-harness correction award no points.

## 12 October 2026: actual fresh-agent results and smaller MCP startup

The first three fresh plugin-only workflows pass independent output audits on pinned 6c3447a:
talking head, tutorial and accepted-loss OTIO handoff. Claude Code 2.1.280 reports
claude-opus-5-5[1m]. Actual all-tool counts are 21, 21 and 12, with 2, 3 and 1 failed MCP
calls repaired and no schema lookup. Total provider input including cache reads/writes is
1252335, 1690393 and 577819 tokens; output is 6094, 6173 and 2876. The talking-head result
fails the approved 15-call/40000-token targets. Synthetic source/frame/sample/caption/title,
loudness and handoff audits pass without repairing model outputs. No recognition, repeated-run,
comparative lead or general editorial-quality claim follows. See AGENT_COSTS.md for full counts.

Controlled no-edit probes isolate excessive startup context to MCP initialization guidance:
changing only the 4845-character instructions to 118 characters takes initial input from
56507 to 13637 tokens in this client, with unchanged tools/skills. Engine instructions are now
brief in both catalogs, with exact-time and workspace guidance preserved. Recipes clarify
local font objects and the requirement to finish export before starting review. The SDK
initialization ceiling tightens from 6000 to 1600 bytes; measured Windows initialization is
555 bytes and tools/list remains 21198 bytes. No existing workflow budget is loosened.

Windows 232 Rust tests, lint/format and four affected fixtures pass; Linux's six MCP tests,
agent costs and skills pass. Raw trials and controlled probes remain outside Git. New model
runs use the same prompts/inputs and will be audited before claiming an efficiency improvement.
Full generated evidence remains the separately verified 338e114 milestone, stale for these
changes; no points are awarded and stage 5's efficiency exit remains open.

The ddee127 alpha shipment passed its gate and reached main. Its background direct_sources
fixture passes, following a 6c3447a background HEVC/Opus H.264 comparison failure. Twelve
retained isolated export pairs also match, but do not explain the earlier mismatch. Further
background results must be checked; the prior failure is retained rather than labeled fixed.

## 12 October 2026: explicit transparent ProRes and FFV1 normalization

Explicit SDR conform now accepts native ProRes 4444/4444 XQ YUVA444 at 10 or 12 bits,
and FFV1/bgra, with the required `source.alpha: "straight"` declaration. It preserves
hidden RGB under zero alpha, converts color independently, quantizes full-range coverage
to eight bits and writes verified straight-alpha FFV1/bgra plus PCM16. LUTs affect RGB
only; resize and temporal mapping preserve all four channels. Opaque behavior is unchanged.
Missing/contradictory alpha declarations and premultiplied input are rejected explicitly.

Windows (231) and Linux (230) Rust tests pass, as do Windows lint/format/material checks.
The retained alpha fixture passes identically on both platforms: eight cases, five rejected
requests, exact saved-session compositing and unchanged sources. Every compared RGB value
has zero observed error against the independent Decimal reference (one-level tolerance),
with exact alpha and PCM. Cases cover both transfers, hidden color, reverse/nearest resize,
LUT plus linear temporal sampling, and source/output preservation. Color, conform, overlays
and agent-cost regressions pass on both platforms in 214 and 112 seconds respectively;
no replay budget changed. The 131 frozen input files match the Linux test copy, apart from
the already recorded line-ending-only difference in commands.rs.

This completes the explicit alpha-format slice of direct-footage stage 2. Automatic bounded
conversion caching, rotation and non-square pixels remain open. Full generated evidence
still identifies the separately verified 338e114 milestone; it is not evidence for this
later slice. No points or model-workflow success are claimed. Shipping is queued behind
the fresh-model measurements, and its gate/background results must be checked afterward.

## 12 October 2026: complete stage-1 milestone evidence refreshed

The full Windows thorough run passed on fixed commit 338e11436d253a6d3a6ef9d1d4e3a4694627edac:
72 fixture stages, 766 recorded passing checks, no failures, skips, deferred stages or reused
results. Rust, formatting, lint and material checks passed. The original 266 input hashes
were checked against the evidence checkout before copying the generated `verification/latest.json`,
`docs/PROGRESS.md` and `docs/IMPLEMENTATION_PROGRESS.md` unchanged. They now report 12 October.
The unchanged v1 scope remains 100/100 core and 108/108 total; this refresh awards no new points.

The full 30-minute 4K check passed in 2329 seconds. Sustained recording passed all seven
checks, including 900 seconds and 43200000 sample frames, zero accumulated QPC/sample-clock
deviation and 23494656 bytes peak working set. The 1000-edit batch took 2.901 seconds against
the unchanged five-second limit. Fixture wall time was 4723.6 seconds. The prior 633fde0
recording failure remains in history; this is a complete passing follow-up, with no relaxed
timing or duration rules. Optional configured runtimes and direct-source regressions ran.

This evidence covers the fixed 338e114 sources. The subsequently shipped 6c3447a conversion
foundation retains its separately recorded Windows/Linux targeted evidence. The alpha draft
and fresh-model workflows are still being checked and are not covered by this full-run claim.
No comparative win, v2 adoption, first release or completed stage-2 conversion cache is claimed.

## 12 October 2026: corrected fresh-client authentication setup

The earlier empty-profile startup used a different authentication source from the normal
client; the user's normal credential source was still valid. An isolated, tool-free model
probe using that source succeeded: the provider reported 2 input tokens, 2178 cache-creation
input tokens, 4 output tokens and USD 0.017512. The private temporary credential copy was
removed. The earlier statement that the user needed to renew sign-in was incorrect. The
failed startup remains retained separately and is not relabeled as a workflow result.

Three fresh plugin workflows have separate original inputs and no existing sessions, with
a pinned 6c3447a engine. They are queued after verification. The declared measurement counts
all agent calls, including skill loading, and retains input/cache/output token usage. Output
correctness is independently audited; no model workflow pass, cost-target pass or comparative
result is claimed by the authentication probe. See [AGENT_COSTS.md](AGENT_COSTS.md).

## 12 October 2026: stage-2 native 10-bit and 4:2:2 conversion foundation

Explicit SDR conform now decodes H.264 High10 and HEVC Main10 4:2:0, H.264 8/10-bit
4:2:2 and ProRes 10-bit 4:2:2 samples natively, then applies the declared Rust color
conversion to RGB8. It preserves the prior 8-bit branches. Chroma reconstruction is
nearest 2x2 or 2x1, with scaled limited-range codes and a declared 10-bit full-range
integer convention. Every decoded frame must retain the stream's native pixel format.
A synthetic H.264 stream changing from 8 to 10 bits is rejected before publication.

Windows (230) and Linux (229) Rust tests pass. Color, conform and the five agent-cost
replays pass on both platforms (274 and 164 seconds for the respective targeted runs).
Windows lint, formatting and the repository material check pass. Nine added codec/range
cases cover both output transfers, high-bit-depth rate/reverse mapping, decoded PCM,
source preservation and conflicting metadata. All compared RGB stays within the existing
one-level Decimal-reference tolerance; PCM is exact. Initial fixture runs correctly failed
on missing ProRes stream range/chroma tags. The final ProRes recipe explicitly declares
those values, checks the receipt's assumptions and still rejects conflicting frame tags.
The real mixed-format stream test passes without publishing an output. Replay budgets
remain unchanged; these are regression replays, not independent model measurements.

This is part of direct-footage stage 2, not its completion: alpha/ProRes 4444, rotation,
non-square pixels and automatic bounded conversion caching remain open. Stage-1 full
verification is still running against fixed commit 338e114, so generated evidence remains
dated 4 October and this checkpoint carries it unchanged. Deferred shipping results must
be checked after the commit. No v2 points, full milestone pass or comparative lead is claimed.

Also corrected the README's stale FFV1-only paragraph and conditional release installation
wording, plus MCPB documentation describing the actual compact catalog and capabilities
route. These preserve the concurrent distribution workflow work; no release is claimed.

## 12 October 2026: capture scheduling diagnostics and resolved background failures

Both pending background batches are complete: 10367b9 passed 34 fixtures with eleven
superseded, and 02a6b2d passed all twelve deferred fixtures. The five earlier media-tool
timeouts have passing follow-ups; `verify.py --status` lists no unresolved failures. The
recording pass in that background batch is the short development check, not a new full run.

An unchanged-scheduling diagnostic build then passed all seven recording acceptance checks,
including 900 seconds, 43200000 sample frames, zero accumulated QPC deviation, source preservation
and 23314432 bytes peak working set. Its maximum capture poll interval was 26.27 ms and its
playback helper observed no empty buffer. This shows the previous 80 ms gap is intermittent;
it neither establishes its cause nor replaces the failed 633fde0 whole-milestone run.

The recorder and original playback helper now request scoped Windows MMCSS Audio scheduling,
with explicit registration/fallback reporting and automatic reversion. Timing limits remain
unchanged. Receipts measure poll/read/write intervals; packet errors retain accepted timing,
rejected fields, device scheduling and elapsed pacing. The fixture preserves sustained results
and playback pacing, and can use a pinned original helper for controlled diagnostics. The
injected packet-gap check still refuses publication and verifies the diagnostic fields.
Windows (229) and Linux (228) Rust tests pass, as do Windows lint, formatting and material
checks. The verifier rejected an attempted selected thorough run before running any fixture;
the corrected standalone test passed all seven checks with the pinned engine/helper and unchanged
strict limits: 43200000 samples, zero accumulated QPC deviation, 23478272 bytes peak working set
and no empty playback buffer. Both audio threads registered successfully. The maximum playback
refill interval was 6.04 ms; these single diagnostic runs are not a causal or speed benchmark.
The first push stopped on a material-policy conflict with concurrent distribution work on main;
the resolution retains both the scoped release-file allowances and the exact root agent index
allowance, covered by repository-boundary checks. Full generated progress remains dated 4 October.

The first independent plugin trial connected its pinned engine, but model authentication expired
before any inference/tool calls. The failed startup and unchanged source identities are recorded
separately from the unmeasured workflow target in AGENT_COSTS.md. A fresh run awaits renewed
client authentication. Added an original root `llms.txt` linking installation, recipes, limits
and evidence; its links resolve, and the material policy grants only that exact text-file path.
No comparative lead, milestone completion, release tag or additional editing points are claimed.

## 12 October 2026: recipe checkpoint shipped; sustained capture blocks the evidence refresh

Commit 10367b9 reached main with the six skills/plugin. The sequential final regressions passed
all four suites (skills, integration/MCP, agent ergonomics and agent costs) on Windows in 90
seconds and Linux in 67 seconds. The shipping gate passed eight fixtures, reused twelve
unchanged passes and deferred 45; its background results remain to be checked. No replay budget
changed. The prior f79bcdf background run is now complete: 37 passed, five media-tool timeouts
(unicode_text, direct_sources, delivery, overlays, luts_scopes), and eight superseded by the
newer run. These failures were observed during the overloaded interval and require passing
follow-up evidence; they are not silently discarded.

The fixed 633fde0 thorough milestone completed 69 fixture stages: 68 passed and recording
failed. Rust/format/lint and the final registry latency check passed. Sustained capture rejected
a 90 ms packet interval where its sample count required 10 ms, after 10684800 received sample
frames (about 223 seconds). This is a concrete CAPTURE_DISCONTINUITY, not proof of harmless
test flakiness. The one-millisecond packet rule, sustained-duration gate and other acceptance
limits remain intact. No generated progress files were refreshed and no release was tagged.
The 4 October evidence remains authoritative until a complete new thorough run passes.

Thorough fixture runs now register the same scheduling hold used by push gates, so background
verification cannot start new fixtures beside their long/quiet phases. Already-running
fixtures finish normally; ordinary quick checks and builds still require coordination.
The next independent plugin trial has fresh inputs, a pinned engine, an isolated client
profile and a transparent stdio wire recorder. It has no prebuilt session or replay code in
the agent context. Actual model outcomes/tokens remain unclaimed while that trial runs.

## 12 October 2026: tested intent recipes and local plugin installation

Added six original skills and a local marketplace/plugin registering the existing stdio MCP
engine. All 26 fenced JSON requests are parsed and executed by a new `skills` fixture, which
also checks repeated command argument keys, plugin metadata, source preservation and session
integrity. Requests use observed asset IDs/revisions; multicam output is compared against the
original source pictures and complete fixed-camera audio. Runtime platform limits are explicit.
Skills and manifests are included in verification cache inputs and the shipping dirty-code guard.

The four scripted recipes pass on Windows (36 seconds) and Linux (18 seconds): talking head
with supplied transcript/captions/export/review takes 15 editing calls, tutorial 11, two-camera
edit 8 and OTIO delivery 9, with zero schema lookups. These counts exclude skill loading and
model interaction. Initial development failures exposed mistaken use of `save_as` as if it also
returned the original job receipt, and a fixture omission of the declared-transfer OTIO loss.
The recipes now return reviewable results directly and describe both handoff losses. All six
skill format checks pass. The clean-profile documented plugin install discovers all six skills,
matches their source bytes and connects through local stdio; the tested client build is in
INSTALLATION.md. Its initial health check pointed PATH at a nonexistent build directory; using
the actual executable fixed it without changing the plugin. Raw install records remain external.

An overlapping four-lane regression run saturated the host during the full 4K oracle: the Linux
skills run reported STORE_BUSY, and background media checks reported timeouts. The redundant
Windows regression was stopped, new background scheduling was held for the full milestone, and
the four related regressions are queued to run sequentially on each platform afterward. Their
results, and failures from f79bcdf's unfinished background run, must be checked after this commit.
No limits were relaxed or failed runs relabeled as passes. Earlier 206209d background verification
finished with 21 passes; its remaining checks were superseded by f79bcdf's descendant run.

The frozen 633fde0 full milestone has passed the complete 30-minute 4K check, direct sources,
optional runtimes and the long graphics/agent-interface checks. Sustained capture and final
latency acceptance are still running. Generated progress/evidence remain the 4 October baseline
until that complete run succeeds. Fresh-model workflows 1/3/5, actual token use and the approved
talking-head targets remain open, as do the later direct-footage stages. This is a stage-5
installation/recipe checkpoint, not full-plan completion, a comparative lead or new editing points.

## 12 October 2026: explicit scene shorthand and agent-cost stage 4 acceptance

Added an explicit `form:short` text/shape scene syntax, accepted by scene inspection, stills,
rendering and inline templates. Exact numeric seconds, hex colors, safe-area anchors, default
transforms and two-key named easing curves expand to the existing scene contract. Installed
font names and path-only identities use the existing resolver. Project dimensions and native
clock can default from a supplied snapshot/reference or graphics.place's requested revision.
Successful direct scene requests return the expanded recipe; queued renders return it at
enqueue and persist the pinned form. Full scene semantics and renderer defaults remain intact.
The original title example is 384 bytes. MCP guidance now points to built-in placement and
shorthand before schema study. Shorthand intentionally covers text, rectangles and ellipses;
advanced sources, audio, effects and geometry retain the full format.

Six shorthand acceptance groups pass on Windows and Linux. Independently authored full scenes
match decoded RGB/alpha, complete PCM, stills and serialized scene digests. Fractional project
clocks, inline parameter/template digests, named fonts, project-sized saved placement and retry
are covered, along with invalid colors, fields, bounds, clocks, curves and bound identities.
The tests compare 40 frames and render the compact example. Initial failures found omitted font
identity fields being serialized as empty values; expansion now preserves their omission so
ordinary preparation binds the actual file. The fixture's initial assumptions about inspection
digests, terminal job status and unaligned-time errors were corrected to the existing contracts.
Those failed development runs are superseded by the complete passing runs.

Format/lint and Rust tests pass (229 Windows / 228 Linux). The final six-fixture regressions
pass on each platform: shorthand, scenes, templates, fonts, graphic placement and agent costs
(80 seconds Windows / 82 seconds Linux). Call counts remain 15/6/10/8/8, including two calls /
775 sent bytes for the tutorial title, with zero failures or schema lookups. All budgets are
unchanged; the core workspace listing remains 21198 bytes. Updated received wire counts are
recorded in AGENT_COSTS.md. This completes agent-cost stage 4's scripted acceptance, not stage 5's
fresh-model/token trial or either complete plan. No editing points or comparative lead is claimed.

Graphic placement commit 206209d reached main after its gate passed 15 fixtures; its 49 deferred
checks are still running and require follow-up. The fixed 633fde0 thorough milestone has passed
direct footage and its optional runtime checks so far, with long-form and quiet acceptance still
pending. Progress evidence remains the unchanged 4 October run until that milestone succeeds.

## 12 October 2026: one-job graphic placement and verification follow-up

`graphics.place` expands an original built-in or inline template against a saved project,
compiles a durable asset, and attaches its video clip in one revision-checked edit. MCP uses
`job.start` and `job.wait`; the catalogs remain 18 core / 86 full tools. Rendering runs outside
the store write transaction, with revision and request replay checked again before commit.
Ordinary failed preparation removes only its owned asset; undo retains committed assets for
history restore. An ambiguous commit or crash can retain an unreferenced generated folder.
Job errors provide the inner edit's session-receipt lookup without losing existing error detail.
This is compiled graphic placement, not the direct-footage plan's generated scene clips.

Six original fixture groups pass on Windows and Linux: queued placement versus explicit
instantiate/render/apply, inline opaque graphics on an empty fractional-rate timeline, retry
and undo/history, rejected edits and root escapes, concurrent replay/revision conflicts and
encoder failure, and queued cancellation. They compare 70 decoded frames and 112016 stereo
sample frames and preserve all original inputs. The fixture's queued title costs two calls,
833 sent wire bytes on Windows / 830 on Linux, with no schema lookup. Format/lint and Rust
tests pass on both platforms (229 Windows / 228 Linux). Windows queue-recovery, render-failure
and built-in-template regressions also pass; final placement and agent-cost replays pass again
after the platform-specific enum-layout lint fix.

The scripted tutorial now uses the built-in title's project fitting instead of manually
rewriting an inline template: 12 to 10 calls, 7920 to 3619 sent bytes. Its title step alone is
two calls / 775 sent bytes, and the tutorial ceiling tightens to 10 calls / 4000 sent bytes.
Final Windows received bytes are 53287; Linux 53186. The other four workflows remain at
15/6/8/8 calls. These are regression wire measurements, not tokens or independent model trials.
Scene shorthand, tested skills/plugin distribution and the approved fresh-agent trial remain
required; no stage-4 or full-plan completion is claimed.

The inclusive c108fd9 full quick run completed: 68 fixtures passed, none failed, skipped or
unstarted (2066 seconds). It includes direct-source, recording, optional-runtime and hardware
decode checks, but predates doctor and graphic placement. Shipping follow-ups have now been
checked: b910d49 passed 14 and c108fd9 passed 26 before their remaining checks were superseded;
633fde0's deferred run passed all 53. `verify --status` has no unresolved failures. This closes
the earlier entries' pending result checks, including the superseded 506114f recording failure.
An inclusive milestone thorough run is in progress on the fixed 633fde0 checkout, with all five
external prerequisites and CUDA configured. Its result must be checked before refreshing
progress evidence or declaring direct stage 1 complete. The 4 October full evidence remains
unchanged and stale for these additions. No editing points, comparative lead, release tag,
roadmap adoption or v2 scope change is claimed.

## 11 October 2026: installation diagnostics and completed long-source proof

Added the local `cutbolt doctor` CLI command. It reports the selected external FFmpeg/ffprobe
versions, executable identities and required feature listings, compiled platform features, and
optional existing-workspace structure. It creates no workspace state, checks ancestor links as
well as final directories, and reports failures with repair guidance and exit status 1. It does
not claim a render, GPU, optional-model, write-permission or database-integrity test. The MCP
catalog stays at 18 core / 86 full tools. Source-install instructions now distinguish runtime
requirements from development and optional dependencies.

Five original diagnostic checks pass on Windows and Linux, including real tool identities,
missing/failed/malformed tools, exact missing codec/muxer names, unchanged workspace contents,
escaping state ancestors, and the compact MCP first command. Both platforms also installed the
debug executable into a fresh external directory using `cargo install --path . --locked --debug`
and passed the same five checks against that installed executable. These are local source-install
checks with existing toolchains/media tools, not the clean-container binary-release gate. Rust
tests pass (229 Windows / 228 Linux), with format/lint and the Windows agent-ergonomics regression.
The targeted doctor verifier passes while using an isolated Cargo target directory. Both verifier
and ship now select that directory's executable instead of accidentally copying an older default
build. Thorough reports now retain doctor, built-in-template and font-discovery results, whose
fixtures are separate from editing points.

The frozen long-source proof now passes in full: five alternating after-build previews all meet
the predeclared ten-second limit (median 5.073 seconds, versus 12.298 before). A queued ten-second
export at 1190 seconds seeks the original-video decoder to 1187.988888 seconds without a full
original-video scan; decoded RGB and PCM equal the explicit full-source-conform reference. The
original identity and all ten before/after preview digests remain unchanged. The driver's first
export assertion mistakenly included the encoded output's required verification scan. Its
corrected source-only check reran the export proof after checking the frozen binaries and preview
digests, without retiming or discarding preview samples. Details are in DIRECT_SOURCES.md; the
retained report is `footage-long-exact/ws/remeasure/direct-preview-hashes/runs/20261011T222440/verification-recovered.json`
under the external `plan-fixes-20261011` data root.

The inclusive full quick run of c108fd9 and deferred shipping runs still need their final results
checked. A milestone thorough run remains required before refreshing progress evidence or
declaring stage 1 complete. The 4 October full evidence remains dated and unchanged. No release
tag, comparative lead, roadmap adoption, v2 points or completion of either full plan is claimed.

## 11 October 2026: evidence follow-up and installation-first priorities

The b910d49 standalone recording rerun passed in 43 seconds with its original timestamp-gap
threshold. The earlier 506114f failure is therefore superseded in verify --status; no capture
code or acceptance bound changed. Commits 13807bb and b910d49 passed the shipping gate and
reached main. Their remaining background checks and the long-source export oracle still need
completion checks. No missing result is counted as a pass.

Following review of the two fix plans, installation, tested intent skills and fresh-agent
measurements take priority over the larger clip-effect/generated-clip/precision changes after
the current direct-source acceptance. Both plans retain their complete scope. Scripted agent
replays remain regression evidence, not independent model trials. The approved 15-call/40000
received-token talking-head target still requires an actual fresh-agent result. A small,
repeatable footage comparison against plain FFmpeg will inform subsequent priorities; it is
not evidence for an unmeasured lead or a replacement for the draft comparative release gate.

README now leads with supported footage work and explicitly dates the 4 October full v1
checklist evidence. The draft 1.0 roadmap, G2 wording and unadopted v2 points are unchanged.
The five retained external verification selections were located and checked: both Python
environments import their pinned packages, speech model paths exist, and the original legacy
engine and native-capture fixture identities match. CUDA device 0 is available. This prepares
an inclusive verification run; it is not yet a refreshed full-verification claim or release.

## 11 October 2026: one final source hash for direct frame publication

The approved identity cache now serves the preliminary checks of a single-frame direct
preview on sequential timelines and the single opaque placed-clip path. The prepared decoder
still requires exactly one complete frame and a successful exit. The original is fully hashed
after the provisional PNG is written and immediately before publication; this consolidates
four full source passes into one for a warm preview. Public library receipts, scope/sheet
reads, render plans and other render gates retain their full checks.

The persistent-process fault fixture warms the cache, then tests short/excess decoder output,
a late decoder failure and a changed synthetic source copy whose size, mtime and file ID are
preserved. Each fails with its original error and no published/provisional image. The original
fixture is unchanged. All eight render/preview failure cases pass separately on Windows and
inside direct_sources on both platforms. Windows Rust tests pass 228; Linux passes 227;
formatting and warning-free Windows lint pass. direct_sources, native_timing and cache_previews
pass together on Windows (1220 seconds, direct_sources 1217) and Linux (471 seconds).

The prior full A/V checkpoint's nine-fixture runs completed successfully on Windows (1458
seconds) and Linux (615 seconds). The later readiness direct_sources checks also passed on
Windows (1227 seconds) and Linux (600 seconds). Those five-fixture readiness reports retain
the old conform expected-conversion failure; the corrected conform/integration/agent_costs
checks recorded in the preceding entry supersede it. The 506114f background run passed 48
fixtures but both recording attempts reported real timestamp discontinuities; a separate
rerun remains required, with the existing one-millisecond threshold unchanged.

The retained 20-minute release benchmark passes its declared ten-second warm-preview ceiling
for all five interleaved requests. Before: median 12.298 seconds, range 10.311-13.017, sampled
CPU busy fraction 36.1-63.9%. After: median 5.073 seconds, range 4.717-7.693, load 25.9-80.5%.
Every request reads frame 35999 through a sought native-YUV decoder and produces identical RGB;
no compilation occurs during a measured request. The benchmark excludes a known noncompiler
name collision (Gigabyte Control Center's GCC.exe); its initial warmup-only run was retained.
The explicit-conform comparison for the queued final ten-second export is still running.
The first export completed with sought original decoding; a harness assertion incorrectly
counted required output-file validation as a source scan. The assertion now selects the
original source, and the export/reference proof can rerun separately with the same frozen
release while retaining all ten timed samples. This test correction changes no engine code.
No complete long-source acceptance, stage-1 completion, v2 adoption or points are claimed here.
Thorough evidence and PROGRESS.md remain unchanged and stale for the new capabilities.

## 11 October 2026: shared indexed-source gate and truthful readiness

The renderer's source gate now has explicit Reference and Indexed profiles. Native callers
retain the existing FFV1/RGB/PCM validator and graph; indexed callers receive the checked
original plus its native-YUV reader. Frame previews and track renders use that gate. A
compressed file without its saved decode binding still fails the reference profile.

media.inspect and media.prepare share a readiness decision. Eligible originals return ready,
direct and indexed-profile metadata with exact duration/rate/size, audio policy, original
identity and index-bound asset. Preparation returns converted:false and creates no output
file, including with a supplied filename. Nonmatching project rates/sizes still take the
explicit preparation path. The agent instructions and capability summary now describe both
profiles; existing FFV1 restrictions and unsupported-source reasons remain in place.

The conform fixture initially expected an eligible fractional-rate original to be converted.
It now verifies unchanged-original/no-output preparation, while retaining exact explicit-conform
comparison for preparation to a different project rate. Final conform, integration and
agent_costs fixtures pass on Windows (134 seconds) and Linux (54 seconds). Final Rust tests
pass 228/227 respectively; formatting and Windows warning-free lint pass. The final Windows
H.264 readiness smoke passes all 11 comparisons, including exact RGB/PCM, gaps, gain/fades,
audio/video transitions, range and audio-only delivery, queued export replay and source/scratch
preservation. Linux's preceding full audio/video checkpoint passed all nine selected fixtures,
including all 21 eligible source profiles, in 615 seconds. The broader Windows audio/video run
and the expanded readiness direct_sources runs remain in progress and must be checked after
this commit; the earlier conform expectation failure is superseded by the corrected fixture.

Catalogs remain 18 core tools (21,262 bytes; 21,104 in a workspace) and 86 full tools. Scripted
workflow calls remain 15/6/12/8/8 with zero failed calls or schema lookups. Windows received
wire bytes are 209539/46618/62675/40809/185670; these are not token counts or fresh-agent trials.
No budgets were relaxed. Long-source latency/identity-cost acceptance and later footage and
agent-cost stages remain open. No v2 scope or points are adopted. Thorough evidence and
PROGRESS.md remain unchanged and stale for these new capabilities.

## 11 October 2026: exact audio windows in original-footage timelines

Bound compressed originals now supply exact sound as well as pictures to sequential and
placed-track renders, range previews and reference/H.264-AAC exports. Sequential originals
compile through an internal promoted copy; saved snapshots and revisions are unchanged.
The verified direct audio reader writes only requested normalized windows into exclusively
created temporary PCM16 WAV inputs. Existing gain, fades, transitions and mixing consume those
samples. Owned inputs are removed on success/failure; creation collisions preserve existing
files. A graph rejects more than 1 GiB of requested direct PCM payload. This render scratch
space is distinct from the approved bounded AAC cache; no video intermediate is created,
original sources are preserved, and publication retains full source hashing.

The new direct_timeline comparison runs inside direct_sources for all 21 eligible profiles.
It compares decoded RGB/PCM against complete explicit-conform sources for sequential/track
cuts, linked slip and roll across GOP boundaries, gain/fades, range previews, reference ranges,
audio-only ranges and H.264/AAC delivery. Extra H.264 cases cover a gap, simultaneous audio/video
transitions and queued export replay. Each CLI process is checked for owned WAV cleanup.
The first Windows H.264 comparison passed all eight initial render/export cases exactly.
Windows Rust checks pass 228 tests, formatting and warning-free lint; Linux Rust checks pass
227 tests. Linux's eight selected existing timing/render/delivery/integration fixtures pass.
The expanded all-profile direct_sources run and corresponding Windows regression run are
still in progress at this commit; their results must be checked and failures fixed forward.
The previous picture-composition checkpoint's final Windows direct_sources run also passed.

The shared indexed/readiness gate, media.prepare no-conversion response, long-source latency
and further plan stages remain open. Readiness flags remain conservative for this checkpoint.
This is implementation progress, not a completed stage-1 acceptance or v2 scope/points award.
Thorough evidence and PROGRESS.md remain unchanged and stale for these new capabilities.

## 11 October 2026: indexed original pictures in the track compositor

Bound originals now supply placed-track base pictures, incoming/outgoing transition sides and
opaque alpha-over pictures through the existing engine compositor. The native-YUV reader has a
prepared streaming form: the caller prepares commands under its process-control policy, workers
start as their windows become due, and a bounded two-frame queue carries Rust-converted RGB.
Cropping copies RGB exactly; the existing integer transition, shrink, opacity and placement
operations follow. Native inputs retain their base graph. Direct base intervals replace black
placeholders rather than going through FFmpeg's YUV-to-RGB conversion. No video intermediate is
created. All original identities are fully checked before preview/render publication.

The shared library reader retains its exact frame-count/clean-exit checks and final full hash.
New real-decoder fault injection found that compositor cleanup could replace the initiating
failure with TOOL_ABORTED. Preserve that decoder/control failure while stopping workers. Short
and excess output now retain RENDER_VALIDATION_FAILED, a late failed decoder retains TOOL_FAILED,
and source mutation retains MEDIA_CHANGED. Each test verifies no published or partial output
and preserves the original (only an explicit synthetic source copy is mutated).

Windows and Linux compare 28 twenty-frame direct/native compositions (560 decoded RGB frames)
and 140 composed PNG previews against complete explicit-conform references for all 21 eligible
files: all eight native clocks, all four transition kinds, GOP boundaries, crop/divisor shrink,
partial opacity, negative placement and opaque covering. Audio in these compositions is silence;
this is not evidence for direct audio tracks. The existing 168 direct frame previews and library
video/audio comparisons remain in the fixture. Final Rust checks pass 228 tests on Windows and
227 on Linux, with formatting and warning-free lint. Linux passed all eight selected fixtures
(direct_sources, native_timing, tracks, overlays, transitions, delivery, cache_previews, integration)
in 252 seconds, then the final direct_sources/integration/render_failures checks in 274 seconds.
Windows passed the picture/timing/render fixtures; one integration batch-wait assertion failed
in the concurrent run, then separate integration/render_failures passed in 79 seconds and another
integration run in 30 seconds. Batch-wait assertions now retain the returned job details to make
any recurrence diagnosable. The four new decoder-failure cases also pass separately on Windows;
the final expanded Windows direct_sources run is still in progress at this commit.

Direct audio-track feeding, nested direct pictures, sequential range rendering, full original
A/V exports and the long-source performance gate remain pending. Static readiness stays false.
No stage-1 completion, v2 adoption, editing points or thorough evidence is claimed; the existing
PROGRESS.md and capabilities evidence are retained unchanged.

## 11 October 2026: bound compressed originals and exact timeline frame previews

Added optional Asset.decode direct-index bindings and explicit source inspection through
media.add input_root. media.inspect supplies an already-bound original asset for eligible files;
legacy metadata-only adds retain their behavior. The additive optional property keeps project
schema 1 (older engines reject its unknown field). Source/index identities, actual dimensions,
rate and complete duration are checked before direct frame use. Sequential and ordinary opaque
track previews use the verified native-YUV reader, project transfer (default BT.709), exact
source clocks and full source verification before publication. No video intermediate is created.

Timeline checks now report missing/corrupt or stale indexes without rebuilding them. Missing
entries rebuild at preview time; media.index refreshes an index only for the unchanged bound
original. Refresh changes participate in diffs/undo. Transactional replay precedes source I/O,
including media.add, so a retry after source mutation keeps the first committed identity and
receipt. Explicit operation roots resolve inside a workspace; schemas distinguish an explicit
add root from the defaulted refresh root and malformed supplied roots are not overwritten.

Windows/Linux pass 228/227 Rust tests, lint/format, direct_sources, native_timing, sessions,
proxies and agent_costs. The direct fixture compares 168 published timeline frames from 21
original qualifying sources with explicit conform, plus a declared-sRGB preview against the
unchanged f64 path, and checks identity, cache diagnosis, repair, diffs, undo, replay and rejection
before publication. The final schema-root refinement also passes its focused test on both.
The five-fixture runs took 237 s Windows / 112 s Linux; no preview latency claim follows from that.
The earlier c096075 background run passed 45 of 46 deferred fixtures; queue_recovery hit a
10-second tool timeout. Its standalone rerun passed in 32 s; no timeout bound was changed.

Core/full catalogs retain 18/86 tools. Core listings are 21,262 / 21,104 bytes without/with a
workspace (+14 bytes); full listings are 226,394 / 232,535. Scripted calls remain 15/6/12/8/8
with no failed calls or schema lookups; byte counts are recorded in AGENT_COSTS.md. Range/export
integration, composed/nested direct previews and long-source measurements still remain open;
readiness flags do not claim full direct rendering. No points or new thorough evidence;
PROGRESS.md retains older evidence.

## 11 October 2026: exact direct audio and bounded canonical AAC cache

Added native PCM block hashes and cumulative sample anchors to source-index schema 2, and a
streaming direct-audio reader that matches explicit conform's rational linear resampling,
mono duplication, offset trimming and silence padding. PCM/MP3/FLAC/Opus seek with verified block
anchors; AAC uses the user-approved bounded canonical cache because preroll alone does not
reproduce every full-decoded sample. The original index pass records 1 MiB chunk hashes and,
when configured, stores their native PCM under the existing owned SQLite cache with a 1 GiB
payload/4,096-entry bound. Chunk keys bind the complete source/tool/engine index identity and
canonical hash. Reuse checks the trusted index, corruption/eviction rebuilds exact content,
public pruning works, and one rebuild repairs all corrupted chunks. Unconfigured reads decode
without retaining PCM. All callback output stays provisional until source rehash and success.

Windows/Linux pass 226/225 Rust tests, formatting/lint, direct_sources and cache_previews.
All 189 audio windows across 21 eligible original sources match complete conform PCM; existing
video RGB oracles also pass. Tests cover fresh-process AAC reuse with no decoder, corruption,
eviction, LRU, bounded payloads, changed sources, altered decoder bytes, callback errors and
silent video-only sources. The final targeted runs took 182 s on Windows and 90 s on Linux;
these are correctness run timings, not preview latency measurements. Direct timeline integration
and long-source performance remain pending. The preceding 8a26e5212b background run passed
all 45 deferred fixtures. No points or new thorough evidence; PROGRESS.md retains older evidence.

## 11 October 2026: embedded recipes participate in cache identity

Follow-up to 09cdb8d: the build's engine-source identity now includes the 18 new catalog JSON
recipes and the two embedded example recipes. Template-only edits therefore invalidate derived
cache keys and are reported as modified engine sources. The catalog test requires the exact
bytes of every compiled recipe to occur in the producer manifest, guarding future additions.
Windows/Linux pass that Rust check and cache_previews. No points or new thorough evidence;
PROGRESS.md retains older evidence. The 09cdb8d deferred run remains in progress at this entry.

## 11 October 2026: original built-in templates and exact transparent enlargement

Implemented agent-cost plan sections 4.1.1-4.1.3: 20 original embedded designs, the read-only
`templates.list` catalog, built-in-ID or inline instantiation, five typed output bindings
(including boolean transparency), and optional target-project canvas/clock defaults. Built-ins
fit authored rectangles/positions and uniform font/stroke metrics, with exact rational timing
and frame-aligned activation boundaries. Explicit values override defaults. Inline templates
retain authored coordinates and explicit keyframe timing; previous no-project calls stay equal.
No fonts, third-party templates or generated media are bundled. Embedded JSON now participates
in progress fingerprints and cached-verification invalidation.

Default transparent exports exposed an existing scaler bug: alpha 238 became 239 during integer
enlargement. Transparent scene movies now replicate pixels in Rust using one enlarged row of
working memory, sharing that code with still previews. Opaque compilation keeps its existing
path. The new fixture renders every design's real defaults (1,525 frames), compares selected
RGB/RGBA movie frames with stills and every silent PCM sample, checks whole-pixel synthetic-glyph
variants against independent geometric/integer RGB oracles, exercises all 256 alpha values at
all eight output scales, and checks project overrides, inline bindings, 16 native-clock cases,
rejections, source preservation and core/full MCP parity.

Windows/Linux pass 224/223 Rust tests and the builtin_templates, templates, scenes, agent_costs
and agent_ergonomics fixtures; font checks also pass on Windows. Formatting and lint pass on both.
The previous a6d9acf background run passed all 45 deferred fixtures. The core catalog remains
18 tools and grows by 17 bytes over font discovery to 21,248 bytes (21,090 with a workspace),
within the unchanged 40,000-byte ceiling. Full catalogs have 86 tools. Scripted workflows still
use 15/6/12/8/8 calls, with no failed calls or schema lookups. Received bytes on this run are
209,520/46,599/62,656/40,792/185,653 on Windows and
209,388/46,473/62,526/40,666/185,523 on Linux. Placement, shorthand and the fresh-agent title/token
gates remain unfinished; no model-trial or whole-stage completion is claimed.

The user approved a bounded, content-verified audio cache for codecs whose seeks cannot reproduce
the full decode, explicitly amending direct-footage section 1.1's PCM-on-disk prohibition.
Implementation is next; direct timeline integration remains pending. No editing points, scope
adoption or new thorough evidence: PROGRESS.md retains older verified evidence.

## 11 October 2026: installed fonts without copying or manual hashing

Implemented agent-cost plan section 4.2: `fonts.find` lists bounded OS-font-folder scans with
family/full-name filtering, pagination, exact identities and explicit rendering-support reasons.
Scene text, caption layouts and template font parameters/defaults accept an unambiguous exact
family or full name. Preparation resolves it to a content identity before a queued job is saved,
and reports the original name and file. Absolute installed fonts are read in place and fully
checked before publication; other image/audio containment rules and legacy path-error codes
remain unchanged. No typefaces are bundled or installed. Existing ttf-parser 0.25.1 is now an
exact direct dependency for font names and table inspection; its license is already in the ledger.

Original synthetic-font checks cover filtering, pagination, malformed/unsupported collections,
ambiguous names, exact glyph pixels, named/explicit equivalence and scene digests, captions,
templates, path-only identities, changed hashes, containment, core/full MCP, workspace defaults,
source preservation and durable job pinning. Windows/Linux pass 223/222 Rust tests, formatting
and lint, and fonts, graphics, templates, captions, unicode_text and agent_costs fixtures. macOS
folder selection is implemented but has not been run on a macOS host. The prior 9315989 background
run passed all 44 deferred fixtures.

The default MCP catalog remains 18 tools: discovery uses its router. It grew by 30 bytes to
21,231 bytes (21,073 with a workspace), below the unchanged 40,000-byte ceiling; the optional full
catalog has 85 tools. Replay workflows remain at 15/6/12/8/8 calls, with zero failed calls or
schema lookups. No fresh-model token or title-workflow claim is made. Built-in templates,
one-job placement and scene shorthand remain unfinished stage-4 work; direct audio still awaits
the requested cache decision. No scope change, points or new thorough evidence: PROGRESS.md
retains older evidence.

## 11 October 2026: approved preliminary identity reuse

Implemented the user's approval to reuse hashes when path, size, modification time and OS file
identity are unchanged, with a full hash before publication. A bounded process-local cache keeps
4,096 verified hashes and evicts the least recently used. Windows compares volume serial plus
128-bit file ID; Linux compares device/inode. Missing metadata disables reuse, and insertion
checks both the held file and current path after hashing. No persistent cache or media is added.

The direct video library reuses a hash only in its preliminary read check. Its final check,
existing publication checks and public file-hash functions still read the full content. Other
render gates retain full preliminary hashing pending their direct-source integration. Tests cover
mtime changes, replacement IDs despite equal size/time, and the explicitly approved limitation:
a same-size in-place edit with restored mtime can reuse a preliminary hash, while the mandatory
full hash detects it and refreshes the cache. The existing windows-sys 0.61.2 dependency enables
its file-information feature; no dependency version or license changes.

Both open-GOP fixtures now span six GOPs (360 frames), extending late-seek validation beyond
initial preroll. Windows/Linux pass 221/220 Rust tests, formatting and lint, plus direct_sources,
cache_previews and render_failures. The preceding d2f8b7b background run passed all 44 deferred
fixtures. No latency claim, scope change, points or new thorough evidence; PROGRESS.md retains
older evidence.

Separately, unshipped audio-reader experiments found a reproducible AAC seek mismatch against
full decoding even after preroll. Exact block-hash checks reject it. The user has been asked
whether to allow a bounded canonical audio cache (changing stage 1.1's disk-free PCM rule) or
retain disk-free audio with decoding from the beginning. This decision remains pending and the
experimental audio work is saved separately. See DIRECT_SOURCES.md for the measured counterexample.

## 11 October 2026: indexed native video reads and exact GOP seeking

The public `direct::Video` library now opens pinned H.264/HEVC sources under an explicit input
root and streams exact presentation-order RGB ranges without intermediate media. It reuses the
compressed source index, retains absolute timestamps through the decoder, trims in native integer
PTS and converts native YUV420/YUVJ420 in Rust with the verified table. Signed-origin seeking uses
the existing third-frame margin; B pictures conservatively retain a preceding GOP. Reads require
an exact frame count and clean decoder exit, reject invalid ranges, and fully hash the source
before and after decoding. Callback output remains provisional until success. See
[DIRECT_SOURCES.md](DIRECT_SOURCES.md) for the library contract and limits.

The original fixture generator now has 26 short sources: all eight native frame rates, full-range
YUV and open GOPs in H.264 and HEVC are included. Every one of 21 qualifying sources passes nine
RGB range comparisons against full explicit conform (189 windows), including first/key/B/last
frames, a cross-GOP range and the whole source. The independent float64/Fraction reference still
checks all RGB bytes and PCM samples of conform. Five unsupported profiles reject explicitly;
source mutations before and during a library read return MEDIA_CHANGED. Actual decoder arguments
prove native YUV output and late-range input seeking. No long-source latency claim is made.

Windows/Linux pass 220/219 Rust tests, formatting and lint, plus direct_sources and unchanged
native_timing. The preceding e2fe6d6 background run completed all 44 deferred fixtures successfully.
This is a stage-1 library increment: direct audio, saved asset binding, timeline integration and
approved metadata hash reuse remain pending. CLI/MCP direct readiness is still false. No points,
scope change, v2 baseline adoption or new thorough evidence; PROGRESS.md retains older evidence.

## 11 October 2026: explicit compressed-source clock and audio reference

Explicit SDR conform now accepts H.264/HEVC Main 8-bit YUV420 in MP4/MOV/MKV and AAC, PCM,
MP3, FLAC or Opus mono/stereo audio at positive native rates. The original float64 pixel converter
remains the numerical path. Optional `source.clock: first_video_frame` anchors picture to its first
presented frame and preserves the decoded audio offset. Native PCM timestamps use nearest-sample
rescaling with signed ties away from zero; exact rational positions then use the existing linear
resampler. Early/long audio is trimmed, late/short audio is padded with silence, and mono duplicates.
Omitting the option preserves the old zero-origin/alignment/extent checks. Project times remain
nonnegative; the signed internal source-clock helper retains the same safe-integer rational bounds.

Index summaries now report explicit start/tail/channel/resampling policies. Audio continuity is
checked against cumulative sample count with the existing 1 ms container tolerance, rather than
requiring exact adjacent timestamps; this admits ordinary MKV rounding without accumulating drift.
The reference and index agree on the fractional native clock, including negative 44.1 kHz MP3
priming. This extends the oracle needed by direct decoding; direct playback, asset bindings and
approved metadata hash reuse remain unimplemented. Transcript propagation explicitly rejects the
new clock option before publication; callers can transcribe the normalized output. Existing
transcript behavior is unchanged. See [CONFORM.md](CONFORM.md) and [DIRECT_SOURCES.md](DIRECT_SOURCES.md).

The original direct_sources generator now has 20 short cases. All 15 qualifying cases complete
explicit conversion, comparing every RGB byte to independent full-frame float64 YUV arithmetic
and every PCM sample to independent integer/Fraction resampling. They include HEVC/open GOP,
AAC edit lists, PCM24 MOV, FLAC at 96 kHz, MP3 at 44.1 kHz, Opus MKV and late/short audio. The other
five retain named direct-qualification rejections. Counted tool reuse, input hashes and index
policies pass, and omission of clock normalization still rejects the edit-list source.

Windows/Linux pass 218/217 Rust tests, lint, and direct_sources, conform, remapping, integration
and agent_costs. The five workflow call counts remain 15/6/12/8/8, with zero failed calls or schema
lookups and unchanged budget ceilings. Windows receives 209,775/46,554/62,609/40,745/185,606 bytes;
Linux receives 209,341/46,426/62,483/40,621/185,480. These are scripted wire measurements, not model
tokens. The material check passes 306 candidate files. The previous lookup commit's 42 deferred
fixtures all passed. This commit uses the ordinary gate/background loop; thorough milestone
proof and points remain unchanged. All remaining requirements of both plans remain in the goal.

## 11 October 2026: exact YUV lookup and long-source index validation

The library now provides `color::Yuv420Converter`, a native 8-bit 4:2:0-to-RGB lookup for the
planned direct decoder. Each table holds all 2^24 RGB triples in exactly 48 MiB and is initialized
once per range/transfer mapping. Equal input/output transfer declarations share a table, bounding
retained storage to six tables/288 MiB; construction can temporarily use another 48 MiB buffer.
The original f64 converter and explicit conform path remain unchanged as the reference. The new
component validates matrix, even positive dimensions and exact source/output buffer lengths.

The normal Rust suite exhaustively checks all 16,777,216 triples for all eight declared
range/input-transfer/output-transfer combinations, with exact equality on Windows and Linux.
A separate nonuniform planar frame compares chroma addressing with the f64 YUV420 path and checks
invalid dimensions and buffer lengths. Windows passes all 216 Rust tests, formatting and lint;
Linux's exhaustive and layout tests pass as well. The material check passes 304 candidate files.
No speed comparison is inferred from these correctness tests.

The source-index foundation's retained 20-minute 1080p30 MP4 passes the independent frame/PCM and
counted-launch fixture: 36,000 frames, 600 keys, 26,400 B-frames and 57,600,000 audio samples. The
2,768,314,141-byte source has a 176,032-byte compressed index; a fresh-process repeat launches only
metadata probing, and source hashes remain unchanged. The earlier history entry's pending long
check is therefore resolved. This is an index storage/correctness result, not a late-preview or
10-second seek/export benchmark. Direct timeline decoding and all subsequent plan stages remain
open. No v1/v2 points, scope or thorough evidence changed; ordinary shipping verification continues.

## 11 October 2026: direct-footage source-index foundation

`media.inspect` now builds a compressed presented-frame and decoded-PCM index for compressed
footage. One incremental frame scan records timestamps, keyframes, picture types and changing
format/color declarations. One audio decode feeds a byte counter and clock reader concurrently,
without a PCM file. Actual decoded sample counts and first timestamps expose AAC padding and
edit-list offsets. The summary reports eligibility/reasons, GOP statistics, audio format and
cache information. It explicitly reports that direct decoding is not yet available; timeline
readiness and renderer acceptance have not been broadened. See [DIRECT_SOURCES.md](DIRECT_SOURCES.md).

Cache keys bind source content, both external tool executables, engine producer and schema.
Compressed entries validate identity/key/schema/payload digest, bound expansion and publish without
overwriting existing files. Source bytes are fully rehashed after building an index. Fresh-process
fixture calls prove that reuse skips both frame scanning and audio decoding. The existing flate2
1.1.10 dependency is now directly selected for gzip; versions/licenses and package count are unchanged.

Windows/Linux pass 214/213 Rust tests and all six targeted fixtures: direct_sources, integration,
conform, transcripts, queue_recovery and render_failures. All 14 short compressed fixtures compare
against independently decoded frame/sample observations and preserve source identities. Windows
lint and the 303-file material check pass. The retained 20-minute fixture is being checked separately;
no long-source seek/preview speed or full stage-1 claim is made here.

The preceding error-recovery commit's background suite passed 48 fixtures and found one transcript
fixture expecting the old two-field error. Its exact expected recognition failure now includes
`retry: changed`; the complete transcript fixture passes on both systems. This commit uses the usual
shipping gate and deferred verification. Thorough progress evidence remains the prior milestone;
no v1/v2 points or scope changed. Remaining direct-decode work includes playback, clock/audio policy,
asset bindings, approved metadata-based hash reuse and the render/seek oracles. All later direct
stages and agent-cost stages 4–5 remain open.

## 11 October 2026: agent-cost stage 3, structured error recovery

Errors now add optional `retry`, `path` and `hint`, with repair values in `detail`. One sorted
registry classifies all 234 engine codes; a Rust source scan checks registration and the exact
public code/class/meaning table. Existing codes and messages, MCP envelopes and successful
responses remain. Paths cover parser failures, nested field prefixes and queued arguments.
Missing references carry up to 20 available IDs and their count; conflicts report both revisions;
occupied outputs suggest an unused sibling; missing folders, migration and unsupported queued
commands provide mechanical guidance. Child-process supervision, saved failures and batch reports
preserve the optional fields. Compact boxed strings avoid enlarging every Result's error variant.

A revision conflict is classified `changed`, refining the plan's ambiguous "same after refresh"
example: an identical stale expected_revision cannot succeed. The recipe must read and reconsider
the current head. Job guidance also respects existing attempt limits: job.resume runs eligible
queued/interrupted attempts and cannot restart terminal failures. No retry policy was expanded.

The separate official-SDK recovery replay fixes three deliberate mistakes in nine calls, without
reading error code/message or looking up schemas. It checks `retry`/`path`/`hint` and uses structured
revision/filename details. Windows sends 2,235 and receives 34,120 bytes; Linux sends 2,191 and
receives 33,974. All five normal recipes retain their 15/6/12/8/8 calls and budgets, zero failures
and zero schema/capability lookups. The compact workspace listing stays 21,043 bytes; normal result
sizes remain within six bytes of stage 2. See [AGENT_COSTS.md](AGENT_COSTS.md) for exact measurements.

Windows/Linux pass 212/211 Rust tests, formatting and lint, integration/SDK, all workflow/recovery
replays and real queue-recovery fixtures. Windows agent-ergonomics also passes. The new queued
failure test proves repair details survive an actual child process and store round-trip while
retaining existing output bytes. The material check passes 301 candidate files. The prior compact
catalog commit's 44 deferred fixtures all passed; this commit uses the usual gate/background loop.
Thorough progress evidence remains the prior milestone; no v1/v2 points or scope changed. Agent-cost
stages 4–5 and direct-footage stages 1–6 remain open; this is not completion of either full plan.

## 11 October 2026: agent-cost stage 2, compact MCP by default

Bare `cutbolt mcp` now lists 17 direct shared-workflow/recovery tools plus `cutbolt_run`.
`--tools full` and `CUTBOLT_MCP_TOOLS=full` retain all 84 direct tools; a flag overrides the
variable. Selection follows the five recorded workflows: five commands occur in multiple
workflows and twelve support discovery/repair, missing media, session recovery, interrupted
jobs or cache capacity. The [measurement document](AGENT_COSTS.md) records the rationale.

The exact compact JSON-RPC listing is 21,201 bytes without a workspace and 21,043 with one,
against preparation's 224,321-byte full workspace response: 90.6% fewer bytes. The largest
compact tool is 2,191 bytes. Tests enforce 40,000 bytes for both listings and 4 KiB per tool;
full listing budgets remain unchanged. An A/B read of the saved `f8d680d` executable and this
build found identical full-mode tool arrays, both with and without a workspace.

Compact schemas omit the default dialect, use a 96-byte exact-time shape summary and bound
optional field descriptions to one clause/120 characters. Required descriptions, full lookups
and strict parsing remain. Default annotation values are omitted, with equivalent effective
hints tested through the wire client and official Python SDK 1.12.3. The SDK retains absent
hints as None, so clients must apply the documented protocol defaults. No universal host claim.

Windows and Linux pass the updated integration/SDK tests and all five workflow replays with
unchanged 15 / 6 / 12 / 8 / 8 calls, zero failures and zero schema/capability lookups. Windows
received bytes are 209,465 / 46,552 / 62,609 / 40,745 / 185,604, versus preparation's 412,758 /
249,511 / 265,568 / 243,704 / 388,563. Linux receives 209,341 / 46,426 / 62,479 / 40,619 /
185,476. The title still costs four calls and 5,073 sent bytes; title simplification remains
stage 4. Default/core byte and call ceilings were tightened; explicit full-mode compatibility
runs retain the original ceilings. No token or speed claim is inferred from byte counts.

Rust tests pass 208 on Windows and 207 on Linux; formatting, Windows clippy and material checks
pass. The preparation engine snapshot's full quick run finished with 61 fixtures passing and
five unconfigured external-runtime fixtures skipped (OTIO, native projects, legacy stores,
speech and segmentation). The old verifier stamped that long run with the newer HEAD at its
end; its per-fixture fingerprints still describe the original snapshot. Quick summaries now
capture the starting revision and include it in `--report`, preventing that misleading label.
Stage 1 commit `f8d680d` passed its shipping gate and was pushed; its deferred checks continue.
No v1/v2 points or scope change. Generated progress/thorough evidence remain stale until a
milestone run, and the remaining stages of both plans stay open.

## 11 October 2026: agent-cost stage 1, consistent instructions and named errors

Completed the quick fixes in [the agent-cost plan](plans/AGENT_COST_PLAN.md).
MCP descriptions now direct scene/template compilation, proxy generation, image-sequence
compilation, audio rendering and conforming through `job.start`. README, usage, native timing,
scene, template and agent-interface documentation agree on the eight native clocks, workspace
roots, resolved identities, concurrent calls and progress notifications. The strategy report
retains its historical figures with a dated measurement/platform note.

Template failures name the parameter, declared type and supplied or binding type. Unknown names
include the available parameter names/types. Existing error codes and read-only behavior remain;
the template fixture asserts the useful error context as well as all existing pixel checks.

`cutbolt_run` advertises `destructiveHint: false` and tells callers to prefer direct tools.
To make that annotation true, it rejects `job.cancel` and `cache.prune`; both are now direct tools
in the compact catalog (33 direct tools plus the router). Routing other direct tools still works.
The wire fixture checks the annotation, direct availability and rejection of both destructive
routes. The default remains full until stage 2's measured compact-catalog change.

Windows and Linux pass `integration` (including the wire and official SDK checks), `templates`,
`agent_ergonomics` and `agent_costs`; Rust tests pass 206/205 respectively. Formatting, Windows
clippy and the repository material check pass. The Windows quick ergonomics run recorded one
wall-time budget overrun under concurrent verification load; correctness passed. No speed claim.
The five workflow call counts remain 15 / 6 / 12 / 8 / 8, with zero failed calls, schema lookups
or capabilities lookups. Windows received bytes are 412,483 / 249,524 / 265,581 / 243,717 /
388,576, versus preparation's 412,758 / 249,511 / 265,568 / 243,704 / 388,563. Linux received
bytes are 412,319 / 249,400 / 265,455 / 243,593 / 388,452. No budgets were loosened.

Preparation commit `9554596` passed its ship gate and was pushed; its deferred checks and the
preparation snapshot's full quick check continue independently. This entry awards no editing
points and changes no scope. Generated progress and thorough evidence remain stale pending a
milestone run; neither plan is complete.

## 11 October 2026: direct-footage and agent-cost preparation

Started both [direct-footage](plans/DIRECT_FOOTAGE_PLAN.md) and
[agent-cost](plans/AGENT_COST_PLAN.md) plans from `c4064df`, which includes the Linux port.
This entry covers preparation, not completion of the plans' later stages.

- Fixed opaque single-clip and gap previews that constructed a 1/25-second temporary clip
  regardless of the project rate. The unmodified release failed the new 24 fps case with
  `UNALIGNED_TIME`. The temporary duration now uses the project's exact frame period.
  `native_timing` independently compares 48 additional PNG previews (clip and gap boundaries
  at all eight native rates) to authored pixels.
- Added the original [footage corpus](FOOTAGE_FIXTURES.md): 14 short codec/clock cases,
  including deliberately reordered B-frames, an offset edit list, VFR, SAR, display rotation,
  HEVC Main/Main10, open/closed GOPs, a 250-frame H.264 GOP and ProRes 422 HQ. The opt-in
  20-minute 1080p30 case has been decoded and checked at exactly 36,000 frames. No generated
  media enters Git. The fixture explicitly reports that direct timeline decoding is not verified yet.
- Added [five SDK workflow replays](AGENT_COSTS.md), with exact JSON-RPC request/response bytes,
  initialization/listing bytes, calls, failures and schema/capability lookups. Both Windows and
  Linux complete all five with no failed calls or lookups. Calls are 15 / 6 / 12 / 8 / 8 for talking
  head / interview / tutorial / revision / handoff. Windows received bytes are 412,758 / 249,511 /
  265,568 / 243,704 / 388,563; the workspace tool listing alone is 224,321 bytes. The title needs
  four calls and 5,043 sent bytes. Explicit per-workflow ceilings now fail regressions.
  These are scripted recipes on six-second synthetic sources, not model trials or recognition claims.
- Registered `direct_sources` and `agent_costs` with the verifier; cost tables print in quick runs,
  and `--report` retains their measurements. Thorough runs can retain the fixture reports without
  assigning new capability points. A fixtures-only mode prepares clean inputs for later fresh-agent trials.
- Rebuilt the shared impact map at `c4064df`: 59 passing fixtures, 2,969 executed functions in
  103 files. It now includes `track_composite.rs`, `readiness.rs`, `delivery/stream.rs` and
  `inspection_cache.rs`. Five optional external-runtime fixtures were not configured.
- Retained the unmodified release externally at
  `C:\DEV\CutboltData\plan-fixes-20261011\baseline-c4064df\cutbolt.exe`, SHA-256
  `cebe27f0f86d126bfb4faec982017041194582ad66b7f89cf2cc81a6c47204b4`.
  Future speed comparisons will alternate before/after runs, record system busy fractions and
  avoid compilation during measured runs. No speed improvement is claimed here.

**User decisions recorded in this chat.** Metadata-gated reuse of a verified source hash is approved
when path, byte count, modification time and OS file ID match, with a full re-hash before publication;
implementation belongs to direct-footage stage 1.6. The final talking-head model trial targets are
approved: at most 15 calls, at most 40,000 received tokens, and no schema lookup. Wire bytes above
are not a substitute for actual model token measurements.

**Verification so far.** Windows `cargo test` passes 206 tests; Linux passes 205. Formatting,
Windows clippy and the material check pass. `native_timing`, `direct_sources` and `agent_costs`
pass on Windows and Linux. The complete generated long source passes on Windows. The end-of-stage
full quick check and ship gate are pending. No v1/v2 points or scope change; `verification/latest.json`
and generated progress remain stale until a milestone thorough run.

## 11 October 2026: background jobs, image directories and speech on Linux

Agents on Linux could not finish a job over MCP:
- `job.start` and `render.start` returned `UNSUPPORTED_PLATFORM`, so media preparation, scene compilation and export were out of reach;
- speech recognition and PNG-sequence export needed Windows.

All of these now run on Linux. This covers strategy item A1 and most of A2 in [HYPERFRAMES_STRATEGY](HYPERFRAMES_STRATEGY.md).

**Changes.**

The job queue ([AGENT_INTERFACE](AGENT_INTERFACE.md), [RENDER_RECOVERY](RENDER_RECOVERY.md)) replaces the Windows job objects on Linux as follows:
- The worker starts in its own session (`setsid`) with null standard handles.
- Each `job-tool` wrapper it starts is killed when the thread that started it ends (`PR_SET_PDEATHSIG`).
- `job-tool` runs its tool as the leader of a new process group, with a forked guardian:
  - the guardian kills the group if the wrapper is killed;
  - once the tool exits, the wrapper kills whatever the tool left running, before collecting the tool's status, so the group ID cannot be reused in between.
- A queued command (`job-command`) leads its own process group:
  - its supervisor ends the group once the command exits (again before collecting it), or after the grace period on cancellation;
  - the stall watchdog sums the CPU time of the group's processes from `/proc`;
  - when its worker goes (input ends without a stop line), the command cancels itself and kills its own group after the grace period.
- Named events stay Windows-only. Linux waits use the existing polling fallback.

Other areas:
- **Image directories** ([EXPORT_FORMATS](EXPORT_FORMATS.md)). `png_sequence` exports publish with `renameat2(RENAME_NOREPLACE)`, then flush the parent directory.
- **Speech** ([TRANSCRIPTS](TRANSCRIPTS.md)).
  - On Linux the supervisor starts directly under `unshare -Urnpf` and reads files by their own paths.
  - `runtime.distribution` is now optional: required on Windows, rejected on Linux.
  - Capabilities list `platforms` for jobs and recognition.
- **Not ported.**
  - Audio recording (WASAPI) stays Windows-only; the draft 1.0 roadmap lists this as an open decision.
  - macOS still reports `UNSUPPORTED_PLATFORM` for all of these.
- **Dependency.** New direct dependency libc 0.2.189 (Unix only), already in the lockfile ([DEPENDENCIES](DEPENDENCIES.md)).
- **Production coordinator.** It accepts POSIX manifest paths, and runs the narration worker directly on Linux. Its fixture's offline checks pass on Linux; the narration launch itself has not been run there.

**Fixtures made platform-neutral** (test code only):
- process handles use pidfd system calls;
- peak memory and process trees are read from `/proc`;
- disk-full codes accept 28 (`ENOSPC`) as well as 112;
- the copied-ffprobe case keeps the execute bit and names the build's libraries;
- the production stand-in font is chosen per platform;
- `CREATE_NO_WINDOW` is used only on Windows.

Two tests now check the Linux behaviour itself:
- On Linux, file names are exact, so the queue's "same file, other spelling" case becomes an immediate `OUTPUT_RESERVED` at submission.
- A speech runtime that names a WSL distribution is refused on Linux.

Off Windows, `tools/verify.py` skips three fixtures and names the reason:
- `recording`: Windows audio capture;
- `audio_repair` and `transcription`: their fixture speech is synthesized with Windows System.Speech voices.

**Verification.**
- **Windows.** `cargo test` (206) and clippy pass. These fixtures pass: integration, queue_recovery, render_failures, transcripts, cache_previews, registry, production, unicode_text, audio_routing, reframing, audio_repair, long_form_4k, long_form_stress, recording. Transcription was not run (no runtime configured for this run).
- **Linux.** WSL2 Ubuntu 22.04; the environment is in [DEPENDENCIES](DEPENDENCIES.md). Clippy `-D warnings` and `cargo test` (205) pass. Every fixture was listed with `--only`:
  - 54 passed, including integration (MCP jobs, tree cancellation, worker crash), queue_recovery and render_failures;
  - 9 were skipped:
    - external runtimes not configured: interchange, native_projects, portable_projects, segmentation;
    - no `--decode-device`: delivery_profiles, acceleration;
    - Windows-only: transcription, recording, audio_repair;
  - 1 failed: `hdr`. Its independent reference uses FFmpeg's `zscale`, which this FFmpeg build lacks.

  A full run stops earlier, at `tests/repository.py`: Git 2.34 has no `worktree add --orphan`.
- **Speech, both platforms.** The same `media.transcribe` job ran on the 5 October demo narration `s1.wav`: 25.1 s through WSL from Windows, 21.9 s natively on Linux. Both returned the same 23 words, with identical starts, ends, alignment records and probabilities.

No points change. Platform parity is a separately reported score in the draft v2 baseline, which is not adopted. Evidence (`verification/latest.json`, PROGRESS.md) is not refreshed by this commit.

## 6 October 2026: track renders and previews seek their sources

Findings 38 and 41 of the effects reel (`C:\DEV\CutboltData\demo-vfx-20261006\FINDINGS.md`): every picture input of a track render was opened at its start and cut with `trim=start_frame=...`, so a late range or frame decoded every earlier frame of its sources. A 12-frame export at 111.6 s took 4.0 s against 1.65 s at 13.2 s, because the full-length caption overlay was decoded up to the range, and `preview.frame` took 2.3-7.4 s per frame.

Changes ([TRACKS](TRACKS.md#seeking)):
- **Seeking.** Each picture input starts a third of a frame before the earliest frame read from it (FFmpeg's input `-ss`). Each read then keeps its frames by time (`trim=start=...:end=...`, counted from the seek) instead of by count from the file's start. This covers:
  - the base picture graph, transition endpoints and nested overlays, with one input per asset sought to its earliest read;
  - the compositor's per-clip overlay decoders and transition incoming-side decoders;
  - the single-clip `preview.frame` path, which used `select=eq(n,K)`.

  Inputs read from frame 0 keep exactly their old arguments.
- **Why it is exact.** Inspection already ties frame `n`'s timestamp to `n` periods at the container's precision. Every boundary lies a third of a period (5.5 ms at 60 fps) from every frame time. The container clock, the seek offset and the trim each round by at most half a millisecond on the 1 ms and finer clocks inspection accepts, and a coarser clock that passes inspection divides the period. A seek that landed late could therefore only lose frames, never show others. This was checked by hand: on a source missing frames 100-102, 12-frame windows from frames 97, 100 and 101 returned exactly their 9 or 10 surviving frames.
- **Counts.** Every reader of a picture already requires its exact frame count: compositor decoders, render verification, the streamed encoder and preview frame sizes. So a lost frame fails the render. One filter could hide a loss: nested overlays stack base and overlay with `hstack`, which repeated the last frame of a shorter input. It now ends with the shorter input (`shortest=1`), which gives the same output when the counts match.
- **Sound.** When one graph also mixes an asset's sound, the sound keeps its own input from the start, because PCM packet times are only checked to the millisecond. The pictures get a sought input of their own.
- **Argument limit.** Seeking adds options. A graph whose arguments would then exceed the 24,000-character limit is built without seeking, as before. On the reel the base graph got shorter (8,896 to 8,808 characters), since time trims are shorter than frame trims.
- **Unchanged.** Renders of sequential (untracked) timelines, one input per clip, still decode from frame 0.

Measured with release builds of main `7aa6a6c` and this change, warm inspection caches, alternating order over four rounds; the machine was 10-24 % busy. Workspace `C:\DEV\CutboltData\demo-vfx-20261006\narration`, project `cutbolt-effects-reel-finish-d` (172 s, 1080p25, a full-length caption overlay, picture-in-picture, a montage of mid-scene snippets, 15 transitions). CPU is the whole process tree's user and kernel time, from a job object. Scripts and results are in `remeasure/seek-20261006/scripts/` there.

| Request | main `7aa6a6c` | Seeking | CPU s, before → after |
| --- | --- | --- | --- |
| H.264 export, 12 frames at 111.6 s | 3.57-3.70 s | 1.06-1.13 s | 31.6 → 3.7 |
| H.264 export, 12 frames at 13.2 s | 1.35-1.41 s | 1.03-1.07 s | 10.1 → 3.6 |
| H.264 export, 8 s across the montage (153.6 s) | 9.97-10.14 s | 5.52-6.13 s | 144.9 → 63.3 |
| `preview.range`, 12 frames at 111.6 s | 3.86-4.03 s | 1.33-1.35 s | 31.6 → 3.3 |
| `preview.range`, 8 s across the montage | 13.68-14.02 s | 8.88-9.17 s | 130.7 → 47.0 |
| `preview.frame`, finding 38's 12 frames | 48.5-49.9 s in all; 1.4-5.3 s each | 8.4-8.6 s in all; 0.5-0.9 s each | 580 → 35 |
| Plain cut (`cutbolt-effects-reel`), its sources short scenes | 0.9-3.2 s | the same | the same |

Every request made the same number of processes before and after. Every output was identical:
- exports by the timeline digest of the frames the encoder received and by file hash;
- ranges by the decoded MD5 of all streams;
- frames by pixel digest.

Full `render.run` renders of both projects decoded identically: the finished timeline in 166.5-167.5 s against 167.6-169.7 s (CPU 570-574 s against 601-609 s), and the plain cut in 157-161 s either way. An earlier comparison against `5d26a3d`, before transitions moved into the compositor, also gave identical outputs throughout, in five rounds including both full renders. There the montage range stayed bound by the `blend` filter, but used 35 % less CPU.

Tests: `cargo test` (a new unit test of the seek and trim arguments at 25 fps and 30000/1001) and clippy pass. These fixtures pass in quick mode: tracks, overlays, transitions, delivery, scenes, sequences, native_timing, proxies, track_edits, cache_previews, multicam, timeline_edges and audio. No points change. Evidence (`verification/latest.json`, PROGRESS.md) is not refreshed by this commit.

## 6 October 2026: exact animated GIF, and one-clip H.264 video without a crash

Findings 46-49 and 58 of the VFX demo (`C:\DEV\CutboltData\demo-vfx-20261006\FINDINGS.md`).

**H.264 video only (finding 47).**
- **The failure.** `export.run` with `h264_aac` and `streams: "video"` failed with `TOOL_FAILED: Assertion best_input >= 0 failed at ...ffmpeg_filter.c:1923` on a one-clip sequential project. With `audio_video` the same export succeeded.
- **The cause.** The streamed encode sent the mix it did not deliver to an `anullsink` inside the filter graph. FFmpeg 7.0 could finish the picture while that sink still awaited the mix's end. Its graph scheduler then reported "need input" with every input already closed, and the input chooser asserted.
- **Reproduction.** On main `5d26a3d`, but not with the gyan build: this session ran on Linux with a static FFmpeg 7.0.2 build. One appended clip spanning its whole source failed in 3 of 3 runs, both with the delivery fixture's 192 x 128 chart and at 1080p. In these runs a clip ending inside its source and several clips with a gap escaped it; the demo found placed tracks did too.
- **The fix.** The unused mix now goes to a real null output (`-map [aout] -c:a pcm_s16le -f null -`), which reads it to its end; two-pass first passes too. Where the old graph worked, the new one writes byte-identical files: video only and with audio, one- and two-pass.
- **Regression.** `delivery.one_clip_video_only` exports one clip spanning the chart source as video only and with audio, and checks the encoder's frames and the decoded frame count. It failed 3 of 3 times on the old engine and passes on the new.

**GIF (findings 46 and 58).** The demo made its pixel-art GIFs with FFmpeg `palettegen`/`paletteuse` from Cutbolt's PNGs. Even with a palette per frame, some colors moved by one level, although no frame had more than 122 colors. New `profile: "gif"` ([EXPORT_FORMATS](EXPORT_FORMATS.md#animated-gif)):
- **Encoder.** Original Rust from the public GIF89a specification: each frame has a local color table holding exactly its colors. A frame over 256 colors fails with `TOO_MANY_COLORS`, naming the first such frame and how many exceed; nothing is quantized. Later frames store only the rectangle that changed. Video only, and no `input_transfer`: values are written unchanged.
- **Repetition.** `gif.plays`: omitted loops endlessly, 1 plays once, n writes a NETSCAPE repeat count of n - 1.
- **Delays.** Whole centiseconds: exact at 25 and 50 fps. `gif.timing: "nearest_centisecond"` accepts 24, 30 and their 1000/1001 rates, starting each frame within half a centisecond and reporting `maximum_start_error`; 60 fps is refused.
- **Verification.** The engine decodes every frame with FFmpeg's GIF decoder and requires the lossless render's RGB digest and every frame's timestamp.
- **Fixture.** New `gif` fixture, registered in `tools/verify.py`: 196 frames over eight exports at 25, 50, 30 and 24000/1001 fps, from 8 x 8 to 200 x 150. A pixel-art loop has 108-122 colors per frame and 5,742 over 58 frames, led by colors one level apart; noise frames of exactly 256 colors force LZW table clears. Every frame is decoded by FFmpeg and by an original Python GIF reader and equals the reference render. Frames of 257 and 300 colors are refused; with invalid requests and an occupied output, 20 requests are rejected.
- **Speed.** Fifty 1080p frames of changing 4 x 4 pixel art export in 7.1 s with a release build, 6.0 s of it the lossless render, and make 17.3 MB.
- **Not run here.** The demo's `loop.mkv` and `prism.mkv` were not available in this environment; the profile has not been run on them.

**Docs (findings 48 and 49).**
- [EXPORT](EXPORT.md#explicit-color-interpretation) gains a measured table: with `srgb`, authored 31 decodes as 15 (16 as 4, 64 as 46, 128 as 113); with `bt709`, as 30.
- [Pixel art and 4:2:0 color](EXPORT.md#pixel-art-and-420-color) measures a synthetic high-contrast pixel-art chart through 4:2:0 alone: 58.7 % of pixels more than 24 levels off at 1 x 1, 41.6 % at 2 x 2 and 23.1 % at 4 x 4, within 1.2 percentage points of the encoded results.
- [Choosing a web or social delivery](EXPORT_FORMATS.md#choosing-a-web-or-social-delivery) sits next to the GIF section.

Verification on Linux, with FFmpeg 7.0.2 first on `PATH`:
- **Rust.** `cargo test`: 189 library tests pass. `jobs::pool::tests::jobs_writing_the_same_path_keep_submission_order` fails on Linux before and after this change, since it asserts Windows drive-letter paths. `cargo clippy --all-targets -D warnings` reports only `jobs.rs` items that are unused off Windows, as before.
- **Quick fixtures.** `delivery` and `gif` pass; `gif` also passes on FFmpeg 6.1.1.
- **The rest.** `export_formats` fails at `png_sequence`, which needs Windows; a scratch copy without its `png_sequence` cases passes (400 frames). `delivery_profiles` needs a CUDA device; a scratch copy with software decodes in place of CUDA passes.

No points change. Evidence (`verification/latest.json`, PROGRESS.md) is not refreshed by this commit; the Windows quick run of `export_formats` and `delivery_profiles` is still owed.
## 6 October 2026: rejections name the field, the value and the bound

Six findings of the VFX demo (`C:\DEV\CutboltData\demo-vfx-20261006\FINDINGS.md`, items 3, 11, 12, 34, 57 and 13) were rejections an agent could not act on without guessing. Error codes are unchanged; the messages now say which rule failed, where and by how much.

- **Curves (`INVALID_ANIMATION`).**
  - One message used to cover key times past the end, denominators over 1,000,000 and values out of range, with no layer, curve or key. Each rule now has its own message with the full field path, the value and the bound, for example `layers[0] (title).animation.opacity.keys[1].time: 34/5 s (6.8 s) is past the end of the 168/25 s (6.72 s) duration; key times must lie within 0..duration`. Stretched keys name the first one past the end.
  - Paths cover layer animation, spatial transforms with stabilization compensation, masks, effects (`effects[1].animation.hue_shift_mdeg.keys[1].value: 400000 is outside the property's range -360000..360000`), chroma keys, geometry nodes, camera and lights (`geometry.nodes[0] (card).transform.rotation_mdeg.animation.z.keys[1].value: 720000 ...`), expressions' base curves, audio gain and routing curves, and reframing keys.
  - Equal-time keys name both keys; retime errors name their field. Static grade, mask, spatial and geometry values out of range name their field as well.
  - A new `At::under` joins a nested field path to its owner's with a dot, so each level adds only its own field.
- **Stabilization, tracking and reframing.**
  - `LIMIT_EXCEEDED` states the requested count and its terms: frames, (2 x search radius + 1)^2 candidates, 26 comparisons per candidate for stabilization's sub-pixel refinement, and patch area, per segment.
  - Tracking failures state the measurement and the bound it missed: the reference patch's deviation against five levels, correlation and uniqueness margin (now separate messages), step and acceleration lengths, whole-canvas change, an ambiguous seed's match.
  - In stabilization they are prefixed `segments[i].regions[j]`, in reframing `segments[i].selection` with the request's index (reframing sorts segments by start). Their layer frame is now the layer's: before, a failure at layer frame 35 in a segment starting at 32 said frame 3.
  - Segment validation names the segment.
- **Missing output folder.** `IO_ERROR` names the folder, the output and the `output_root` to create it in, instead of the bare OS error. Outputs still never create folders, as documented. `job.start` now rejects a missing folder at submission, as `arguments.output`, rather than in the worker.
- **Partial tracks (finding 13).** `TRACKING_UNRELIABLE` from `tracking.inspect` carries `error.detail` with `failed_layer_frame` and the observations accepted before it, so a caller can shorten the layer. Errors gain an optional `detail`, omitted when empty. Stabilization and reframing leave it out, because their segment windows have their own clocks. The tracking capability's `failure` reads `reject_without_mask_or_scene_reporting_accepted_observations`.

New unit tests assert the messages: the four demo curve cases end to end through scene preparation, plus retime and key counts, tracking, stabilization, reframing, `render::destination` and `job.start`. These ran in a Linux container, not on the Windows development machine:
- **Rust.** `cargo fmt --check` passes. `cargo clippy -D warnings` reports only the Windows-only job runner's dead code, as the parent commit does on Linux; with that lint allowed it is clean. `cargo test` passes 194 of 195; `jobs::pool::tests::jobs_writing_the_same_path_keep_submission_order` asserts Windows drive paths and fails identically at the parent commit.
- **Fixtures.** No fixture asserts the changed messages; those exercising the changed paths ran in quick mode with Python 3.13, NumPy 2.5 and Pillow 12 in place of the pinned Windows versions.
  - Passed: tracking, stabilization, animation, easing, grading, keying, selection, compositing, spatial, geometry, templates, expressions, audio, scenes.
  - Passed with a `/proc` stand-in for the Windows working-set probe: reframing, audio_routing.
  - Not completed: proxies passes its `IO_ERROR` cases, then stops at background jobs, which need Windows. tracks fails a PCM comparison identically with the parent commit's engine.

No points change. Evidence (`verification/latest.json`, PROGRESS.md) is not refreshed by this commit.

## 6 October 2026: scene transitions in production manifests

Finding 33 of the effects reel (`C:\DEV\CutboltData\demo-vfx-20261006\FINDINGS.md`): `production.py build` rendered each scene to exactly its length in the timing plan, so a track transition between two scenes had no source handle and failed with `INSUFFICIENT_HANDLES`. The reel's finishing pass worked around it by script. It re-rendered twelve scenes 12 frames longer, extending the layers that reached each scene's end, and replaced every picture clip before setting the transitions.

Changes ([PRODUCTION](PRODUCTION.md#transitions)):
- **Manifest.** A scene's optional `transition: {kind, frames}` leads into the next scene. The kinds are the engine's four video transitions. `check` lists each one. `check` and `build` refuse:
  - unknown kinds and fields;
  - `frames` that is not a whole number of at least 1;
  - a transition on the last scene;
  - `frames` longer than the shortest the next scene can be: its fixed duration, a silent title's bars, or `timing.min_scene` on the snap grid.
- **Handles.** The outgoing scene renders `frames` past its end; its clip keeps the scene's length. The transition starts on the cut (`before` 0, `after` its frames), so no scene moves and the narration stays in place.
  - In a template scene, layers that last until the end play on through the handle: Pip keeps moving and the clouds keep drifting. The beat's timing still follows the scene's length.
  - In a hand-written recipe, layers that reach the scene's end are extended and play on by their own `end` policy; an `audio_mix` is padded.
- **Cut and reconciliation.** Each transition is `x-<scene>` on the picture track. `reconcile()` sets the transitions that changed, including those removed with a re-placed clip, after removing any the target lacks. The arrangement check compares transitions by ID.
- **Keys.** A new kind changes only the cut. A new length, or adding or removing a transition, also changes the outgoing scene's recipe. Timing, captions, the mix and the other scenes keep their keys. Recipes without a transition are byte-identical to before: every beat type at four lengths was compared with the previous code. Existing productions therefore keep their scene renders.
- **`production.py resolve`** (from the entry below) writes a scene with a transition with the same handle as a build, so the build still finds that recipe.
- **Fix.** The cut stage now reconciles a saved head that moved since its receipt, as PRODUCTION.md already described. Before, a build with an unchanged manifest reused the receipt: an edit made directly to the project stayed in the head, and the export rendered the recorded revision.

Tests (`tests/production.py`):
- **Offline** (four new checks):
  - 10 manifest rejections, `check`'s listing, and the next-scene bound against `plan_timing` with an empty take.
  - Every beat type built 40 frames longer. Through `scene.inspect`, each layer's parameters and shown image match the scene without a handle on every frame up to its end. In the handle every Pip shows more than one pose and every cloud moves on.
  - Three hand-written scenes through the scene and cut stages. Handles of 6 and 4 frames render only the two outgoing scenes, and `preview.frame` two frames into the dissolve matches the exact mix of both stage colours. A new kind is one operation and re-renders nothing. A new length re-renders one scene in five operations. A transition replaced by hand is put back in two operations; without the fix this step fails.
- **Full run** (PixelForge, Qwen and the speech runtime, `C:\DEV\CutboltData\production-transitions-20261006\fixture-1`):
  - adding a 12-frame dissolve from `one` into `two` (`--until cut`) built exactly `scene:one` and `cut`, in 6.4 s;
  - changing it to `wipe_left` built only `cut`, in 1.0 s;
  - changing it to 8 frames built `scene:one`, the cut, export, review and speech check, in 52.4 s.

  No clip or take moved, and scene boundaries and duration matched the build before. The review found no black and matching timing, and `preview.frame` inside the effect names `x-one`. Its export took 26.3 s, against 13.7-14.3 s for the same film without the wipe.
- **Captions** were checked by hand on that film: rendered 20 frames past its end, scene `one` burns in scene `two`'s first caption at the same timeline time as `two` does.

These fixtures pass in quick mode: production, offline and full. No Rust changed. No points change: the coordinator is agent tooling outside the scored editing coverage. Evidence (`verification/latest.json`, PROGRESS.md) is not refreshed by this commit.
## 6 October 2026: productions burn captions as one overlay, report words heard without narration, and estimate length from letters

Four more findings of the effects reel (`C:\DEV\CutboltData\demo-vfx-20261006\FINDINGS.md`), in the coordinator only:
- **Finding 28.** With `delivery.captions.burn_in`, every scene recipe got the captions as text layers (`captions.scene`). A scene with `geometry` must bind every layer to a plane, so the reel's first build failed after 37 s with `INVALID_GEOMETRY: captions.scene: Geometry must bind every scene layer exactly once`. The message did not name the scene (`depth`), and `check` did not catch it. The reel turned `burn_in` off and burned the captions in by hand in its finishing pass.
- **Finding 44.** The speech check heard `Thanks for watching!` over the music-only end card and no warning said so. The engine side is the entry below.
- **Finding 29.** The override log printed every cue use: 104 entries for the grade scene.
- **Finding 23.** `check` estimated 154.6 s; the takes made a 172.3 s film.

Changes ([PRODUCTION](PRODUCTION.md)):
- **Burned-in captions** ([burned-in captions](PRODUCTION.md#burned-in-captions)). A new `caption-overlay` stage renders the caption draft once, over the whole film, with `captions.render`, as the reel's finishing pass did. It uses the audio timeline for the canvas, rate and length, the template's layout, and its own job lane, so it runs while the scenes render.
  - The cut adds a `captions` track (`alpha_over`) above the picture, with clip `c-captions` from the start to the end; without `burn_in` the track stays empty.
  - Scenes carry no caption layers. Every kind of scene takes captions, captions use none of a scene's 64 layers, and a caption change renders only the overlay. Existing productions render every scene once more, because their recipes lose the caption layers.
  - `reconcile` adds tracks the saved head lacks, empty and on top, and puts the tracks in the target's order. The pre-save check now compares track order, which decides how video tracks composite.
  - A scene stage error names its scene when the message does not already.
- **`SPEECH_WITHOUT_NARRATION`.** A new speech-review warning for words heard where no narration clip plays: a word whose middle is further than the comparison's tolerance from every narration clip. Overlapping recognition windows split their overlap at its middle, as the review does, so shared words count once. Words less than a second apart are listed as one run, such as `"Thanks for watching!" at 165.52-170.85 s`.
- **The cue log** names each distinct cue once and counts the uses: the reel's grade scene now prints 15 cues and "(88 uses)".
- **The length estimate.** Each take is estimated as 1.12 s plus its letters and digits at 11.36 a second. This was fitted to all 37 `ryan` takes of five productions on this machine, at seeds 5, 7, 11 and 23. Single takes came within -26% to +32%, each production's narration within -3% to +6%. Words were a worse predictor, because technical words are long: the reel's 338 words made 147.8 s of takes (2.29 words/s), not the assumed 2.6.
  - `check` reports `film_range` and `narration_range`: the film planned with every estimated take 10% shorter and longer. `MUSIC_MAY_END_EARLY` uses the range's top. A fixed-duration scene warns `NARRATION_MAY_OVERFLOW` when its estimated take, 30% longer, would not fit.
  - The three measured films fall inside their ranges: the reel 172.3 s (estimated 176.2 s, 161.3-192.0), part two 96.0 s (90.2 s, 86.4-99.8) and the proof 44.6 s (46.6 s, 42.7-50.4).

**The reel rebuilt with `burn_in: true`** into `C:\DEV\CutboltData\captions-overlay-20261006` (a copy of its manifest, and `production-config.json` pointing at a pinned release build of this branch):
- The build succeeded in 340.6 s with no warnings, including fresh narration (68 s).
- The overlay of 44 cues took 77.1 s beside the scenes (47.0 s for 13) and the mix (82.3 s), so the cut waited 17.5 s for it after the mix.
- `depth-44s.png` and `title-3s.png` show captions over both 3D scenes.
- The speech check heard 335 of 338 words.
- The machine was 63% busy with other sessions, so the export (128.7 s) and speech check (159.2 s) are not comparable with the demo's 72 s and 65 s.
- **What the overlay costs** (`ab_export.py`, `split_render.py` in that folder, alternating runs):
  - **Export.** The same revision exported with and without the captions track took 130.7 and 101.0 s with it, and 109.0 and 106.7 s without, at 31-100% busy: no cost above the load's noise.
  - **`captions.render`.** The 172 s track alone took 37.3-44.1 s on a lightly loaded machine, and 98.0 s under heavy load. Three parts rendered at once took 23.5-32.3 s, so rendering windows in parallel would save about a third; that is not done here.

Tests, in `production`:
- **Captions over a 3D scene.** The fixture's 3D gallery override is refused by `captions.scene` with `INVALID_GEOMETRY`. The scene stage renders it, the overlay stage renders a one-cue overlay, and the cut lands on a project saved without the captions track. The tracks then read picture, voice, music, captions (`alpha_over`). A reference export differs from the gallery only inside the caption box (4,004 pixels at frame 40) and equals it at frame 100, after the cue.
- **Order.** The stubbed build checks that the overlay starts after the captions and finishes after the scenes have started.
- **Warnings.** The reel's phrase across two overlapping windows: three words in one run. A narration clip over it, or a failed recognition, reports nothing.
- **The cue log.** A recipe that uses "zooms" four times logs it once, with "(8 uses)".
- **The estimate** against hand-computed figures for the four-scene fixture film: 10.58 s of narration (9.52-11.64), 21.12 s (20.64-22.08).

No points change. Evidence (`verification/latest.json`, PROGRESS.md) is not refreshed by this commit.

## 6 October 2026: the speech check matches British spellings, and speech evidence needs a share of heard frames

The effects reel (`C:\DEV\CutboltData\demo-vfx-20261006\FINDINGS.md`) found two faults in the speech check:
- **Finding 31.** "neighbour" and "Colour", heard as "neighbor" and "Color", counted as differences: 333 of 338 words.
- **Finding 44.** Every build heard `Thanks for watching!` over the music-only end card (165.52-170.85 s). The build gave no warning, because 98.5% clears the 95% threshold.

**Why `fb9747b` did not stop the phrase.** The reel's engine, `6e3d7d3`, predates that change: its speech reviews carry worker `5bc3629b…`, so the gate never ran in the demo. The reel's mix was replayed with `export.review` on a release build of `5d26a3d` (worker `7771e9be…`), and it still heard the phrase:
- **The window.** The end card shares its recognition window (115-172.32 s) with the last minute of narration, so the window was decoded.
- **The bed.** The acoustic model reads this bed as a few scattered letters a second ("OTUR", "ORS OR"): 1-6 frames a second that are not blank, against 9-32 in the narration. Both earlier demos' beds read as blank.
- **The rule.** One heard frame kept a whole segment. The phrase's CTC spans held 13 heard frames out of 203 (6.4%). Every narrated sentence of the reel had about 39% or more, and every narrated word at least 20%. Whisper gave "Thanks" a probability of 0.012, and its alignment scores (116, 382 and 74 milli) were the lowest of all 343 words.

Changes:
- **Spelling variants** (`src/spelling.rs`, used by `export.review`'s comparison). Two words match when they differ in one place by one of eight British and American patterns: `our`/`or`, `ise`/`ize` and kin, `re`/`er`, `ogue`/`og`, `ence`/`ense`, `ll`/`l`, `ae` or `oe`/`e`, and `ageing`/`aging`. A list of 26 whole words covers the rest, such as `grey`/`gray`. Each pattern needs letters around it, so "four" and "for", "filled" and "filed", "prise" and "prize", "acre" and "acer", or "shoes" and "she's" stay different. The comparison reports `spelling_matches` ([USAGE](USAGE.md)).
- **Segments** (`tools/transcribe_worker.py`). A recognized segment needs 15% of the frames of its words' CTC spans heard (`HEARD_SHARE`), not one frame.
- **Uncovered sounds.** With the phrase dropped, the uncovered-speech detector reported the bed's letters instead: `OROTURN ORS ORURND` at 163.68-171.8 s. Single letters grow over a continuous bed and merge into one long sound. A sound now needs the same 15% from its first letter to its last. The bed's merged sound had 20 of 273 frames (7%). Over its whole grown extent, the morning demo's "um" had only 14% heard, which is why the share is taken between the letters: there it reads its two letters side by side ([TRANSCRIPTS](TRANSCRIPTS.md#speech-evidence)).

Results, replaying the reel's mix with this build: 340 words heard, 335 of 338 matched (99.1%), and four differences: "Green" heard as "Grain" twice, an extra "Pip", and "Expressions" as "Expression". The phrase is listed as an `unheard` note, and no uncovered sound remains. The probes are in the session scratchpad only; the replay inputs are the demo's `narration/reviews/mix-r3-0b6f074d-4.wav` and its transcripts.

Tests:
- `cargo test`: 26 variant pairs both ways, 17 distinct pairs, and the reel's sentence through the comparison (6 matched, 3 by spelling, "Four green" against "For grain" one difference).
- `transcripts`: its independent comparison oracle reads the documented patterns as regular expressions and adds a British script heard in American spelling: 5 matches by spelling, "four." and "for." one difference.
- `transcription` (WSL worker rules): a stock phrase with 2 of its 30 frames heard is dropped, and kept with 5; scattered letters over a continuous bed are left out, and the same sound read as "um" is kept.

No points change. Evidence (`verification/latest.json`, PROGRESS.md) is not refreshed by this commit.

## 6 October 2026: hand-written scenes cue scene-level curves and frame holds, preview without a build, and take numbered footage

The VFX demo (`C:\DEV\CutboltData\demo-vfx-20261006\FINDINGS.md`) wrote its scenes as [hand-written recipes](PRODUCTION.md#hand-written-scenes) and hit four limits:
- **Finding 4.** Word cues worked for a layer's start and end and the keyframes inside it, but `geometry` and `expressions` were walked with no clock, so a cue there was refused. The 3D gallery hard-coded its camera and lamp times to one narration pass.
- **Finding 5.** Frame holds were fixed lengths, so a pose sequence could only be anchored by its layer's start.
- **Finding 2.** `scene.still` needs plain times and only `build` resolved cues, so the demo re-implemented the resolver (`scenes\lib.py`, `scenes\preview.py`).
- **Finding 7.** The reel's manifest declared 527 inputs, 375 of them numbered footage frames, one `{"input": name}` each.

Changes, in the coordinator only (no engine change):
- **Scene-clock cues** (`override.py`). A cue time may be any `time` in `geometry` (node transforms, the camera, lights) and the `value` of a scalar `literal` in `expressions`. Both resolve to scene time, since geometry curves and the expression `time` run on the scene's clock. They must land inside the scene (`OVERRIDE_TIMING`), and they appear in the report as layer cues do. `temporal` takes none: its shutter angle and phase are degrees, not times.
- **Holds until a word.** A frame's `hold`, in a layer's `frames` or a tile's, may be `{"until": <cue time>}`. The frame lasts from where it starts (the layer's start plus the earlier holds) until the word, so the next frame starts on that word's frame. A word no later than the frame's start, or after the layer's end, fails with `OVERRIDE_TIMING`; a bare cue as a hold is refused with a hint.
- **`production.py resolve MANIFEST SCENE --root DIR [--still T ...]`** resolves a hand-written scene from the last build's alignment (`align:<scene>`) and take length (`timing`), with the current manifest, recipe and inputs. It writes the recipe under the name the build gives it, and renders stills with `scene.still` to `previews/`. It refuses a changed script (`STALE_ALIGNMENT`), a scene with no aligned take yet (`NOT_ALIGNED`), a template scene and a time past the scene's end, and holds the coordinator lock. The build's cue resolver is now one function both use.
- **Sequence inputs** (`manifest.py`, `pipeline.py`). An input may be `{"sequence": "C:\\...\\track_####.png"}`: every PNG the pattern numbers, without gaps, at most 10,000. A recipe names a frame as `{"input": "track", "frame": 12}`. The build copies each frame by content to `sources/track/<number>-<sha12>.png` in one receipt keyed by every frame's SHA-256. The scene's key holds the identity of every frame it shows (`request.override.frames`), so a changed frame re-keys only those scenes.

Recipes that use none of this resolve to the same bytes and report as before, so existing scene keys are unchanged.

Tests, in `production`:
- **A 3D gallery override.** The camera drifts between "drifts" and "left" (frames 21-29) and the lamp warms from "lamp" to the end of "warms" (51-65). An expression literal dims the wall from "frame" (81). The second footage frame holds from 18 until "second" (74). `scene.inspect` confirms each one. A tile's hold until a word is checked on the resolved recipe.
- **Keys.** Changing footage frame 2 re-copies that frame alone and re-keys the scene; the same frames reuse it.
- **Refusals.** 28 manifest-time rejections, up from 16. Among the new ones: a bare-cue or `"end"` hold, cues in `temporal` or a `retime`, sequence patterns with gaps, wrong padding, no `#` or no match, and sequence references without a frame or out of range. Five new build-time refusals cover holds before their frame or after their layer, geometry and expression cues outside the scene, and an unheard geometry cue.
- **`resolve`.** From stand-in `timing` and `align` receipts, the CLI plans the 4.5 s take at 5.28 s, lists the same cue frames, and writes the recipe the scene stage then renders under the same name. Its stills at frames 15 and 75 equal those frames decoded from the render. `check` lists the sequence, and `resolve` returns `NOT_AN_OVERRIDE`, `INVALID_TIME`, `NOT_BUILT` and `STALE_ALIGNMENT` where it should.

The production fixture passes in quick mode on Linux, in a cloud session, where it needed three local changes that were not committed: manifest paths without a drive letter, check_quality's engine calls made directly (the job queue needs Windows), and Liberation Sans standing in for Arial. It has not run on Windows. No points change. Evidence (`verification/latest.json`, PROGRESS.md) is not refreshed by this commit.
## 6 October 2026: track transitions are mixed in the engine

The effects-reel demo (`C:\DEV\CutboltData\demo-vfx-20261006`, FINDINGS.md item 40) found transitions to be the slowest part of a finished export. Its finished film, `cutbolt-effects-reel-finish-d`, has:
- 172.32 s of 1080p25;
- 15 transitions of 12–16 frames on the picture track;
- three overlay tracks, one of them a full-length caption overlay.

On main `6e3d7d3` it exported to H.264 in 295–314 s, against 72 s for the same cut without track effects. Each transition was an FFmpeg `blend=all_expr` expression, evaluated per pixel and plane on the graph's single filter thread: about 0.55–0.6 s per 1080p transition frame.

The changes:
- **Top-level video transitions are mixed by the engine** (`track_composite.rs`), like the top-level overlays.
  - Where a transition shows on the visible track, the base graph emits its outgoing side. One more FFmpeg decoder per visible run of the transition supplies the incoming side as raw planar RGB.
  - The engine mixes the incoming side in before the overlays above. It evaluates the documented equations in integers, in parallel row bands:
    - a dissolve frame is `L + steps[R - L + 255]`, from a 511-entry table of `floor((sk + n) / 2n)` with k = 2i + 1;
    - a dip frame maps the one side whose weight is positive through a 256-level table;
    - a wipe frame copies whole columns of each row.
  - A window with a visible top-level transition now goes through the engine compositor even without overlays. `render.plan` lists the runs under `compositor.transitions`.
  - Video transitions inside nested sequences and all audio transitions keep their FFmpeg expressions.
- **Compositor decoders start early.** Transition and overlay decoders used to start only when their first frame was due, so each process start and first decode stalled the frame loop. They now start up to 25 frames early, at most two at a time.

Exactness:
- **Rust.** A unit test compares the kernel with an independent fraction-based reference of the documented table. It covers every pair of 8-bit outgoing and incoming values in three planes for all four styles at 15 effect positions, from n = 1 to n = 180,000 and including an exact dip midpoint. It also covers random frames of widths 1–1919, some large enough for parallel row bands.
- **Overlays fixture.** A new case, `overlays.over_engine_mixed_transitions`, puts each style on the base track under faded, transformed and plain overlays. Its numpy oracle mixes the base by the documented integer equations before the over equation. It compares 279 frames: a 30-frame range export around each effect, a 5-frame range starting inside the dissolve, a whole render whose odd-length dip reaches exact black under the overlays, and a preview inside each effect. The case passes on this build and on `5d26a3d`'s FFmpeg path alike.
- **Fixtures.** These pass in quick mode: transitions, tracks, overlays, delivery, sequences, track_edits, proxies, dynamics, native_timing and transcripts. `cargo test` and clippy pass.

Measured with release builds of `5d26a3d` and of this change, back to back on the demo workspace (`remeasure/transitions-20261006`), with warm source inspections. Other sessions kept the machine 12–85 % busy; the film rows show the busy fraction before each run. Every run of every case gave the same timeline, decoded and file digests on both builds. The film's timeline video digest `8ee01a0e…` equals the demo's own `6e3d7d3` export.

| H.264 export | `5d26a3d` | This change |
| --- | ---: | ---: |
| Finished film (audio and video) | 361.9 s (15 %), 486.2 s (58 %), 447.2 s (69 %) | 91.2 s (34 %), 143.6 s (85 %) |
| Same cut without track effects | 81.5 s (42 %) | 81.2 s (37 %) |
| 12-frame wipe range | 12.3 s, 16.0 s, 13.3 s | 5.5 s |
| 12 plain frames at the same place | 4.5 s, 8.4 s, 4.2 s | 4.4 s |
| 12-frame dissolve range | 19.1 s, 25.9 s, 23.8 s | 5.7 s |
| 12-frame dip range | 23.1 s, 30.5 s, 27.4 s | 4.9 s |
| 50-frame montage range (dissolve, wipe, dip) | 71.0 s, 106.9 s | 11.5 s |

The film now costs about 10 s more than the plain cut under similar load, against about 280–370 s before. Without the early decoder starts, a first build of the engine mix exported the film in 104.4 s (24 % busy), against 94.4 s (68 %) and 91.2 s (34 %) with them; those are single runs.

Not changed:
- the documented equations and outputs;
- nested video transitions and audio transitions;
- sources are still trimmed from frame 0 (FINDINGS.md item 41), so an incoming side whose source starts late still decodes everything before its handle.

No capability points change. Evidence (`verification/latest.json`, PROGRESS.md) is not refreshed by this commit.

## 6 October 2026: AAC at 320 kb/s codes up to 20 kHz

With noise substitution off (see "lossy deliveries meet their true-peak target" below), heavily limited mixes strong near the top of the band still decoded up to 1.2 dB over their own true peak. The production fixture's square-wave bed missed its target and stopped `not_better`. A `-cutoff 20000` encoder setting had halved that on five mixes, so it was measured more widely.

The method: FFmpeg 7.0 (gyan build), the preset's exact AAC arguments, and the 4x true peak of `dynamics::TruePeak`. Scripts and data are in `C:\DEV\CutboltData\truepeak-20261005\cutoff-20261006\`.

| Mixes at 320 kb/s | Codec overshoot, 22 kHz band (default) | With a 20 kHz cutoff |
| --- | --- | --- |
| 15 production mixes | max 0.22 dB, mean 0.10 | max 0.15 dB, mean 0.09 |
| 31 hard mixes: the fixture bed at 10 ceilings and 1.5x hotter, the part-two demo at 11 ceilings | max 1.43 dB, mean 0.57, median 0.51 | max 1.02 dB, mean 0.25, median 0.21 |

- **Hard mixes.** The cutoff lowered the overshoot on 29 of the 31; two rose 0.01 dB. One outlier, the demo limited at -7 dBFS, read 1.02 dB (1.12 before); every other stayed within 0.48 dB. Cutoffs of 19 and 19.5 kHz averaged about the same; 20.5 and 21 kHz kept less of the gain.
- **Production mixes.** Most moved by 0.01 dB or less; four fell by 0.03-0.08 dB.
- **The band at each rate.** At 320 kb/s the encoder always coded up to 22 kHz: `-cutoff 22000` decodes bit-identically to the default. At 192 and 256 kb/s it narrows the band frame by frame from its bit budget, and fixed cutoffs measured mixed on six mixes. At 192 kb/s, 20 kHz raised the fixture bed's overshoot from 0.35 to 1.23 dB. At 256 kb/s one bed trial fell from 0.59 to 0.16 dB and the other rose from 0.62 to 1.04 dB.
- **Fidelity on the 15 mixes.** SNR below 18 kHz is 2.0-3.1 dB higher. Full-band SNR is 2.9-5.4 dB lower, because their synthetic beds carry -27 to -34 dB of their power above 20 kHz, which is no longer coded. Files are 1.1-3.5 % smaller.

Changes, agreed with the user:
- **Export preset.** At 320 kb/s, the default and the version-1 preset's rate, the native AAC encoder gets `-cutoff 20000`; 192 and 256 kb/s are unchanged. The receipt's `audio.cutoff_hz` reports 20000 or null, and capabilities add `aac_cutoff_hz` ([EXPORT](EXPORT.md#aac-peaks)).
- **Fixtures.** `delivery`, `delivery_profiles` and `dynamics` check `cutoff_hz`.
  - The delivery one-frame clip measures 25.90 dB (20.47 before), so its floor rises from 20 to 25 dB. The other delivery cases moved by -0.23 to +5.15 dB and measure at least 39.22 dB.
  - The delivery-controls tones are unchanged at 192 and 256 kb/s (26.03 and 35.25 dB), and rose from 47.45 to 49.19 dB at 320 kb/s.
  - The dynamics fixture's AAC hats decode 0.77 dB under the timeline's true peak (bound: 0.25 dB over).
- **Production.**
  - The fixture's harsh-bed mix now passes on its first trial: the -1.3 dBFS ceiling delivers -1.18 dBTP (+0.13 dB), `under_target`. Before, it took two trials, stopped `not_better` at -0.85 and -0.31 dBTP, and warned.
  - The coordinator's codec headroom stays 0.3 dB. Real and demo mixes at -1 to -2 dBFS ceilings overshoot by at most 0.19 dB; 0.2 dB would leave a few hundredths of a dB of margin to save a tenth of a dB of limiting.

These fixtures pass in quick mode: delivery, delivery_profiles, dynamics and production; `cargo test` and clippy pass. Exports at 320 kb/s made earlier decode differently from a new export of the same timeline. No points change. Evidence (`verification/latest.json`, PROGRESS.md) is not refreshed by this commit.

## 6 October 2026: recognition decodes only where the acoustic model hears speech

The part-two demo's speech check (`demo-progress2-20261005`, ISSUES.md item 11) heard `Pip, PixelForge, Cutbolt.` over the film's music-only end card (89–91 s). That text is the vocabulary prompt (fe807a1). Prompted with `carry_initial_prompt`, Whisper writes the prompt back over audio without speech. The check counted three extra words: 150 heard, and 145 of the 149 expected words matched.

Measured first, with the worker's own functions in a scratch harness on both demos' review audio:
- **The phantom words.** They had recognizer probability 0 and acoustic alignment score 0. In their CTC spans, the acoustic model's most likely label was the blank in every 20 ms frame. The same held for the whole last recognition window (89.27–96 s) and for the other music-only stretches of both demos.
- **The narration.** Every narrated word in both demos had at least one frame that was not blank. The weakest, a spoken "we", was read only as a word separator.
- **Synthetic tails.** Two-tone, chord, arpeggio and band tails followed the fixture voice. While a tail shared a window with speech, recognition with a vocabulary invented nothing. Windows of music alone gave:
  - the prompt (`Pipe, PixelForge, Cutbolt.`, `PixelForge.com`);
  - or stock phrases (`Thanks for watching!`, "Oh, oh, oh").

  Matching the text against the prompt would have missed several of these, so the rule is acoustic.

The changes, in `tools/transcribe_worker.py`, apply with or without a vocabulary:
- **One acoustic reading.** The acoustic model reads the whole analysis once, before recognition, and alignment reuses that reading.
- **Windows.** A frame hears speech when its most likely label is a letter or the word separator. A recognition window, or the 14 s pass that looks for a cut, is decoded only if one of its frames hears speech. Otherwise it gives no words and no notes, as digital silence does, and its receipt window reports `decoded: false`.
- **Segments.** After alignment, a recognized segment none of whose words' CTC spans hears speech is dropped. It becomes a `non_speech` note of kind `unheard`, and the remaining words are aligned again. The `export.review` summary marks such notes `(no speech heard)`.

Results, with a release build of this change on main `dbd6ffe`:
- **The same audio before and after.** The worker's `run()` ran in WSL outside the supervisor on:
  - the six fixture recordings in English and Greek, and both two-minute repeats (240 and 234 words);
  - the isolated words over the bed;
  - the new fixture's tail;
  - both demos, with and without their vocabularies.

  Every word and time was identical except the phantoms over music alone. Part two lost `Pip, PixelForge, Cutbolt.` (and "You" without its vocabulary); the fixture tail lost `PixelForge, Cutbolt.` (and two "You"). The segment rule never fired: every phantom lay in a window that was not decoded.
- **Part two rebuilt.** It was rebuilt into `C:\DEV\CutboltData\demo-progress2-20261005\unheard-rebuild`, from copies of the manifest and of `production-config.json` with `engine` set to this build. The speech check now hears 147 words, not 150, and matches 145 of 149 as before (97.3%; the ratio counts expected words). It lists six differences instead of seven, all inside the narration. The end card's window was not decoded. The build took 137.0 s.
- **The morning demo.** `pip-explainer` revision 13 was reviewed with `remeasure.py`'s last step (`unheard-rebuild/morning_review.py`). It still hears 138 of 138, with 0 differences and the same uncovered "AM".

Tests:
- **Worker pure checks** in the fixture's `WORKER_RULES`: the acoustic frame clock, dropping unheard segments and renumbering windows' words.
- **`transcription`**: a music-only tail with a vocabulary. The fixture voice's named line is followed by 26 s of the steady bed. Before the change the engine heard `PixelForge, Cutbolt.` in the window at 11–25 s, and the case failed. Now the windows after the line are not decoded, every word lies in the line, and both names are whole.

These fixtures pass in quick mode: transcription (718 s, with the speech runtime). Its numbers case, added on 5 October, ran on the speech runtime for the first time and passed. No scoring changed. Evidence stays stale until the next thorough run.

## 6 October 2026: lossy deliveries meet their true-peak target

The part-two demo rebuilt on `dbd6ffe` (`demo-progress2-20261005/film-merged`, ISSUES.md item 10) missed its -1 dBTP target. Its mix stage lowered the master limiter ceiling over three AAC trials, and the encoded true peak rose each time. The mix stage took 60 s on the build's critical path.

**The cause was the encoder, not the limiter.** Each trial's mix was rendered and compared, sample by sample, with its decoded AAC:

| Limiter ceiling | Mix true peak | AAC as delivered (noise substitution) | Same mix, noise substitution off |
| ---: | ---: | ---: | ---: |
| -1.5 dBFS | -1.50 dBTP | +0.02 dBTP | -1.37 dBTP |
| -2.57 dBFS | -2.58 dBTP | +1.40 dBTP | -2.35 dBTP |
| -5.02 dBFS | -5.03 dBTP | +1.62 dBTP | -4.42 dBTP |

- The master limiter already detects peaks at the meter's quarter-sample points with lookahead, so each mix's true peak sat on its ceiling.
- The overshoots were bursts. At 34.08 s and 64.8 s, beats where the bed has a synthetic hi-hat and the mix was about -27 dBFS, the decoded AAC swung beyond full scale (to ±43,000 codes as floats).
- They came from FFmpeg's perceptual noise substitution (`-aac_pns 1` in the export preset): with it off, the same mixes stayed within 0.6 dB.
- Over 15 earlier production mixes, the codec added at most 0.22 dB with it off, against up to 7.96 dB with it on, with full-scale clipping in four mixes. The earlier "no lossy headroom" explanation of `fast-normalize-20261005`'s 0.0 dBFS delivery was the same bursts.
- With the user, it was agreed to test the existing limiter rather than add a second true-peak mode, and to change the default preset.

Changes:
- **Export preset.** The `h264_aac` preset's native AAC encoder runs without noise substitution, for version-1 and version-2 receipts alike. The receipt's `audio` records `coder` and `noise_substitution`; capabilities add `aac_encoder` ([EXPORT](EXPORT.md#aac-peaks)).
  - Real mixes also decode closer to the mix: SNR is 2.3-4.5 dB higher on the 15 mixes at 320 kb/s, and 0.7-2.3 dB higher on four of them at 192 and 256 kb/s.
  - Two synthetic-tone gates dropped below 28 dB. The 40 ms one-frame clip at 320 kb/s fell from 33.9 to 20.47 dB, mostly encoder start-up; the delivery-controls tones at 192 kb/s fell from 33.3 to 26.03 dB.
  - With the user, those two cases got measured floors of 20 and 25 dB; every other case keeps 28 dB. The other delivery cases measure at least 37.62 dB, and the 256 and 320 kb/s tones 35.25 and 47.45 dB.
- **The limiter's true peak is tested, not newly designed.**
  - A unit test runs 32 stress cases: noise bursts, a gated 11 kHz tone, clicks and a square wave, up to about 24 dB of reduction, at 1/10 ms and 5/150 ms. The output's true peak passed the ceiling by at most 0.0002 dB.
  - The dynamics fixture limits a voice by 10.9 dB at 1/10 ms. Its exact oracle and the engine's meter read -1.5001 dBTP under a -1.5 dBFS ceiling; FFmpeg's `ebur128` reads -1.3.
  - The capability now says the limiter detects at the meter's points and was measured within 0.01 dB, still not guaranteed ([AUDIO](AUDIO.md#timeline-limiters)).
- **An AAC regression check.** Percussive bursts of differenced noise, which noise substitution decoded 2.3 dB over the timeline's true peak, must decode within 0.25 dB of it. They read 0.11 dB under.
- **Production mix** ([PRODUCTION](PRODUCTION.md#the-delivered-peak)):
  - The first ceiling is 0.3 dB under `peak_dbfs`: the measured 0.22 dB plus a margin, against 0.5 dB before.
  - The trials stop as soon as one is under the target (`under_target`), or no better than the best before it (`not_better`). They also stop at the cap of three, at the -20 dBFS floor, or when an encode is unmeasured.
  - The mix receipt records the decision `{stop, reason}`, the headroom, and each trial's `mix_true_peak_dbtp` and `codec_overshoot_db`. The build result has `mix.aac_stopped`, and `PEAK_OVER_TARGET` names the reason.
  - `tests/production.py` checks the rules offline (with the demo's numbers), then on its harsh square-wave bed through the engine. There the encoder is still non-monotonic: ceilings of -1.3 and -1.5 dBFS decoded at -0.85 and -0.31 dBTP. The loop stopped as `not_better` after two encodes, not three, and that synthetic -10 LKFS mix keeps its warning.

**Part two rebuilt cold** with a copy of the manifest and of `production-config.json`, its `engine` set to this change's release build (SHA-256 `0fc73c2b`). Folder `demo-progress2-20261005/film-truepeak/`, log `logs/build-truepeak.*`:

| Build | Total | Narration | Mix stage | Scenes done | Cut | Delivered |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `dbd6ffe` (`film-merged`, load not recorded) | 147.1 s | 43.0 s | 60.0 s, 3 trials | 69.1 s | 105.3 s | -14.04 LKFS, +0.02 dBTP, `PEAK_OVER_TARGET` |
| This change (9 % busy before, 31 % during) | **106.7 s** | 35.0 s | **28.0 s**, 1 trial (`under_target`) | 60.5 s | **65.4 s** | **-14.02 LKFS, -1.16 dBTP**, no warnings, no clipping |

- These are single runs. The mix stage's difference is two fewer trials, each a normalize (3.4 s) and an audio-only export (12-19 s), not load.
- The trial's ceiling was -1.3 dBFS. Normalize settled the limiter at -1.31 to keep the mix's true peak under it (6.13 dB of reduction), and the codec added 0.15 dB.
- The delivered MP4's audio decodes to exactly the trial M4A's samples, and reads the same true peak.

Open:
- The single trial still costs 22 s, 18 s of it an audio-only export that renders, then encodes, then decodes. The cut waited 5 s for it after the scenes.
- Mixes that are heavily limited or strong near the top of the band can still overshoot after AAC. A `-cutoff 20000` encoder setting halved that on the measured mixes; it is a proposed preset change, not made here.
- Evidence (`verification/latest.json`, PROGRESS.md) is not refreshed by this commit; no points change.

## 5 October 2026: normalizing renders the mix twice instead of up to eleven times

The part-two research (`demo-progress2-20261005/research/RESEARCH.md`, E2 and E3) found that `audio.normalize` took 34 s of the 96 s film's 142 s build, and the cut waited 14 s for it. Normalize measured the mix up to 11 times:
- once at the start;
- up to three refinements;
- once through the proposed limiter, then up to six more.

Each measurement rendered the timeline's audio through FFmpeg to a scratch WAV (two FFmpeg runs with a limiter) and metered it in Rust.

The changes:
- **One render, then passes in memory.** The mix is rendered once at the current levels, as the unsaturated sums of its limiter groups: each limited track, and the other tracks together.
  - This is the premix a limited render already runs, now built for any timeline (`track_render::premix`, `dynamics::Capture`).
  - Each refinement pass replays those sums: scaled by the candidate factor, rounded to whole codes, then through the track limiters and the proposed master limiter, saturated and metered.
  - Renders and replays share the limiting, summing and saturating code (`dynamics::Output`).
- **The reported numbers stay exact.** The proposed levels are rendered once more and replayed unscaled, which is what the timeline plays.
  - On part two, `measured` and `result` equal `timeline.meters` of the mix before and after at full precision: integrated loudness, per-channel RMS over every sample, sample and true peaks, gating counts and limiter reduction.
  - The limiter's ceiling is settled on that exact replay, without a render.
  - A third render happens only when the exact result misses the target by more than 0.05 LU, or passes the limit that stopped the gain by more than 0.01 dB. On part two the passes predicted the exact result within 0.003 LU and 0.003 dB in four settings, so none needed one.
  - The passes see a clipping mix's true peaks, not its clipped ones.
- **Pieces render side by side.** The render splits the timeline into up to eight pieces of at least 2 s, each its own FFmpeg run. A premix gives the same sums wherever a run starts; chunked renders and previews already rely on this. On part two, rendered in eight pieces, the exact replay matched the single-graph render bit for bit. One render of part two's mix dropped from 3.7-4.9 s to 0.7-1.0 s.
- **Reported work.** `result.renders` counts the renders, and `measured_passes` now counts passes, the exact ones included. Timelines over 4 hours are refused, the limit `timeline.meters` has. The rendered sums need about 1.4 GB of scratch space per hour for each group.
- **Coordinator order (E3).** The alignment job is submitted as soon as the voice assets exist, not after the audio timeline, so it never waits for the music. Stage keys and receipts are unchanged.
  - On `83de4ca`, music preparation still encoded a black 1080p picture for 20-37 s. There this order made alignment slower: it ran beside that work and took 33-34 s instead of 17-22 s, so it ended at most a second earlier, and once 24 s later.
  - Since audio-only assets (`277f0d2`), music is ready in under a second at the start, so the order only matters when music preparation is slow.

Measured with release builds, run alternately while other sessions loaded the machine:
- **Normalize alone.** Five interleaved rounds on part two's pre-normalize snapshot, 12-88 % busy. The snapshot was rebuilt from the build's audio timeline as the mix stage builds it, and checked to reproduce the recorded mix.
  - `83de4ca`: 32.2-43.1 s, median 38.4 s.
  - This change: 3.3-5.4 s, median 3.5 s.
  - Both propose −14.00 LKFS and −1.01 dBTP through a −1.01 dBFS limiter. The voice level differs by one milli-unit, 2873 against 2872: exactly −14.0024 against −14.0039 LKFS.
- **The part-two film, rebuilt cold.** The manifest and `production-config.json` were copied to `C:\DEV\CutboltData\fast-normalize-20261005`, with `engine` set to this release build, and every build had an empty kit cache. On main `015ab6b`, in two alternating pairs ("busy" is the mean during the build):

| Cold build | Total | Narration | `audio.normalize` | Normalize done at | Scenes done at | Cut waits for the mix | After the narration |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Pair 1, `015ab6b` (40 % busy) | 134.1 s | 40.6 s | 37.6 s | 86.5 s | 67.7 s | 18.8 s | 93.5 s |
| Pair 1, now (44 % busy) | **114.6 s** | 38.4 s | 4.3 s | 51.7 s | 65.6 s | none | 76.2 s |
| Pair 2, now (37 % busy) | **105.5 s** | 38.4 s | 3.5 s | 50.4 s | 63.6 s | none | 67.2 s |
| Pair 2, `015ab6b` (26 % busy) | 115.4 s | 30.0 s | 35.6 s | 72.9 s | 53.2 s | 19.7 s | 85.4 s |

- **About 18 s less after the narration in both pairs**, because the cut no longer waits for the mix. The research's 141.7 s part-two build (`83de4ca`, a quiet machine) is now 105.5-114.6 s, most of the rest coming from audio-only assets.
- **On `83de4ca`.** This change against `83de4ca`, in three pairs at 50-70 % mean load, cut `audio.normalize` inside the build from 40.5-45.8 s to 7.7-14.6 s. Alignment's slowdown beside the music conversion cancelled the gain there: 173-220 s against 161-232 s. The first rebuild, at 68 % load, took 163.5 s against the original 141.7 s.
- **The same mix.** This engine renders the original part-two mix (voice at 2872) to the same PCM as `83de4ca` (SHA-256 `13e03599…`), so moving the limited render onto the shared code changes no sample.
- **The delivery.** The one milli-unit moves AAC's overshoot: the delivered MP4 now peaks at 0.0 dBFS with 2 clipped samples, against −0.6 dBFS. Both PCM mixes peak at −1.010 dBFS; a plain AAC 320 kbit/s encode of each gives −0.63 and +0.29 dB. The coordinator normalizes to `peak_dbfs` with no lossy headroom (part two's open issue, queued separately), so which film clips is chance. The speech check still fails on spoken numerals in every build, as before.

Tests:
- a unit test: a capture split into parts replays the plain sum, the limiter stage's own output and scaled input exactly;
- `transitions`: the normalize oracle replays its own unsaturated sums as the engine does, and must match the engine's operations, passes and renders exactly;
- `dynamics`: `measured` and `result` equal `timeline.meters` before and after at hundredths, also with a voice-track limiter (two groups), with two renders;
- `production` (offline): with stubbed stages, alignment must start while the music is still being prepared. With the old order the check fails after 30 s.

These fixtures pass in quick mode: dynamics, transitions, production. No scoring changed. Evidence stays stale until the next thorough run.

## 5 October 2026: audio-only assets for voice-overs and music

Audio tracks have played 48 kHz stereo PCM16 WAV files directly since recording landed. Every other WAV still became a timeline asset with a full-size black FFV1 picture under its sound (`media.prepare`, `src/readiness.rs` `conform_audio`). The part-two research (`demo-progress2-20261005/research/RESEARCH.md`, E1) measured the cost on the 96 s music bed: 14.1 s and 137 CPU-seconds, 117 of them in FFmpeg encoding and decoding the black picture and 19 in the engine hashing about 15 GB of decoded zeros. That is about 1.4 CPU-seconds per second of audio, and the build's alignment waited for it. It was the morning demo's issue 7 in its real form.

The changes:
- **An audio-only asset kind.** A 48 kHz stereo PCM16 WAV with no picture, recognized by an asset `path` ending in `.wav` (`Asset::audio_only`). Audio tracks already read such files with the engine's own WAV reader, so mixing, gain, fades, limiters, nesting, previews, renders and exports needed no change.
- **Pictures refuse it clearly.** A `tracks.edit` that leaves a clip of one on a video track fails with `UNSUPPORTED_MEDIA`, naming the clip and asset and saying to use an audio track. Sequential clips stay accepted as edits, because transcript and outline workflows build sequential projects of WAVs without rendering them. Rendering or previewing one fails with the same message before any source is inspected.
- **`media.conform` writes it.** A recipe for a WAV source without `width` and `height` resamples into a new `.wav`: whole 48 kHz samples up to an hour, no `frame_rate` or `decode`, `audio: resample`. The resampler is the existing one, now a shared function. The engine writes the WAV and hashes it as it writes; the renderer's WAV reader and FFmpeg's decoder must both read back that digest and sample count before it is published. No picture is encoded, decoded or hashed.
- **`media.prepare` uses it.** A 48 kHz stereo WAV that the renderer's reader accepts comes back as it is (`converted: false`), bound to its content identity. Other PCM16 WAVs, mono or stereo at 24, 44.1 or 48 kHz, are resampled to `<name>-prepared.wav`, with no project needed. Transcripts of the file are returned or moved onto the new file as before, so they bind by content. `media.inspect` reports the first kind `ready` with `audio_only: true` and proposes the audio-only recipe for the second. Batch and job claims name WAV outputs `.wav`.
- **Fewer waits on tool launches.** What remains is about eight short FFmpeg/ffprobe launches. For an audio-only source the strict full decode now runs beside the sample listing, and the receipt's tool versions are read while the samples convert.
- **Compatibility.** An explicit `.mkv` `output` with the `project` still makes the older black-picture asset, and existing projects that use such assets render unchanged. On an audio track the older asset plays exactly the same samples as the audio-only asset of the same sound; the fixture checks this.
- **The production coordinator** (`tools/cutbolt_production`) prepares voice takes and the music bed as audio-only assets, without a project. Music no longer waits for the narration, and the kit cache keeps only beds that had to be resampled. Stage keys changed (`asset: audio-only` replaces the frame size), so existing productions rebuild those stages once.

Measured with release builds of `83de4ca` (the part-two engine) and of this change, run alternately.

The research probe (`research/prepare_profile.py`, run unchanged except for its engine path) prepares the 96 s, 48 kHz stereo music bed: 15.7 s and 155 CPU-seconds before, 0.15 s and under 0.1 CPU-seconds now. An interleaved driver over the same harness ran five rounds of the bed and of one narration take, alternating the engines, with the machine 7-55 % busy before each run. Medians:

| `media.prepare` | `83de4ca` | Now |
| --- | ---: | ---: |
| 96 s music bed, 48 kHz stereo (used as it is) | 14.8 s, 150 CPU-s | 0.15 s, 0.1 CPU-s |
| 15.3 s narration take, 24 kHz mono (resampled) | 3.0 s, 25 CPU-s | 0.38 s, 0.2 CPU-s |

The narration take's remaining 0.38 s is mostly tool start-up. An earlier round, before the two overlaps above and under heavier load (23-100 % busy), measured 0.61 s.

**The part-two film, rebuilt cold.** The part-two manifest and `production-config.json` were copied to `demo-progress2-20261005/audio-only-rebuild/`, with `engine` set to this release build, and built into new folders. For a fair comparison, the same rebuild also ran with the part-two engine and its own coordinator (`83de4ca`) and a cold kit cache, in two alternating pairs. Other sessions shared the CPU and GPU. In pair 2 another job held the GPU, and the "before" build's narration took 97 s instead of about 45 s. The narration does not depend on this change, so the comparison also counts from the moment the narration finished:

| Cold build | Total | Narration done | Voice assets | Music | Cut ready, after narration | Finished, after narration |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Pair 1, `83de4ca` (37 % busy) | 203.1 s | 42.5 s | 18.5 s | 36.7 s | 102.0 s | 160.6 s |
| Pair 1, now (28 % busy) | **148.8 s** | 50.3 s | 2.0 s | 0.9 s | 51.0 s | 98.5 s |
| Pair 2, `83de4ca` (62 % busy) | 306.8 s | 97.4 s | 22.5 s | 38.8 s | 113.8 s | 209.4 s |
| Pair 2, now (34 % busy) | **197.3 s** | 48.6 s | 7.2 s | 2.9 s | 76.4 s | 148.7 s |

- **About 61 s less after the narration in both pairs, and 54 s less overall in pair 1.** That is more than the 30 s the research expected. The roughly 250 CPU-seconds of black-picture work also slowed the alignment, scenes, mix and export running beside it: in pair 1 the alignment took 14.3 s instead of 27.9 s.
- **The same film.** The delivered audio decodes bit-identically (`ebdd53f3…`) in all four builds and in the original part-two film. The reviews match: −14.0 LKFS, no black, silence or clipping, timing as the project. The coordinator made 64 engine calls instead of 71-72.
- **Against the original part-two build** (141.7 s on a quiet machine after a restart), pair 1 is not faster overall. Its narration took 11 s longer and its mix 8 s longer under the load. The mix (`audio.normalize`, 49-66 s here) is now the critical path after the narration, and another session is making it faster. The speech check still fails on spoken numerals in every build; that is a separate queued fix.

Tests:
- unit tests for the resampler's exact rounding (ties away from zero) and end clamp, and for the audio-only recipe rules, readiness proposals and job claims;
- the conform fixture compares four audio-only conversions sample by sample with an integer resampler computed from the formula that generated the sources. It reads each one back with Python's own WAV reader and with FFmpeg, and checks preparation as it is, resampled, in batches and with transcripts. It then mixes the assets on placed tracks and compares every rendered and exported sample, including the older black-picture asset in their place. It also runs meters, ducking, normalizing, tightening, beats, outline, an H.264 export and its review on them, and checks the picture refusals and recipe rejections.

These fixtures pass in the quick tier: conform, tracks, recording, proxies, cache_previews, synchronization, transcripts, integration, agent_ergonomics, production (offline part), overlays and multicam. No capability points change: this is a new asset kind and a speed-up, not a new editing checkpoint: this is a new asset kind and a speed-up, not a new editing checkpoint. Evidence stays stale until the next thorough run.
## 5 October 2026: compact MCP results and one wait for many jobs

The morning progress demo's agent received 1,412 KB over 299 MCP calls, about 400k tokens (`C:\DEV\CutboltData\demo-progress2-20261005\research\RESEARCH.md`, C1 and C2). `job.wait` returned 810 KB of it, mostly `scene.render` receipts of 30-42 KB, and `scene.inspect` returned 314 KB over 22 calls. About 90 % of a scene receipt was `timing`: per-layer selected frames, sampled-parameter runs and tile selections, which long scenes push to 0.5-2.7 MB. The agent also made 98 `job.wait` calls for 71 jobs, because a wait took one `job_id`.

**Compact results.** MCP results are now summaries unless a call gives `"detail": "full"`:
- Scene inspections and render receipts replace `timing` with `layers`, one line per layer: the frames it shows, its source frames, how each sampled parameter changes, and its blend, mask, graphics (with clipped pixels) and tilemap. `sources` becomes a count. The per-sample arrays of expressions, motion blur and 3D geometry become counts, without their echoed specifications. Tool versions are left out, and `frame_matte` keeps only `matted_pairs`.
- `graphics.instantiate` and `captions.scene` summarize their inspection the same way, and return their scenes whole.
- `job.wait` and `job.status` summarize a receipt as its command's own result would be.
- `resolved_identities`, `audio.beats` onset times and `export.run` sources become counts. `preview.cuts` leaves out its cell rectangles: each cut already lists its cells and times.

A summarized result names what it shortened in `detail`. Errors are never shortened, and `save_as` files get full results. The CLI keeps returning full results (scripts and fixtures read `timing`) and accepts `"detail": "summary"`. The job store keeps full receipts. `session.get` stays full: it is the call that reads the project document, and `timeline.outline` is the compact read of a cut.

**Batch waits.** `job.wait` takes `job_ids` (up to 64) and `until` (`all`, the default, or `any`). It waits on the jobs' named events, reads receipts once when it returns, and lists each job's status with its summarized receipt, error or progress, plus counts by status. Progress notifications now come from inside the wait, about once a second for one job or for several, instead of from repeated one-second waits.

Measured by replaying the morning's scene traffic against a debug build of this change in a scratch copy of the demo workspace. Bytes are `structuredContent`, as `research/call_logs.py` counts them:

| Traffic | Full | Summary |
| --- | ---: | ---: |
| The 22 logged `scene.inspect` calls | 359,491 B | 36,145 B |
| The 15 caption-scene renders, one `job.wait` with `job_ids` (13.3 s) | 470,222 B | 33,843 B |
| The same 15 renders, one `job.wait` each | 474,505 B | 39,596 B |

The morning spent 30 waits and 715 KB on scene renders. The tool catalog grows by the `detail` property on seven listings and by `job_ids`: with a workspace it is 222,907 bytes (85 % of its budget), and the core catalog is 67,930 bytes.

Tests:
- unit tests for scene, job and list summaries and the `detail` argument;
- the agents fixture checks summaries against full results and the CLI (`mcp.compact_receipts`), and a three-render batch wait, `until: "any"` and the batch argument errors (`jobs.batch_wait`);
- fixtures that compare full MCP results with the CLI now ask for `detail: "full"`.

A full quick verification of this change passed 56 fixtures, with 5 skipped for runtimes not installed here. Two failed under that run's parallel load and passed when rerun alone: reframing (twice), and recording, whose real-time capture reported packet timing gaps (`CAPTURE_DISCONTINUITY`) as it had in the background run of the catalog commit. No scoring changed. Evidence stays stale until the next thorough run.

## 5 October 2026: the MCP catalog regains 16 % headroom

With a workspace, the full MCP catalog was 261,499 bytes against the 262,144-byte budget of `tool_listings_fit_agent_context` (99.8 %), so the next feature adding schema text would have failed it. The evening research (`C:\DEV\CutboltData\demo-progress2-20261005\research\RESEARCH.md`, C3) measured where the bytes went: 30 tools each carried the saved-project reference as two definitions (820 bytes), five caption tools each carried the whole caption document (about 2.6 KB), and schemars adds a numeric `format` and `"default": null` to most fields.

Listings changed; `schema` lookups still return the full definitions:
- A `project` input is one described object: a full snapshot, or `{"project_id", "revision"}` naming a saved revision, with where `store_root` defaults.
- The caption document is a seventh abbreviated shared type, `captions` (definition `CaptionDocument`), like `transcript`: the caption commands return it and agents pass it on.
- Numeric `format` widths and `"default": null` are left out of listings, along with any definitions nothing references any more.
- Shorter wording: the deferred-type stubs, the `save_as` property and the file identity fields.

Measured with `research/mcp_surface.py` on debug builds of `83de4ca` and of this change:

| `tools/list` | Before | After |
| --- | ---: | ---: |
| Full catalog | 253,961 B | 214,352 B |
| Full, with a workspace | 261,499 B (99.8 % of budget) | 220,464 B (84.1 %) |
| Core (`--tools core`) | 73,979 B | 63,427 B |
| Core, with a workspace | 77,112 B | 65,957 B |

The core catalog with a workspace is about 20k tokens instead of 23k. A unit test checks that listings no longer carry the reference definitions or the dropped keywords, and that lookups still return them. No scoring changed. Evidence stays stale until the next thorough run.

## 5 October 2026: hue and saturation in grades, and `cutbolt --version`

The part-two progress demo (main `83de4ca`, `C:\DEV\CutboltData\demo-progress2-20261005`, ISSUES.md 5 and 6) found two gaps.
- **Recoloring took trial and error.** Its effects scene turns Pip's red scarf gold with a `selective_grade`. Grades had exposure, contrast, RGB gains and curves, but no hue control, so the gold came from extreme gains: green ×4, blue ×0.6 and +0.9 stop.
- **No version flag.** `cutbolt --version` was a usage error.

The changes:
- **`hue_shift_mdeg` and `saturation_milli` grade controls.** Both are optional, in `grade` and in a `selective_grade`'s nested grade, and animatable like the other five controls.
  - The hue shift is -360000..360000 millidegrees; saturation is a 0..4000 scale, with 1000 neutral.
  - They run after the channel curves, on HSL of the encoded sRGB color: the same space the selective qualifier measures, so a measured hue difference is the shift to use. Lightness is kept and saturation stops at 1. Achromatic colors are unchanged.
  - The shift is reduced modulo a whole turn in integers, so 0, ±360000 and saturation 1000 keep the exact integer bypass.
  - Sampled parameters report the two controls only when a grade declares them, so existing receipts are unchanged.
  - [GRADING.md](GRADING.md#hue-and-saturation) defines the arithmetic, with the scarf as the worked example.
- **Per-pixel where needed, unchanged elsewhere.** The step mixes channels, so a grade using it is processed per pixel and never through `Processor::tables()`. The row kernel, the per-frame source regions and the once-processed constant chains (`processed_sources`) all take that per-pixel path. Chains without the controls run exactly the code they did before.
- **`cutbolt --version`** prints one plain-text line: the package version and, when the build could ask Git, the commit checked out at build time, with `, sources modified` when engine sources differed from it. `build.rs` records the commit apart from the engine identity, so a new commit of the same sources shares caches. It reruns when this worktree's HEAD moves. `capabilities` reports the same under `build`.

Verification:
- **Rust.** Unit tests cover known rotations (red to green at 120 degrees, gray unchanged, saturation 0 and its limit), whole-turn bypass, bounds, sampling and the scarf value `[224,79,95]` to `[224,196,79]`. The per-pixel chain test now includes hue chains. The compositor tests compare the row kernel, spatial taps and once-processed sources with the per-pixel reference paths for hue grades and a selective hue turn, transparent and opaque, on 1 and 3 threads.
- **grading fixture.** 11 new renders and 7 new rejections; 183 decoded frames in all. The oracle evaluates the step with the CSS Color 4 RGB-to-HSL and HSL-to-RGB equations at 48 digits, not the engine's sextant rebuild. With neutral primary controls a turn is rational in encoded sRGB, so every opaque chart pixel of those cases, over 25 animated frames, must equal the exact result rounded to the nearest level, either way only at an exact half tie. Third turns must permute channels exactly; whole turns, eight eighth-turns and the neutral frame of an animated turn must equal the bypass byte for byte.
- **selection fixture.** 3 new renders and 1 new rejection; a selected pure red turned 55 degrees must give `[255,234,0]`. Values whose exact result is a half-level tie now differ from the oracle by one level, within the documented tolerance.
- **A/B.** `scripts/ab.py` in `C:\DEV\CutboltData\vfx-stress-20261005` rendered nine existing 10 s 1080p effect scenes on release builds of `83de4ca` and of this change, back to back, with the machine 10-100 % busy. Grades, animated grades, selective grades, keys, an eight-effect chain and spatial layers all decoded identically. Engine CPU was at parity, for example 189.9 s and 188.8 s for nine animated selective layers.
  - The first build of this change cost those per-pixel selective layers about 5-7 % more engine CPU, in three interleaved rounds. Moving the hue path out of line, so the per-channel loop inlines as before, removed it: 182.6-184.3 s against 183.3-185.1 s.
  - New hue scenes, added to `perf_scenes()`, show the per-pixel cost. A constant hue grade on eight full-frame layers is processed once per source: 24 engine CPU-s, against 21 for the same grade without hue. Animating that hue costs 891 CPU-s (47 s wall), against 31 for an animated plain grade, about 0.2 µs per pixel for nine transfer evaluations. Animated selective hue turns on eight layers took 313 CPU-s, against 189 without the turn. Like the animated selective grades and keys noted after `83de4ca`, this stays open.
- **Catalog.** Grades live in the abbreviated `scene` stub, so the listings do not grow: `tools/list` measured the same on `83de4ca` with and without this change. On main after the catalog trim, the unit test measures 214,257 bytes (220,369 with a workspace).

The demo's scarf was re-made with the control in `C:\DEV\CutboltData\demo-progress2-20261005\hue-remake` (`remake.py`). It keeps the qualifier and mix curve and replaces the gains with `hue_shift_mdeg: 55000` and `saturation_milli: 1100`, a turn computed from the measured scarf hues of 353.4 and 347.3 degrees.
- **Before.** The gains put the two scarf shades at different hues: `[255,201,100]` at 39 degrees, clipped to full saturation, and an orange `[225,134,78]` at 23 degrees, lifting both lightnesses.
- **After.** The turn gives golds `[231,200,72]` at 48 degrees and `[169,132,44]` at 42 degrees, at the original lightness of 0.594 and 0.418, so the shading survives.
- The old recipe renders identically on the new engine, and the whole 384-frame scene rendered in 4.3-7.4 s on the shared machine. `out/scarf-before-after.png` compares the two stills at 15 s; the folder's README.md tabulates the colors.

This extends C02/C03 controls without new capability points: no criteria, weights or scoring changed. Evidence stays stale until the next thorough run.
## 5 October 2026: numbers in narration keep the speech check

The part-two progress demo (`C:\DEV\CutboltData\demo-progress2-20261005`, ISSUES.md) lost its whole speech check. Recognition wrote "This morning, an eighty second video took over two hours and a hundred and seventy tool calls" with the token "80", and the worker rejected any word with a digit: `UNSUPPORTED_ALIGNMENT_TEXT: Recognized word '80' uses digits; this acoustic profile aligns numbers spelled out`. Any narration with a year, count, price or "10-second" failed the same way.

The changes:
- **English numerals align as they are read.** The worker reads a word's numerals as English words and aligns those letters, with the word separator between spoken words: 80 as EIGHTY, 170 as ONE|HUNDRED|SEVENTY, 10-second as TEN|SECOND. It covers:
  - counts up to 15 digits, with or without grouping commas;
  - years read in pairs (1100-1999 and 2010-2099), ordinals and decades;
  - decimals, clock times, $, £ and € amounts, percentages and signs.

  A leading zero or more than 15 digits is read digit by digit. The word keeps the text the recognizer wrote. Words without digits get exactly the labels they had.
- **Known text** with digits is read the same way and keeps its spelling. This was chosen over rejecting it.
- **Greek still rejects digits.** Greek number words agree with the noun they count and have spelling variants, so a numeral does not determine the letters to align. The message now says so and says to write the number in Greek words. Number signs other than 0-9, such as ½ or ², still reject and are named.
- **Review matching** in `export.review`, and so the production speech check, compares numbers as well as letters. Number phrases, written or spoken, become their values: `a hundred and seventy`, `one hundred seventy` and `170` are all 170. Years read in pairs, and an "and" before a number is ignored. One side may now join up to eight words (was four), and a group is near when the middles of the two whole spans are within the tolerance (was the first words' middles). The comparison counts `number_matches`.
- `src/numerals.rs` reads numerals exactly as the worker does. Both pass the shared table `tests/support/spoken_numbers.json` (79 tokens).

Tests:
- Rust unit tests cover the shared table and number keys. In `cut_review`, the demo's sentence matches 17 of 17 words with 3 number matches; a year spoken in six words matches, and a wrong number does not.
- The worker's pure checks (`WORKER_RULES`) cover the table, labels, unchanged labels of other words, and the Greek and number-sign rejections. They pass here, under Python 3.11 and NumPy 2.4 outside the pinned runtime.
- The `transcripts` fixture's independent reading of the matching rule follows the new rule. A new case reviews a spelled-out script against heard numerals, and against a wrong number. It ran in a scratch copy on Linux with FFmpeg 6.1, where every review assertion passed. That copy skips the decoded-sample comparison, because this FFmpeg differs from the pinned 7.0, and it stops at `job.start`, which requires Windows.
- The `transcription` fixture gains `transcription.numerals_align_and_match_their_spoken_words`: the fixture voice speaks the demo's line, which is recognized, aligned to the same script with digits, and reviewed by `export.review` with recognition. A Greek text with a digit must reject. **Neither has run yet:** this session had no speech runtime, WSL, CUDA or `pwsh`.
- `cargo test` passes here except two Windows-path unit tests, which fail the same way on the parent commit under Linux.

The demo's speech check has not been re-run; its data is on the development machine. No scoring changed. Evidence stays stale until the next thorough run.
## 5 October 2026: hand-written scenes follow the narration

The part-two progress demo (`C:\DEV\CutboltData\demo-progress2-20261005`) replaced its effects scene with a hand-written recipe through `overrides.scenes`. Its `ISSUES.md` records three workarounds:
- Timing the labels to the narration took a build, reading `film/generated/align/effects-*.json`, regenerating the recipe and a second build. Template beats start layers on spoken words; a recipe was fixed JSON.
- The generator recomputed SHA-256 prefixes to name images by the coordinator's copies, `sources/<input>-<sha12><ext>`.
- The overridden scene still needed a placeholder `beat`.

The changes (`tools/cutbolt_production/override.py`, documented in [PRODUCTION.md](PRODUCTION.md#hand-written-scenes)):
- **Cue times in recipes.** A layer's `start`, or any `time` inside a layer, may be `{"cue": "zooms"}` or `{"cue": {"word", "nth", "edge"}, "offset": "-2/25"}`. It resolves from the aligned take with the template's lead and snapping. Offsets are whole frames. A layer's `duration` may be `{"until": <cue time>}` or `{"until": "end"}`, and the scene's `duration` may be `"scene"`, the length the timing plan gives it.
- **Input references.** `{"input": "vfx_stage"}` stands for the full `{path, sha256, bytes}` identity of the production's copy wherever the engine expects a file identity: frame images and mattes, fonts, audio and LUTs.
- **Checked with the manifest.** `check` and `build` read the recipe and check its cue words and occurrences against the scene's script, its offsets, and its input names and file types. `check` lists each cue use. Cues anywhere else are refused with their path.
- **Honest keys.** The scene's key covers the resolved recipe, the recipe file's SHA-256, every cue's time and frame, and every input identity. `show scene:<id>` lists them under `request.override`, and the build log names each cue's frame. A take that moves a cue word, or a changed image, re-renders the scene. A recipe that does not fit its timed scene fails with `OVERRIDE_DURATION` or `OVERRIDE_TIMING`, and an unheard word with `CUE_NOT_HEARD`; nothing is rendered.
- **`beat` is optional** for a scene with a recipe. A beat beside a recipe only sets the timing rules, and overridden scenes no longer draw template art.

Verification: `tests/production.py` adds four offline checks, which need no models:
- 16 manifest rejections of bad cues, offsets, placements and inputs;
- the coordinator's own scene stage resolving a recipe from a stand-in alignment and rendering it, with `scene.inspect` showing each label from the frame of its word (zooms 21, gold 49/51, lands 72, gold 81);
- reuse, and re-keying when a word moves two frames or an image changes;
- four build-time refusals.

The offline part, old checks and new, passed in a Linux cloud session. There a local shim let the manifest take POSIX paths, since the coordinator accepts drive-letter paths only, and a DejaVu font stood in for Arial. The Windows verifier runs the fixture unchanged. The demo rebuild with a simplified recipe has not run yet: its folder is on the development machine, which this session could not reach.

No capability points change: this is agent workflow over existing editing capabilities. Evidence stays stale until the next thorough run.

## 5 October 2026: production builds report their delivery quality

The part-two progress demo (`C:\DEV\CutboltData\demo-progress2-20261005`, ISSUES.md items 3, 8 and 9) found three gaps in `tools/production.py`:
- **A hidden speech-check failure.** The build printed `{"ok": true}`, but recognition had failed (`UNSUPPORTED_ALIGNMENT_TEXT` on the numeral "80", fixed separately). Only `speech_check.summary` said so; stderr and `status` did not.
- **AAC overshoot.** The mix met -14.0 LKFS and a -1.0 dBFS peak, but the delivered H.264/AAC file read -0.6 dBFS. The mix had been normalized straight to the manifest's `peak_dbfs: -1`.
- **A short music bed.** The morning's 80.64 s bed was shorter than the film and simply ended, so the demo had to generate a 96 s variant.

The changes:
- **Warnings.** Each finding is now a warning, `{code, stage, message, detail}`, in four places:
  - a `WARNING` line on stderr;
  - `warnings` in the build's result, or in its error;
  - the build record, which `status` shows;
  - the `final_export` gate.

  Warnings are derived on every build from the stage results and review folders, so reused stages still report. They cover:
  - a speech check that failed, was turned off or compared nothing;
  - one below the new `delivery.review.min_speech_match` (default 0.95);
  - sounds no word covers;
  - in the delivered file: a true peak over `peak_dbfs`, loudness more than 1 LU off target, clipping, black runs, silence under a music bed, timing that differs from the project, and words cut by clip edges;
  - a bed shorter than the film.

  The `final_export` gate lists the delivery's warnings. A decision on it records the warnings it was made over, and a warning that appears later on the same export makes an approval stale.
- **The delivered peak is measured, not assumed.** The mix normalizes 0.5 dB under `peak_dbfs` (the headroom from `2313efd`). It then encodes an audio-only AAC M4A with the export's settings and meters it as `export.review` does. If the true peak is over the target, it lowers the limiter ceiling by the excess plus 0.05 dB, for up to three trials. The final review checks the delivered file's true peak and warns when it is over. The result's `mix` gives the chosen ceiling and the AAC true peak.
- **Music beds.**
  - `check` estimates the film's length: narration at 2.6 words/s (measured for `ryan`) or a supplied take's own length, through the build's timing plan. It warns `MUSIC_MAY_END_EARLY` when the bed is shorter than the estimate, or within 10% of it.
  - The build warns `MUSIC_ENDS_EARLY` once timing is known.
  - New `music.loop: "bars"` repeats the bed from its start on whole 4/4 bars at `bpm`. The repeats are butt-joined clips, the last one fades out, and each is ducked.
- The speech check's receipt now keeps its comparison (`match_ratio`, `matched` and so on). Before, it read them from the wrong level and stored nothing.

Measured on Linux with FFmpeg 6.1.1's AAC encoder at the default 320 kb/s, on original synthetic mixes (not the demo):
- The audio-only M4A decodes to exactly the samples of the MP4's audio from the same snapshot, by SHA-256 of the decoded PCM. So the trial predicts the delivery.
- Overshoot is not monotonic in the ceiling. One harsh bed delivered -0.83 dBTP from a -1.0 dBFS ceiling and -0.70 from -1.5. It delivered +1.54 from -1.85, -1.88 from -2.0 and +0.50 from -2.3. That is why the mix measures each encode instead of trusting a fixed headroom.

Verification:
- **New `tests/production.py` cases.**
  - Speech and review warnings, from engine-shaped review documents.
  - Exact loop placements, and `MUSIC_TOO_SHORT`.
  - The length estimate against a hand-computed 19.68 s for four bed lengths, and `check`'s stderr line.
  - The `final_export` gate's warnings and staleness.
  - The mix through the engine: a looped harsh bed at -10 LKFS. It took two trials here: -1.5 dBFS gave -0.30 dBTP, and -2.25 dBFS gave -1.45. Each correction must follow the rule. The chosen trial's decoded audio must equal an MP4 export's, and its review must read the same true peak.
- **Where it ran.** This session ran on Linux, where the fixture cannot run unchanged, even at the previous commit: manifests require Windows drive paths, the engine's job queue and speech runtime are Windows-only, and the template scenes need `arial.ttf`. The offline part passed here with a local shim that allowed POSIX paths and ran queued commands synchronously; it has not run on the Windows machine.
- **Linux harness.** The real coordinator built a 12.96 s film with a PixelForge stand-in, supplied narration, and stubbed alignment and recognition. It warned `MUSIC_ENDS_EARLY` and `AUDIO_SILENCE` with a 9 s bed, and `SPEECH_CHECK_FAILED` from an injected recognition failure. `status` and the gate showed all three. `music.loop: "bars"` cleared the music warnings. A harsh bed at -9 LKFS showed the trials failing honestly, with every trial listed in `PEAK_OVER_TARGET`.
- **Not done here.** The demo was not rebuilt, because its folder and the companions (PixelForge, Qwen, the WSL speech runtime) are on the Windows machine. `tools/ship.py` could not gate on Linux either: `cargo clippy -D warnings` fails on Windows-only dead code at the previous commit, and the fixtures need Windows. The full companion run of `tests/production.py` is also outstanding.

No capability points change: this is agent workflow over existing editing capabilities. Evidence in `verification/latest.json` stays stale until the next thorough run.
## 5 October 2026: H.264 exports stream straight from the timeline

On main `d3c9140`, the progress demo's final cut (`pip-explainer` revision 13: 80.64 s of 1080p25, 14 FFV1 scene shots, 7 narration clips and a ducked music bed) exported to H.264 in 127 s. Revision 10, with a caption overlay and a picture-in-picture clip, took 112 s warm. Export was the slowest single step of a new video. A logging shim on FFmpeg timed revision 13's warm export:
- The timeline graph wrote the lossless FFV1 intermediate with one encoder thread: 83 s. The graph alone runs in 14 s.
- x264 read the intermediate back with one thread: 49 s.
- Verification decoded the delivery twice, one decode after the other: 3.4 s for the timestamp scan and 6.1 s for the RGB digest.
- Probes, PCM checks and source hashes took about 1.5 s.

The changes:
- **No intermediate for H.264 video.** One FFmpeg run executes the reference graph and converts and encodes its picture and mix. With engine-composited overlays, the encoder fed by the compositor does the same. That run also returns exactly what it encoded:
  - the packed RGB24 frames on stdout, which the engine counts and hashes as they arrive;
  - the PCM samples, written to a scratch file.

  Both must hold exactly the range's frames and samples. The receipt's `verification.timeline_video_sha256` and `timeline_audio_sha256` equal a reference export's decoded digests of the same range. The delivery fixture checks them against its own independently generated frames and samples. Two-pass encodes run the graph twice, and both passes must receive identical frames. Reference and PNG profiles, audio-only delivery and joined chunks (more than 64 clips per graph) keep the verified intermediate.
- **Threaded encoding that still repeats.** x264 runs eight slice threads and the RGB-to-YUV scaler eight threads, both fixed counts. x264's frame threads were tried first and rejected: under the VBV cap their rate control depends on frame arrival timing. Three exports of one timeline gave three different pictures, which `delivery_profiles`' concurrent repeatability check caught. Slices cost about 4 % more bytes at the same CRF. With one x264 thread, the streamed path decodes bit-identically to the old path on the demo (decoded RGB SHA-256 `e07031bb…`), and AAC output is identical, so the threading mode is the only change to delivered content.
- **Parallel verification.** The timestamp scan, the RGB digest, the PCM decode, the AAC priming probe and the source re-hash now run at the same time. The documented checks themselves are unchanged.
- **Overlay decoders read ahead.** The engine compositor used to read the base picture and each overlay from their pipes one after the other, on one thread. For the demo's full-frame caption that is 14.5 MB per frame. Each decoder now has its own reader thread, up to two frames ahead, so the transfers overlap each other and the composition. The composition arithmetic is unchanged, and so is the overlay export's decoded output. In an alternating A/B on revision 10 the read-ahead alone took the export from 42.5 s to 35.6 s (medians of 3).
- `export.run` progress for H.264 video now reads `inspecting`, `encoding` and `verifying`. Peak FFmpeg memory is unchanged at about 4 GB for the demo.

Measured with release builds of `d3c9140` and of this change rebased on main `68dc052`, back to back, while other sessions kept the machine's 32 threads 8-37 % busy before most runs (99 % before one). Source inspections were warm, so the parallel cold inspection that landed meanwhile does not enter. Medians of 3 runs:

| Export of the demo | `d3c9140` | Now |
| --- | ---: | ---: |
| Final cut (revision 13) | 115.2 s | 34.0 s |
| Caption overlay + picture-in-picture (revision 10) | 118.0 s | 30.9 s |

The streamed run is now bounded by FFmpeg's single filter-graph thread (about 145 fps here), not by x264: a `veryfast` preset measured no faster. Verification is bounded by SHA-256 of the 12.5 GB of decoded RGB, at about 1.7 GB/s. For that reason a draft preset and an NVENC option were not added. Segment-parallel encoding was not built either: it would need VBV continuity across joins, and a per-segment digest instead of one.

Not changed:
- the documented checks;
- the output container, timing, profile, level and color tags;
- `export.review`'s inputs.

The FFV1 intermediates of reference and PNG exports still encode with one thread (`render.rs`, `track_render.rs`).

Tests:
- unit tests for the argument layout, plan parsing and the exact pipelined digest;
- the delivery fixture asserts the streamed digests;
- its fault injection now targets the call that writes the staged MP4;
- the dynamics fixture exports its master-limited timeline to H.264, and requires the PCM the encoder received to equal the limiter oracle exactly.

These fixtures pass: delivery, delivery_profiles, overlays, tracks, transitions, native_timing, export_formats, agent_ergonomics, color, hdr, native_scenes, transcripts, queue_recovery and dynamics (quick mode, with the CUDA decode device). No scoring changed. Evidence stays stale until the next thorough run.
## 5 October 2026: spatial and masked layers composite about three times faster

The visual-effects stress test (`C:\DEV\CutboltData\vfx-stress-20261005`, VFX-STRESS.md items 7 and 8) left two compositing paths slow after `d4eaf9d`:
- a bilinear Ken Burns zoom of one full-frame 1080p layer cost about 42 CPU-seconds per 10 s;
- eight rotating 512 px sprites cost about 35 CPU-seconds;
- a layer with a feathered or animated mask took the general per-pixel path, about 24 ms per 1080p layer-frame against 9 ms for the row kernel.

Profiling a single 1080p frame showed that libm `round`, suspected first, was not the cost: a rounding helper without it measured no faster, and was dropped. The time went into per-tap callbacks, 128-bit sums and per-pixel mapping.

The changes. Decoded frames and audio stay identical:
- **Masks by axis.** A rectangle mask's coverage depends on the smaller of the horizontal and vertical edge distances through a ramp that never decreases. Coverage is therefore the smaller of a per-column and a per-row value, inverted when the mask is. Each layer-frame computes those values once (`MaskAxes`) instead of evaluating the mask per pixel.
- **Masked rows.** Unscaled, unrotated normal-blend layers take the row path with a mask too. Runs at full coverage use the unmasked 32-bit row kernel, uncovered runs are skipped, and only feathered edges evaluate `masked_channel`.
- **Spatial taps.**
  - Sums of tap weight x coverage x premultiplied color stay below 2^64, so taps accumulate in 64 bits; only the final blend uses 128-bit products.
  - A spatial layer without per-frame effects reads its stored pixels directly wherever all of a sample's taps lie inside the image. Other pixels call the per-tap closure, as before.
  - Direct reads use exact closed forms. At full coverage the normal blend factors out 2^16, which removes the 128-bit products. One nearest tap reduces to the 32-bit row equation. Four opaque bilinear taps reduce to ((N + 255 x 2^31) >> 32) / 255. Bilinear weights interpolate each row, then the two rows.
- **Axis-aligned mappings.** When a cross term of the inverse mapping is zero (no rotation off the quarter turns), it adds the same signed zero in every row. Each column's source x, or each row's source y, is then rounded once with the same operations. This covers Ken Burns zooms, pans, flips and aspect fits.
- **Row spans.** Each row visits only the columns whose samples can land within a pixel of the crop, solved from the mapping with one source pixel and two destination pixels of margin. A rotated sprite no longer visits the empty corners of its bounding box.
- **Row bands.** Processors that no frame keeps busy draw a large spatial layer's rows in parallel bands. This applies to `scene.still`, static bases, and renders whose few frames or memory-bounded workers leave processors idle.
- **Effects once per sampled source pixel.** Spatial layers whose effects change over time used to evaluate the chain at every tap, four times per bilinear pixel. A straight layer now processes once per frame the source pixels its taps can reach, with the bound mapped back from the destination area, unless those pixels outnumber the taps. It then reads them directly. Effects read only a pixel and its position, so the values are unchanged, and any tap outside the region still evaluates the chain itself.
- **Transfer tables.** Animated keys and selective grades still run per pixel per frame. While a stage has not yet changed a straight pixel, its linear, encoded and quantized values come from 256-entry tables of the same functions. A fully keyed pixel returns transparent before its color is computed.

Release builds of `b546b1a` (before) and this change ran back to back on each scene, on the 32-thread development machine. Other sessions kept it 7-81 % busy. "Engine CPU" is the engine process's own CPU time for a 10 s 1080p25 render. Every row's decoded video and audio hashes match (`scripts/ab.py`, which now records the load and takes the builds from `CUTBOLT_AB_OLD`/`CUTBOLT_AB_NEW`).

| 10 s 1080p25 scene | Engine CPU before | After | Wall before | After |
| --- | ---: | ---: | ---: | ---: |
| Bilinear Ken Burns zoom of one full-frame layer | 39.1 s | 13.4 s | 5.9 s | 5.1 s |
| The same with a constant grade | 42.5 s | 13.6 s | 9.2 s | 6.2 s |
| The same with nearest sampling | 19.9 s | 10.2 s | 5.3 s | 5.5 s |
| The same with a feathered mask, over a full-frame layer | 49.2 s | 23.2 s | 5.8 s | 5.0 s |
| The same as a transparent overlay of an alpha layer | 86.6 s | 47.3 s | 5.3 s | 4.0 s |
| The same zooming a chroma key with animated strength | 618.6 s | 82.7 s | 27.3 s | 5.6 s |
| 8 rotating 512 px sprites | 35.0 s | 13.9 s | 6.3 s | 5.6 s |
| The same with feathered masks | 38.4 s | 20.1 s | 8.8 s | 8.0 s |
| The same with an animated selective grade | 238.0 s | 29.6 s | 14.6 s | 6.4 s |
| 9 animated layers with feathered moving masks | 69.5 s | 26.4 s | 5.7 s | 4.2 s |
| 9 animated layers with still feathered masks | 72.9 s | 25.3 s | 5.3 s | 4.1 s |
| 9 animated layers with hard inverted masks | 49.8 s | 20.6 s | 4.5 s | 3.9 s |
| One full-frame chroma key with animated strength, moving | 141.3 s | 79.5 s | 7.5 s | 6.0 s |
| 8 selective grades with animated mix on animated layers | 628.1 s | 188.0 s | 33.5 s | 12.8 s |

Unchanged paths stayed within noise: the explainer stage, 9 animated layers, animated grades, constant keys and selective grades, and 8 transparent layers. Most 10 s scenes still take 4-8 s of wall time, because encoding and verification cost about 25 CPU-seconds each.

One 1080p frame on one thread, timed with a temporary benchmark (minimum of 15 interleaved rounds):

| Frame | Before | After | After, 16 bands |
| --- | ---: | ---: | ---: |
| Bilinear Ken Burns at 1.1x | 75.8 ms | 24.1 ms | 3.3 ms |
| Nearest Ken Burns at 1.1x | 48.4 ms | 16.0 ms | 2.8 ms |
| One 512 px sprite rotated 37 degrees | 13.3 ms | 5.2 ms | 1.3 ms |

`scene.still` of these scenes (median of 7 alternating runs, `scripts/stills.py`) went from 0.69 to 0.67 s for the Ken Burns zoom and from 0.70 to 0.57 s with its mask. Decoding, hashing and PNG encoding dominate a still.

Tests:
- `spatial` compares `draw` with the former per-pixel implementation, kept as a test reference, on 3,000 random cases. They cover arbitrary and quadrant rotations, scales, flips, pixel aspect, both samplings and edges, viewports, compensation clipping, three blends, opacity, straight, premultiplied, opaque and matte sources, per-pixel and rectangle coverage, direct reads, and one and three bands.
- `composite` checks mask axes against per-pixel coverage for every feather edge, inversion and empty rectangle, and the masked row kernel against `masked_channel` for every alpha.
- `effects` checks the tables bit for bit, and nine per-pixel chains against the former processing on about 56,000 colors at four alphas in each encoding.
- `scene` composes a scene with masked rows, masked, keyed, graded and plain spatial layers, rotated and axis-aligned, opaque and transparent, with and without the static base and processed sources. Every frame equals the former per-pixel paths at one and three threads.
- Three injected faults were caught: a wrong mask axis value, an "unchanged pixel" flag left set after a grade, and a source position off by one in the per-frame effect region.

The scenes, compositing, spatial, keying, selection, grading, temporal, geometry, reframing, stabilization, tracking, captions, overlays, native_scenes, animation, easing and graphics fixtures pass with this change (quick tier, 17 of 17).

**Still slow (open):**
- Keys and selective grades that change over time on non-spatial layers still cost 80-190 CPU-seconds per 10 s of 1080p.
- Transparent scenes compose every layer twice, once for color and once for the matte.
- Encoding and verification take most of a scene's wall time.

These are speed improvements only and earn no capability points. Evidence stays stale until the next thorough run.

## 5 October 2026: recognition vocabulary and uncovered speech

Known-text alignment fixed two demo problems (ISSUES.md 5 and 6) for synthesized narration, but not for real recorded speech:
- **Names.** Whisper small heard "PixelForge" as "pixel forge" and "Cutbolt" as "cut bolt". `export.review` of the final cut matched 136 of 138 words; the two misses were these names.
- **Fillers.** It dropped the "um" from "Play the frames in order and, um, the character moves", so `transcript.fillers` had nothing to remove.

The changes:
- **Vocabulary.** `transcript.transcribe` and `media.transcribe` take `vocabulary`, up to 32 terms.
  - The terms become the recognizer's prompt for every decode of every window. The worker checks the prompt against the recognizer's 223-token context with its own tokenizer.
  - Two to four words that run together into a one-word term are respelled to it (`pixel forge,` becomes `PixelForge,`).
  - Documents record the terms in `recognition.vocabulary`. Documents without a vocabulary serialize, and so fingerprint, as before.
  - With `um` and `uh` in the vocabulary, the recognizer writes fillers down.
- **Uncovered speech.** After alignment, the worker takes the acoustic model's own best label in every 20 ms frame.
  - Letters outside every word's CTC span, grown over their voiced audio, become the document's new optional `uncovered` list, with the letters read (`AM`). They are never words.
  - A sound that runs on into a word without a dip in level is left to that word, as its onset or ending. Word intervals are unchanged.
  - A word's duration was tried as the signal and rejected: the two "and"s of that line last 0.73 s and 0.69 s, and only the first is followed by the filler.
- **Readers.**
  - `transcript.fillers` lists uncovered sounds with their neighbours and `filler_like`, and with `uncovered: true` cuts the filler-like ones like filler words.
  - `transcript.correct` drops a sound once a word covers it, and rebinding moves sounds with the words.
  - `media.transcribe` lists the sounds.
  - `export.review` lists those heard in the cut. It prompts recognition with known terms: the source transcripts' vocabularies, then expected words that look like names. A name split on one side matches the whole name on the other (`joined_matches`).

Measured on the demo with a release build. The machine was shared with other sessions, so the times are not comparable to earlier entries.
- **Narration lines.** Recognized without a vocabulary, s3 left its "um" out, and it was the one uncovered sound: `AM` at 2.615–3.145 s, between "and" and "the". The other six lines had none. With `["um", "uh", "PixelForge", "Cutbolt"]`, s3 reads "and um," and s7 has both names whole; every line kept its other words, and none had uncovered sounds.
- **Fillers on the final cut.** With the timeline's narration assets recognized without a vocabulary, `transcript.fillers` on revision 13 lists that `AM` at 29.735–30.265 s, between "and" and "the". With `uncovered: true` it proposes one ripple cut, 29.72–30.28 s (0.56 s).
- **Review.** `export.review` of the `d3c9140` final cut prompted recognition with the names it found in the transcripts (`PixelForge`, `Cutbolt`). It heard all 138 expected words (136 before), and listed the "um" still in the cut as uncovered speech at 29.735–30.3 s.

Fixture coverage:
- `transcripts`:
  - The review oracle reads the joined-match rule, and a split heard word and an uncovered sound are reviewed.
  - A filler left out of a transcript is listed and then cut exactly as the word was.
  - Words, short sounds and corrections are covered, and invalid vocabularies are rejected.
- `transcription`:
  - Pure checks of respelling, prompts, readings and uncovered sounds.
  - SAPI speech of "PixelForge … Cutbolt" is recognized as "Pyxel Forge" and "cut bolt" without a vocabulary, and as both names with one.
  - A script that leaves out its "um" leaves one uncovered `UM` between "circle," and "and", inside the synthesizer's word clock; `transcript.fillers` cuts it.
  - The English and Greek passages report no uncovered sounds.

Unit tests cover document bounds, stitching, known terms, joined matches and the review's seams. Both fixtures pass in the quick tier; no thorough run was made, so evidence and scoring are unchanged.
## 5 October 2026: a narrated explainer from one manifest

The progress demo (`C:\DEV\CutboltData\demo-progress-20261005`) made an 80.64 s narrated pixel-art explainer in about 2 h 12 min. About 75 of the first 97 minutes were agent authoring: a PixelForge art generator, a scene builder, ten step scripts and about 170 MCP calls. Engine compute for the same steps is now a few minutes. The target was a new video in the same style in under 3 minutes end to end.

The changes:
- **A production manifest, `cutbolt-production-1`.** Script lines, one visual beat per scene, palette, motion patterns, music, timing policy, delivery, review policy and overrides. It is validated strictly; unknown fields fail with the field named. [docs/pipeline/example.production.json](pipeline/example.production.json) is now the six-scene pilot as an executable manifest.
- **The pixel-stage template** (`tools/cutbolt_production/pixel_stage.py`). It is the demo's art generator and scene builder, generalized:
  - original PixelForge recipes, recoloured by named palette slots;
  - eight beat types: title, switch, cards, strip, compare, recolor, travel, end;
  - native 1920x1080 scenes whose cue layers start on the frame where the narrator says their word;
  - one scene per story beat, with no shot slicing, since scenes now last two minutes.
- **A local coordinator, `tools/production.py`, not an engine command.** It runs every stage as a durable, resumable job:
  - PixelForge art;
  - one batched Qwen load for all lines (`tools/qwen_tts_worker.py`), 43 s of speech generated in 30 s against 67 s line by line;
  - voice assets;
  - known-text alignment of those assets;
  - captions;
  - scenes on parallel job lanes;
  - mix;
  - one saved-session revision;
  - export, then a final review, with a speech check on an audio-only render of the same revision beside the export.

  Every stage has a content key and a receipt, so the contract's invalidation rules follow from the data. Interrupted stages resume as the same attempt and collect their engine jobs by request ID. Review decisions bind to identities, and agents' decisions on human-required gates stay advice. [PRODUCTION.md](PRODUCTION.md) records why this is a coordinator beside the engine.
- **One sentence in the MCP instructions** points agents to it. `tools/impact.py` now follows fixtures into the `tools/` modules they import, so changing the coordinator re-runs its fixture.

Verification:
- `tests/production.py` passes its offline checks: manifest rejections, template art and scenes, timing, reconciliation, review gates and worker refusal.
- With the companions installed and `CUTBOLT_PRODUCTION_CONFIG`, `_MUSIC` and `_FONT` set, it also passes a real build, a repeat that reuses every stage, a one-line rebuild and a palette rebuild. The verifier runs the offline part.

Measured: a new six-scene, 44.64 s video from a new manifest took **252.5 s** from the timer start to the reviewed delivery, with **3 agent calls**, on a machine busy with other sessions' verification. That is not under 3 minutes. The H.264 export (96-99 s) and narration (49-53 s) are the largest stages. Details, the other runs and the partial Y cases are in [RESULTS.md](pipeline/RESULTS.md#production-coordinator-5-october-2026).

No capability points change: this is agent workflow over existing editing capabilities. Evidence in `verification/latest.json` is stale until the next thorough run.
## 5 October 2026: cheaper first inspection of a timeline's sources

On main `d3c9140`, the first review of the progress demo's 80.64 s 1080p25 timeline was slow (`C:\DEV\CutboltData\demo-progress-20261005`, FINDINGS-speed.md "Before and after"). The timeline has 14 FFV1 scene shots, a full-length caption overlay, a picture-in-picture clip, 7 narration assets and an 80 s music asset. Its first `preview.frame` took 21.6 s against 0.3–2.5 s warm, and `preview.cuts` 61 s against 6.8 s. The overlay export took 217 s against 106 s.

Measured first, per file, on the demo's sources:
- **Hashing is not the cost.** SHA-256 takes at most 0.04 s per file, and the packet listing 0.1–0.4 s.
- **The strict decode is the cost.** It took 25.5 s for the caption overlay, 20.5 s for the music asset's black picture and 1.6 s per scene shot, decoding one source at a time on one decoder thread.
- **Decoder threads.** `-threads 16` gives byte-identical frame listings and cuts the overlay's decode to 3.2 s. That change shipped separately in `d4eaf9d`.
- **Parallel launches.** Four inspections at a time took the 14 scene shots from 6.3 s to 2.2 s; eight lanes gave little more.

The changes:
- **Parallel inspection.** A render, preview or export gathers the inspections its window needs and makes them up to four at a time, largest file first (`render::inspect_many`, `track_render::Graph::prefetch`). Legacy sequential timelines do the same.
  - The graph then takes each result in its usual order, so errors, receipts and identity checks are unchanged.
  - A request for an inspection already running in the process waits for it, so a file is never decoded twice at once.
  - The queue's render worker, whose control cannot be shared between threads, inspects one source at a time as before.
- **Contact sheets read four cells at a time** (`preview.cuts`, `preview.sheet`). Cells are placed in order, and the first failing cell's error is reported.
- **Audio-only sources are packet-timed.** A source that only feeds audio tracks in a render with pictures is timed from its FFV1 packets, as in audio-only exports, so its pictures are not decoded. Its audio samples come from the same packets either way, and a picture use of the same source still decodes it frame by frame. On the demo, 3,714 frames of the music and narration assets' black 1080p picture are no longer decoded: about 38 s on one decoder thread, or about 10 s on 16.
- **A pass records the inspections it proves** (`render::implied`):
  - an opaque `bgr0` file checked for an opaque track also passes the alpha-overlay check, which only also accepts `bgra`;
  - a frame-by-frame pass whose packets carry the same frame times proves the packet-timed check.

  So a scene rendered moments ago and placed as picture-in-picture, or a conformed file used on an audio track, is no longer decoded on first use. A packet-timed pass never stands in for a frame-by-frame one. Keys still bind the source's SHA-256 and size, so changed bytes are always inspected again, and entries stay in the workspace's `.cutbolt/cache/inspections`.

Two of the suggested ideas were not taken:
- **Hashing during the decode.** It would save at most about 0.2 s per pass over the demo's 375 MB.
- **Verifying only the ranges a preview reads.** After these changes the longest remaining cold inspection is the overlay's 3 s decode, and a range-limited check would make preview verification weaker than the documented frame-by-frame check.

Measured with release builds on copies of the demo workspace. Engines were interleaved step by step, and about half of the machine's 32 threads were busy with other sessions throughout, so warm times are well above the earlier quiet-machine figures. "Cold" means no inspection entry in memory or on disk; warm repeats the call in the same MCP server. Round 1 compared `d3c9140`, `d3c9140` with the 16 decoder threads that `d4eaf9d` shipped, and this change without and with those threads. Round 2 compared `d3c9140`, main `2313efd` and this change on `2313efd`. In round 1, a build and test run of this change overlapped the two baseline `preview.cuts` runs; round 2 had no such overlap, and its numbers agree.

Inspecting all 25 sources of the timeline (`render.plan`, which inspects everything and renders nothing), two runs each:

| | `d3c9140` | main `2313efd` | This change |
| --- | ---: | ---: | ---: |
| Cold | 105.8 s, 97.8 s | 19.9 s, 22.3 s | **5.7 s, 6.2 s** |
| Warm | 0.3 s | 0.3 s | 0.1 s |

Round 2, cold / warm:

| Call | `d3c9140` | main `2313efd` | This change |
| --- | ---: | ---: | ---: |
| `preview.frame` at 58.08 s | 39.3 / 4.6 s | 17.7 / 5.0 s | **10.8** / 4.8 s |
| `preview.cuts`, 13 cuts | 158.3 / 81 s | 129.4 / 85 s | **51.8 / 31 s** |
| Overlay H.264 export | 250.5 / 156 s | 166.2 / 178 s | **151.1** / 174 s |

Round 1, cold / warm:

| Call | `d3c9140` | + decoder threads | This change alone | This change + threads |
| --- | ---: | ---: | ---: | ---: |
| `preview.frame` | 29.6 / 7.1 s | 10.3 / 3.1 s | 21.5 / 2.9 s | **7.4** / 3.3 s |
| `preview.cuts` | 159.1 / 113 s | 139.8 / 78 s | 82.6 / 35 s | **48.0 / 32 s** |
| Overlay export | 285.2 / 167 s | 187.1 / 158 s | 206.7 / 154 s | **151.6** / 148 s |

In round 1 the export's cold penalty (cold minus warm) fell from 118 s to 30 s with decoder threads, and to 4 s with this change on top. In round 2 the warm exports varied by more than the remaining difference. `preview.cuts` is also faster when warm, because its cells are read four at a time. `preview.frame`'s warm path is unchanged. A first preview of a file Cutbolt has just written and verified is a warm one; the `overlays` check below shows no decode for it.

Tests:
- `overlays` gained a check with a logging ffprobe:
  - a freshly rendered opaque scene used as picture-in-picture is not decoded again;
  - a source on an audio track is packet-listed but never decoded;
  - a warm export launches no source inspection;
  - a 10-cell contact sheet read in parallel decodes each of its three sources exactly once;
  - replacing a source's bytes makes it inspected again, and the exports and sheet match the oracle pixel for pixel.

  Against `d3c9140` the check fails: the scene and the audio-only source are both decoded.
- New unit tests cover the implied-entry rules and the lane and per-key limits.

No scoring changed. Evidence stays stale until the next thorough run.
## 5 October 2026: scene work limits sized for the faster compositor

The visual-effects stress test (`C:\DEV\CutboltData\vfx-stress-20261005`, VFX-STRESS.md, "Limits that block real use") found scene limits still sized for the per-pixel compositor that `d4eaf9d` replaced. Its `scene.inspect` probes, on release builds of `c0fe223` and of this change:

| Probe | Before | After |
| --- | --- | --- |
| 11 unchanging full-frame 1080p layers, 120 s | rejected at 68.4 billion pixels | 22.8 million; rendered in 44.6 s, 277 MB engine peak |
| 2 layers, 8 shutter samples, 1080p, 1 s | rejected (2 frames passed) | accepted |
| 480 x 270, 4 samples, 10 s | rejected | accepted |
| 8 samples at 1080p for 120 s, background and one sprite | rejected | accepted, 56.1 billion |
| 8 samples at 1080p for 60 s, background and 12 moving sprites | rejected | 62.6 billion; rendered in 47 s, 525 MB engine peak |
| One 3D plane at 1080p, 1 s | rejected (about 8 frames passed) | accepted; four planes for 120 s too |
| 25 expression nodes over 120 s | rejected (21 passed) | accepted; every graph at every length |
| Tracking a 1920 x 1080 shot | rejected above 512 pixels per axis | tracked exactly, 0.6 s |

No scene the old limits accepted is now rejected.

The changes:
- **Unchanging bottom layers count once.** `static_base` composites them once per render, and now the work estimate counts them once too. A layer counts once when its recipe alone proves it never changes: it lasts the whole scene and shows graphics or one held image (one per tile) that does not end early. It also has no position or opacity curves, expression bindings, mask or effect curves, or spatial curves or compensation, and every layer below it qualifies too.
  - Receipts report `work.static_layers`, and the `LIMIT_EXCEEDED` message names the rule.
  - A render that finds fewer layers to cache than the estimate counted fails instead of exceeding the approved work.
  - `scene.still` caches them too.
- **Shutter samples outside the scene no longer disable that cache.** Those samples show the bare backdrop, as before; the cache compares only in-scene samples. A centered shutter therefore keeps an unchanging background.
- **Shutter sampling shares the scene budget.**
  - The 67,108,864 layer-pixel visit cap is gone. Every changing layer already counted at every sample, and averaging now adds the whole scene once per sample: at 1080p a sample costs about as much as a full-frame layer.
  - Parameter records rise from 32,768 to 460,800, as many as 64 layers keep over 7,200 frames without sampling. With every value changing at every sample, 460,800 records peaked at 1.3 GB and returned a 27 MB receipt, the same as the unsampled scene that was already allowed.
- **Cheaper averaging, identical output.** Each frame reuses one sample buffer and sums in 16 bits (32 x 255 fits), instead of allocating 6 MB per sample and 25 MB of 32-bit sums per frame. A render runs fewer workers if this scratch would pass about 512 MiB. On a 1080p scene of 250 frames with 32 samples, runs alternated:
  - wall time 15.3-16.1 s before, 9.6-10.0 s after;
  - engine CPU 132-141 s before, 42-69 s after;
  - engine peak 955-972 MB before, 426-543 MB after.

  Four shutter scenes decode identically on the old and new builds: centered, open, late-phase and transparent.
- **3D geometry.**
  - Each pixel no longer allocates a hit list, and a perspective camera's per-plane ray origin is computed once per frame from the same values. Decoded output is identical, with about a third less engine CPU at 1080p.
  - A ray-plane visit measured about 40 ns, half a bilinear spatial pixel, so visits rise from 16,777,216 to the scene's 64 billion. One plane at 1080p rendered 10 s in 7.8 s and 30 s in 11.1 s.
  - Node records stay at 32,768: each one reports matrices and plane state, about 0.8 KB of receipt.
- **Expressions.** A render may make 1,843,200 node evaluations and keep 230,400 bound values: every node and binding over 7,200 unsampled frames. Before, the limits were 65,536 evaluations and 8,000 samples. An evaluation measured about 0.4 µs. Read-only `expression.inspect` keeps its 256 times.
- **Tracking and stabilization** read sources up to the scene's 4096 pixels per axis instead of 512, within its 64-million decoded-pixel budget: up to 30 distinct 1080p images.

Measured on the 32-thread development machine while other sessions kept it 45-100 % busy. The measurement scripts and results are in `C:\DEV\CutboltData\vfx-stress-20261005\caps`.

Tests:
- Rust tests cover the counted-once rule against every disqualifier, and the cache finding at least the counted layers. They also check that a centered shutter keeps the cache with identical opaque and transparent frames, and they cover the work arithmetic.
- `native_scenes` gives `expected_work` an independent version of the rule. It accepts 32 still full-frame titles for two minutes, counted once, and rejects them once the bottom one fades.
- `temporal` renders the former 67,108,864-pixel maximum, now counted with its averaging, and all 460,800 records. It checks the 64-billion boundary at 4000 x 2000 with 32 samples (249 frames pass, 250 fail) and rejects 462,848 records and 1,848,000 evaluations.
- `geometry` rejects 64,128,000,000 visits from planes active for only 64 of 501 frames.
- `expressions` inspects the 256-node graph over 7,200 frames and rejects twice that work and 460,800 bound values.
- `tracking` follows a texture across a 1920 x 1080 shot.

These are limits, not features: no capability points change. X01-X03 keep their check names; the record and budget checks inside them changed with the limits. Evidence stays stale until the next thorough run.
## 5 October 2026: long sources are refused, never silently shortened

`media.inspect` readiness recipes and `media.prepare` capped a proposed whole-source conversion at `media.conform`'s 45,000-frame output limit without saying so. A 780 s, 60 fps MP4 got a 750 s recipe, so an agent lost the last 30 s of footage without being told. `color.match` built its target recipe the same way. Found while drafting roadmap item B1.

The changes:
- **Refuse, don't clamp.** The readiness recipe builders (`readiness::conform` and `conform_audio`) now refuse a source longer than 45,000 frames at the proposed rate. Readiness already refused other sources `media.conform` cannot take whole (HDR, non-BT.709 color), so this follows the same rule. The reason gives the source's frames and seconds at that rate, the limit, and the frames and seconds a whole-source recipe would drop. It also says to convert in parts with `source_in` and `duration`.
  - `media.inspect` returns that reason in `timeline.reasons`, with no `conform` proposal.
  - `media.prepare` with `path` fails with `UNSUPPORTED_MEDIA` and the same message before converting anything. With `paths`, the file is listed as a failure and the others continue.
  - The limit is counted at the conversion's rate, so a 13-minute 60 fps clip is refused at 60 fps but fits a 30 fps project. Exactly 45,000 frames is still proposed whole.
- **Integrated with audio-only assets.** This change was made before WAVs became audio-only assets (`277f0d2`) and was merged onto them afterwards. The 45,000-frame limit now applies to video and to the older black-picture audio kind (`conform_audio`, from an explicit `.mkv` output). A WAV prepared as an audio-only asset has no frames: `conform_audio_only` refuses one longer than its one-hour limit in the same way, instead of cutting it to the hour.
- **`color.match` checks its target first.** It builds the target's recipe before decoding histograms or writing the `.cube` table. A target it cannot convert whole is refused with no table left behind. Before, an HDR or BT.601 target was refused only after its table had been written.
- **Docs.** [USAGE.md](USAGE.md) (media readiness and `media.prepare`), [CONFORM.md](CONFORM.md), [LUTS_SCOPES.md](LUTS_SCOPES.md) and the MCP descriptions of `media.inspect` and `media.prepare` state the limit and the refusal.

Tests:
- Rust tests cover the 780 s, 60 fps case with its exact message, a source of exactly 45,000 frames, `media.prepare`'s verified duration at 24 and 25 fps, the 1501.5 s limit at 30000/1001, and an over-long PCM16 WAV. Since the merge, that test checks that a 1801 s WAV becomes an audio-only asset whole, that the black-picture kind refuses it at 25 fps and fits it at 24, and that audio-only preparation accepts 3600 s and refuses 3601 s.
- The `conform` fixture adds a 781 s, 60 fps FFV1 source (46,860 frames). `media.inspect` gives no recipe, `media.prepare` with `path` and with `paths` fails with `UNSUPPORTED_MEDIA`, and no output is written.

This is a correctness fix: no scoring changed. Evidence stays stale until the next thorough run.
## 5 October 2026: workspace paths come back relative on every platform

With `--workspace`, [AGENT_INTERFACE.md](AGENT_INTERFACE.md#workspace) promises that output files, probed sources and job receipts come back relative to the workspace. On Linux they came back absolute: `media.prepare` with `"path": "clip.mp4"` reported `output` and `asset.path` as `/…/ws/clip-prepared.mkv` (found while writing HYPERFRAMES_STRATEGY.md, roadmap item A7). `Workspace::present` recognized engine paths only by the `\\?\` prefix that canonicalization adds on Windows, so elsewhere it relativized nothing. That covered every publisher, not just `media.prepare`: `media.conform`, `scene.render`, `scene.still`, `export.run`, `preview.range`, `render.run` and `session.backup` outputs, and `media.inspect`'s `path` (its `identity.path` is relative by construction).

The changes:
- **Any absolute path inside the workspace is reported relative**, with `/` separators and `.` for the workspace itself, on every platform. The Windows prefix is still stripped from paths outside it. The documented exception stays: an unmarked path in a project snapshot's `assets` is the caller's own and comes back as written. Diagnostics that name an asset's file, such as `timeline.check`'s `missing_media` detail, report it relative like other paths. The rule lives in `present`, so it covers every command, including `job.wait` and `job.status`.
- **Relative relink paths resolve against the workspace.** `media.relink` and `media.proxy.relink` require absolute paths, so `session.apply` would refuse the relative paths that `registry.relink` and `proxy.relink` now propose (and already proposed on Windows). The workspace resolves them as it does relink `candidates`, rejecting `..`.

Tests:
- The `workspace.rs` reporting test built Windows-only strings and so failed on Linux. It now covers marked and unmarked paths, the workspace itself, a sibling folder sharing its name as a prefix, and project assets. A new test applies a `registry.relink` proposal through `session.apply` and recovers a `session.backup` from its reported identity. It also rejects `..` in a relink path, and checks that a backup without a workspace is still reported absolute.
- `agent_ergonomics` adds `ergonomics.workspace_paths_relative`. In a workspace, no string reported by `media.inspect`, `media.prepare` (with `path` and with `paths`) or an audio-only `export.run` names the workspace folder. The reported files exist, and a session is built from the reported assets. Where jobs are available (Windows), `job.start` with `media.prepare` and its `job.wait` are checked the same way. Without a workspace, `media.prepare` still reports absolute paths. The check fails on the previous engine.

Not verified here: the `job.start` case, because background jobs need Windows, and `captions.render`, which reports through the same step. `cargo test` on Linux still fails `jobs::pool::tests::jobs_writing_the_same_path_keep_submission_order`, as before this change: a case-insensitive assertion sits outside its Windows guard. The evidence is stale until the next thorough run. No scoring changed.

## 5 October 2026: independent jobs run at once in one job root

The progress demo (`C:\DEV\CutboltData\demo-progress-20261005`, ISSUES.md item 15) rendered 16 scenes through `job.start` strictly one after another, about 3 s each. Every job reported "completed after 3.0 s" whatever its length, but there was no 3-second timer:
- The worker drained one row at a time, and the demo client also waited for each job before submitting the next.
- In the first batch, 13 of the 15 scenes are 144 frames, and each took about 3 s of real work. The 96-frame and 192-frame scenes took 2.3 s and 3.8 s, and their captioned versions 2.5 s and 4.0-4.3 s.
- Every wait ended on a 250 ms grid (3.026-3.032 s for 12 of the 13 144-frame scenes, 3.285 s for the other), because `job.wait` polled the store every 250 ms. The supervisor also slept 200 ms between checks, and the command process held its exit for up to 250 ms.
- Each submission hashed FFmpeg and ffprobe (280 MB) inside the store's write transaction. For about 0.2 s, no other submission or progress write could proceed.

The changes:
- **A bounded pool per job root.** The worker runs up to `CUTBOLT_JOB_WORKERS` jobs at once, each on its own thread and store connection (`jobs/pool.rs`). The default is a quarter of the logical processors, 1 to 8. One 1080p scene render keeps about three cores busy (18.8 s of CPU in 6.3 s), so eight fill 32 threads.
  - Heavy jobs (exports, conversions, reviews, caption overlays, cache tasks and reference renders) already run multi-threaded FFmpeg or Rust compositing. Each holds half the pool, so at most two run at once. Speech jobs run one at a time.
  - Jobs start in submission order as room allows. A job waiting for room holds back the jobs behind it, so heavy jobs are never starved.
  - Jobs claim the paths they write: their output file or folder, or their cache database. A `media.prepare` without `output` claims its `<id>-prepared.mkv` names, computed by the function that names them. Overlapping claims run in submission order and are compared case-insensitively; independent jobs behind them still start.
  - Queued commands read saved projects as snapshots pinned at submission and never write a session.
- **No polling granularity.**
  - The worker sleeps on a named event, set by submissions, finished jobs and cancellations.
  - `job.wait` sleeps on an event that the worker sets when its job ends. Both keep a timeout as a safety net.
  - The supervisor wakes on each line from the command, and the command's progress reporter exits at once.
- **Cheaper submission.** Tools are hashed outside the write transaction, side by side, and once per process for each path, size and modification time.
- **Unchanged contracts.** `request_id` replay, output reservation, the 32-job limit, cancellation, the stall watchdog, the deadline and publication recovery all apply per job. Recovery reconciles every job a dead worker was running. Progress writes are best effort, so a store busy with other jobs never fails a job.
- **Agent guidance.** The MCP instructions and the `job.start` description now say to queue independent jobs before waiting on any. The description also drops the stale "a running one finishes".

Measured with release builds (`d3c9140` before) on the demo's 16 native 1080p scenes: 14 `-cap` scenes, `end-final` and `s5b-before`. They were submitted over MCP one after another and then waited for in order (`job.wait` with progress, as the demo client does), with outputs under `ws/remeasure/pool-*`. Other sessions loaded the machine throughout. "Busy" is the share of the 32 logical processors in use in the 3 s before each run; runs listed together ran back to back.

| Measure | Before | After |
| --- | ---: | ---: |
| 16 scene jobs queued together, all finished | 98.1-132.7 s in 4 runs, median 107.5 s | 21.5-27.4 s in 5 runs and 51.5 s in one under heavier load, median 26.4 s |
| Processors already busy before each run | 53-88 % | 71-100 % |
| `job.start`, mean of the 16 submissions | 0.24-0.40 s | 0.06-0.15 s |

Before and after runs alternated. Pools of 4, 8 and 16 took 30.8, 34.3 and 29.0 s (52-76 % busy): other work already saturated the processors, so the default stays at a quarter of them.

Per-job overhead, from a one-frame 64x36 scene with a cold worker each time (median of 8): `job.start` took 0.22 s before and 0.025 s after. The queued job took 1.24 s before, always on the 250 ms grid (1.22-1.25 s), against a 0.58 s synchronous render. After, it took 1.07 s against 0.61 s. A cold worker's first job still pays a process launch and one hash of both tools (about 0.1 s side by side).

Tests:
- `queue_recovery` adds a pool case with real processes. A pool of four runs two reference renders at once, and a job writing the same file in another letter case waits for the first even with room free, while a later independent job overtakes it. Killing the worker interrupts both running jobs; recovery requeues each, and all complete with exact pixels and samples. The waiting duplicate then fails with `OUTPUT_EXISTS`, leaving the first output unchanged.
- The 32-slot case, and the foundational job checks in `tests/agents.py`, pin `CUTBOLT_JOB_WORKERS=1`, because they check one worker's serial queue.
- Rust tests cover the pool size, weights and first-come room, path claims (case, folders, prepare names), speech exclusivity, request classes, and reconciling several running rows.

The "Asynchronous job control" acceptance text no longer says "one render per root". The new pool evidence is listed under E04's bounded concurrency. No scoring changed. Evidence stays stale until the next thorough run.

## 5 October 2026: timeline limiters, so normalizing reaches its target

On the progress demo (`C:\DEV\CutboltData\demo-progress-20261005`, ISSUES.md item 17), `audio.normalize` was asked for -14 LKFS and stopped at -20.95 LKFS with `limited_by: "peak_ceiling"`. The Qwen3-TTS narration peaks near -2 dBFS while measuring about -21 LKFS, and timeline tracks had no limiter or compressor. The mix-recipe compressor (`audio.render`) would have meant rendering, conforming and swapping every line and binding its transcripts again.

The changes:
- **Track and master limiters on placed-track timelines.** The `tracks.edit` operation `audio_dynamics` sets a limiter on an audio track or on the master mix: `ceiling_dbfs` -20..0, `lookahead_ms` 1..20 (default 5) and `release_ms` 10..2000 (default 150).
  - Snapshots store them as a track's `dynamics` and the arrangement's `master`, with schema, validation and session diffs.
  - Interchange export reports them as a blocking loss. Video tracks, locked tracks and sequence definitions refuse them.
- **An original limiter in integer arithmetic** (`dynamics.rs`, [AUDIO.md](AUDIO.md#timeline-limiters)).
  - It finds peaks at the samples and at 4x-interpolated points between them (a 16-tap Kaiser-windowed sinc), takes the smallest required gain over the lookahead, releases linearly and ramps down linearly over the lookahead.
  - No output sample passes the ceiling, and peaks between samples are held at it as well.
  - A sample's output depends only on a bounded neighbourhood (lookahead + release + 15 samples before, lookahead + 16 after). Every render, range, preview, chunk, export and meter therefore gives exactly the whole timeline's samples.
  - FFmpeg writes each group's unsaturated sum as exact 32-bit codes. The engine limits, adds and saturates them, and hands the render graph a PCM16 input.
  - Timelines without limiters render exactly as before, and a limiter that never engages changes no sample.
  - Receipts and meters report each limiter's `max_reduction_db`, `reduced_seconds` and `reduced_fraction`.
- **True peak.** Every stereo meter (`timeline.meters`, `audio.inspect`, `export.review`) now reports `true_peak_dbtp`, using the limiter's interpolation filter. On steady tones it agrees with FFmpeg's `ebur128` to that meter's 0.1 dB display; an abruptly starting 7 kHz tone reads 0.29 dB lower, because the filters ring differently. No certification is claimed.
- **`audio.normalize` proposes the limiter it needs.** When the peak ceiling would stop the gain, the proposal adds a master limiter at the ceiling and keeps raising the gain through it.
  - Each step is measured: up to six more passes, stepping by the measured loudness slope.
  - A true peak over the ceiling lowers the limiter's ceiling by the excess.
  - The gain stops at `max_limiting_db` of gain reduction (default 12).
  - `limiter: false` keeps the old behaviour. `measured` and `result` now include true peak, and `result.dynamics` gives the limiter's gain reduction.

On the demo, with a release build, on a copy of the saved session store. The demo's own store is unchanged (same SHA-256), and the outputs are in `ws\remeasure\timeline-limiter`:

| Final cut (revision 13) | Before | With the proposal applied |
| --- | ---: | ---: |
| Integrated loudness | -20.95 LKFS | -14.01 LKFS |
| Sample peak | -1.00 dBFS | -1.01 dBFS |
| True peak | -0.99 dBTP | -1.01 dBTP |
| Voice track / music track, each alone | -19.99 / -32.01 LKFS | -13.10 / -24.06 LKFS |
| Master limiter | none | ceiling -1.01 dBFS, 5 ms lookahead, 150 ms release |
| Gain reduction | none | at most 7.97 dB; active 7.76 s of 80.64 s (9.6 %) |

The proposal took 36.4 s and 5 measured passes, with other sessions running. It has three operations: the limiter, with its ceiling lowered 0.01 dB to keep the true peak under -1 dBTP, and `clip_audio` levels raised by 7.95 dB on 8 clips. The delivered H.264/AAC export (278 s on the loaded machine) measures -14.0 LUFS in FFmpeg's `ebur128`, but -0.8 dBTP: AAC encoding adds about 0.2 dB of overshoot. Normalizing with a -1.5 dBFS ceiling instead gives -14.03 LKFS on the timeline. Its audio-only AAC exports then read -14.1 LUFS, and -1.0 dBTP at 192 kb/s or -1.2 dBTP at 320 kb/s (`aac-check` in the same folder). Lossy deliveries that must stay under -1 dBTP should therefore normalize to a ceiling about 0.5 dB lower.

Verification:
- **New `tests/dynamics.py`.** An independent integer oracle of the documented design checks every sample of 13 renders (1,501,440 stereo sample frames):
  - master limiters, track limiters, and track and master limiters together;
  - three preview ranges, a meter range and a chunked 70-clip render;
  - inactive limiters, which change nothing.

  It also checks true peaks against its own filter arithmetic and FFmpeg's `ebur128`, the normalize proposal and its applied result, saved sessions and the schema, and 13 rejected requests.
- **Changed fixtures.** `audio_processing` now compares true peak with `ebur128`. `transitions` keeps its exact normalize oracle by passing `limiter: false`.

Quick runs of `dynamics`, `audio_processing`, `audio`, `tracks`, `transitions`, `track_edits`, `sequences` and `sessions` passed; `interchange` was skipped because no OTIO runtime is configured here. The 139 Rust tests, clippy and rustfmt pass.

No scoring changed; evidence stays stale until the next thorough run.

Follow-ups:
- A track compressor, the issue's optional part, is not implemented; the limiter alone reached the target here.
- Limiters inside nested sequences.
- Headroom that knows the delivery codec.
## 5 October 2026: scene compositing four to twelve times faster

A visual-effects stress test (`C:\DEV\CutboltData\vfx-stress-20261005`) rendered 10 s 1080p25 scenes. They covered:
- 1 to 64 full-frame layers, both static and animated;
- grades, selective grades, chroma keys and 8-effect chains;
- Ken Burns zooms and rotations, feathered masks and 40 caption cues;
- 60 fps, 120 s and transparent output.

Most of the time went into avoidable work:
- **Verification:** strict output verification decoded every frame on one ffprobe thread below 8 MP. A 10 s scene spent 27 s verifying after 6 s of rendering; a 120 s scene spent about 190 s of its 286 s.
- **FFV1 slices:** 1080p was encoded with four FFV1 slices, which caps both encoding and decoding at about four threads.
- **Per-pixel cost:** a full-frame layer cost about 33 ms per frame per core. Every channel did a 64-bit division by a run-time denominator, and every pixel did two scale divisions and closure calls.
- **Repeated work:**
  - Unchanging layers were composited again in every frame.
  - Effects with fixed settings ran per pixel per frame: a 1080p chroma key cost about 590 ms per frame, a selective grade about 320 ms.
- **Batching:** frames were composed in batches of at most 16 threads, each batch joined before being written.

The changes. Decoded frames and audio stay identical:
- **Verification and slices.** Strict verification decodes with 16 threads at every size. FFV1 writers use 16 slices for frames of 640 x 360 and larger (DEVELOPMENT_LOOP phase 3, item 2).
- **Static base.** The bottom layers that look the same in every frame (same source frame, tile frames and sampled values) are composited once per render. Each frame continues from that result.
- **Processed sources.** Layers above that base whose effects sample the same values throughout have their straight source images processed once per render, in parallel, within the decoded-pixel budget. Animated effects still run per frame.
- **Row kernel.** Unscaled, unrotated, unmasked normal-blend straight layers (and premultiplied layers without effects) blend whole rows in 32-bit arithmetic. (X + 32512) / 65025 equals the reference rounding because 65025 is odd.
- **Constant divisors.** The general blend divides by a constant per mode. Spatial blending shifts out its 2^48 factor and then divides 64-bit values by a constant.
- **Worker pool.** One worker per logical processor (at most 64) takes the next frame. Workers run at most two frames each, within about 256 MiB, ahead of an in-order writer.

Release builds of `d3c9140` (before) and this change, run back to back on the same machine while other sessions were working. "Compositing" is the engine's own CPU time. Every row's decoded video and audio hashes match.

| 10 s 1080p25 scene | Before | After | Compositing CPU |
| --- | ---: | ---: | ---: |
| 1 opaque layer | 35.1 s | 6.0 s | 11 s → 1.6 s |
| 64 static full-frame layers | 52.1 s | 4.2 s | 557 s → 1.7 s |
| 33 animated full-frame layers | 33.5 s | 7.6 s | 279 s → 78 s |
| Stage: 7 static layers, 12 moving sprites, 4 timed cards | 32.7 s | 6.9 s | 82 s → 6.5 s |
| 8 transparent layers | 25.3 s | 3.8 s | 145 s → 5.4 s |
| 8 selective grades on animated layers | 90.6 s | 7.7 s | 682 s → 25 s |
| One full-frame chroma key on a moving layer | 36.4 s | 4.3 s | 157 s → 3.7 s |
| Bilinear Ken Burns zoom of one full-frame layer | 39.1 s | 10.8 s | 47 s → 42 s |
| 9 animated layers with feathered moving masks | 38.9 s | 9.5 s | 101 s → 76 s |

Unit tests cover:
- the row kernel against the reference channel for every alpha, destination and a range of sources and opacities;
- cached and uncached composition producing identical frames (opaque and transparent, with graded, keyed, moving and fading layers);
- the ordered writer under uneven work, a frame error and a write error.

The scene, compositing, effect, spatial, temporal, geometry, graphics, caption, overlay and FFV1 fixtures are run with this change. These are speed improvements only and earn no capability points.

**Still slow or limited (open):**
- **Per-pixel cost:**
  - Spatial layers cost about 166 ms per full-frame 1080p frame.
  - Masked layers and animated per-pixel effects still take the general per-pixel path.
- **The work budget counts static layers in every frame.** 11 static full-frame layers for 120 s are rejected, although they now composite once.
- **Feature caps that bind at 1080p:**
  - shutter sampling: 1 s at 1080p is rejected;
  - 3D geometry: one plane for 1 s at 1080p is rejected;
  - expressions: 25 nodes over 120 s are rejected;
  - tracking and stabilization read sources at 512 px or less.
- **Encoding and verification** now take most of a scene's wall time: about 25 CPU-seconds each per 10 s of 1080p.
## 5 October 2026: HyperFrames comparison and agent adoption strategy

[HYPERFRAMES_STRATEGY.md](HYPERFRAMES_STRATEGY.md) compares Cutbolt with HyperFrames from public sources and recommends priorities for agent adoption. On Linux, MCP agents cannot run `job.start` (`UNSUPPORTED_PLATFORM`), so they cannot prepare media, compile scenes or export; the report makes cross-platform jobs and distribution the first priority. Documentation only: no code, criteria, evidence, weights, exclusions or denominators changed, and no points were awarded.

## 5 October 2026: fast overlay exports, stoppable queued commands, cached source checks

The progress demo (`C:\DEV\CutboltData\demo-progress-20261005`, ISSUES.md items 18-21) could not export its 80.64 s 1080p25 timeline, which has a full-length caption overlay and one picture-in-picture clip:
- The export wrote nothing in 15 minutes. FFmpeg held 6 GB and then sat at 0 % CPU.
- `job.cancel` could not stop it, no timeout fired, and progress read 0 of 0 frames throughout.
- The cause: overlays were composited inside the FFmpeg graph with per-pixel `geq` expressions on one filter thread, and the caption input was re-trimmed once per picture segment, which forced FFmpeg to buffer it.

The changes:
- **Overlays are composited by the engine.** FFmpeg decodes the opaque base picture and each shown overlay clip (cropped) to raw planar RGB. The base is cut only where the visible opaque content changes, and every source is read once, in order. The engine applies each clip's shrink, opacity, placement and the exact straight-alpha over in parallel row bands, and streams frames to the encoder while the decoders run (`track_composite.rs`).
  - The equation, rounding and visibility rules are unchanged. Unit tests compare against an independent reference for every alpha class, and the overlays fixture's zero-tolerance checks pass.
  - Overlay tracks inside nested sequences still composite in the graph.
- **Queued commands can be stopped.** A `job.start` command now runs in its own process inside a Windows job object (`cutbolt job-command`).
  - `job.cancel` stops a running command within seconds: its tools are killed and its partial files removed. Anything still alive 20 s later is terminated.
  - A watchdog stops a command whose processes together use less than 1 s of CPU in 180 s without progress (`JOB_STALLED`), or one that runs longer than 12 hours (`JOB_TIMEOUT`).
  - Streamed tools (frame decoders, encoders fed on stdin) also stop on cancellation now.
- **Progress.** Commands report their phase and frames to the queue. `export.run` reports `inspecting`, `rendering`, `verifying`, `encoding` and `verifying`, with `total_frames` set, so a slow export can be told from a hung one.
- **Cached source checks.**
  - A passed source inspection is remembered by the source's SHA-256 and size, the inspection's parameters, the ffprobe build and the engine build. Every command still hashes its sources, but identical bytes skip the frame-by-frame decode (about 23 s for an 80 s 1080p source).
  - With a workspace, entries persist in `.cutbolt/cache/inspections`. Renders, scene compiles and caption overlays record their verified outputs there, so a new asset is not decoded again when a timeline first reads it.
- **Leaner export verification.**
  - An export's lossless intermediate is checked from packets: the encoder decodes it in full anyway, and the delivered file is still decoded and verified frame by frame.
  - The decoded-video digest is hashed by the engine (`digest::raw_sha256`) instead of FFmpeg's hash muxer.
  - Encoders get time in proportion to the export's length.

Measured on the demo timeline with release builds (`ffc2ec9` before), on the same machine while other sessions were working. "Cold" means no cached inspections; "warm" means the sources were inspected before.

| Case | Before | After |
| --- | ---: | ---: |
| Whole 80.64 s H.264 export with both overlays | did not finish (about 2 h projected) | 216.8 s cold, 106.1 s warm |
| Whole export without overlays | 243-264 s in the demo, 335.1 s here | 113.9 s warm |
| 3.84 s range with the caption overlay | 338.2 s | 55.0 s cold, 9.0 s warm |
| 3.84 s range without overlays | 46.5 s | 8.7 s warm |
| `preview.frame` with both overlays | 32.0 s | 8.1 s cold |
| `preview.frame` without overlays | 1.9 s | 0.5 s |
| `preview.cuts`, 13 cuts | 58.7 s | 40.8 s cold, 10.1 s warm |

A queued overlay export reported its frames throughout: 2016 frames composited in 61 s, encoded in 37 s, and completed after 112.8 s. A `job.cancel` sent 12 s into another one stopped it 0.6 s later, with no output or partial files left.

`queue_recovery` now also checks:
- a queued export's relayed progress;
- cancelling a running export whose tool hangs;
- the stall watchdog failing a hung export.

Each case leaves no output and no leftover files. No scoring changed. The quick suite passed 54 fixtures, with 7 skipped for runtimes that are not configured here. Evidence stays stale until the next thorough run.

Follow-ups:
- `captions.render` and `media.transcribe` still report no frames.
- Overlays inside nested sequences still use the slow in-graph path.

## 5 October 2026: beats on arranged music

The demo's own music bed is exactly 125 BPM: a kick on beats 1 and 3, a snare on 2 and 4, hats on eighths, a sixteenth-note arpeggio, and two bars without drums before them. `audio.beats` read it as 62.82 BPM, half tempo with a 0.5 % period error. Its grid started 0.14 s early and drifted up to 0.24 s off, so beats missed the onsets they should have snapped to. There were three causes:
- The tempo came straight from the autocorrelation, which favours the slowest level that repeats: here, the kicks' half notes.
- The phase came from a whole-hop search at that inexact period, so the grid drifted across the file.
- 60 of the 388 onsets were not attacks: a kick's low tail beating against the 10 ms window made one-hop dips and recoveries.

The fixes:
- A rise now counts at most 3 dB more than the rise from two hops back.
- Beats are tracked by dynamic programming at the autocorrelation's period. The tracked beats on onsets fit the exact period, with a phase per run of steady tracking.
- The result lists the metrical levels in the tempo range that the onsets support. The one nearest 120 BPM is `tempo_bpm`, and the others are in `tempo_alternatives`; a slower level names the beat its accent falls on.
- `beats.on_onsets` counts the beats that landed on onsets.

The half/double caveat in the documentation now states the rule. The tempo is between 85 and 170 BPM whenever the music has a level there, so a 70 BPM ballad with steady eighths reads as 140, and fast music near 175 BPM reads at half.

On the demo file the result is now:
- 125 BPM, with a period of exactly 12/25 s;
- 168 beats, all on the true grid and 164 of them on onsets;
- the 62.5 BPM half-note level listed, starting on the kick;
- 328 onsets, all on eighths.

The audio-processing fixture now generates arranged music: that backbeat arrangement at 125 BPM, with intro and outro bars without drums, and four on the floor at 100 BPM after a 0.35 s lead-in. It checks exact beat times, frames, onsets and levels, a range, and a narrowed tempo range. The previous engine fails it at 62.5 BPM. Outside the fixture, a sweep of both arrangements from 72 to 174 BPM kept every beat within a hop of the reported level's true grid, and an hour of looped music took about 6 s in a debug build. No scoring changed.
## 5 October 2026: speech in few launches

Every speech window was its own isolated worker launch: WSL, Python and the models started again each time, about 20 s of each short narration line (ISSUES.md 4). The worker protocol is now `cutbolt-transcription-v2`. A launch takes up to 16 owned analysis files with their own text or recognition, loads each model at most once, and returns each item's result or error. Failures of shared setup, such as the runtime, device, models or memory gate, still fail the launch. The supervisor bounds the result at 16 MiB and removes its numbered analysis files. `transcribe::run_many` groups requests into launches of at most 16 items, a 64 KiB request and ten minutes of audio, and binds each result as before. A single request is a batch of one. `media.transcribe` sends every window of a file together and takes `paths`/`texts` for several files in one job. `export.review` sends its windows together too.

Measured on the demo narration: seven lines took 15 s aligned and 25 s recognized, against about 22 s each before. A two-window 136 s file took 37 s. The `transcription` fixture recognizes the English fixtures together with the per-file gates, aligns a script through `paths`/`texts`, and rejects five invalid forms. The supervisor guard's oversized output now exceeds the 16 MiB bound. No scoring changed.

## 5 October 2026: transcripts follow conversions

In the demo, every narration line was recognized twice: once as its WAV, and again as the MKV conformed from it (ISSUES.md 8). Transcripts bind to content, so they no longer matched. `media.conform` and `media.prepare` now take the source's `transcripts` and return them moved onto the output. `transcript::rebind` shifts words and acoustic evidence by the recipe's `source_in`, clips the analysed range, drops words outside it and makes the next revision under the original's fingerprint. Only forward, unit-speed recipes qualify, and the check runs before converting, so a refused request publishes nothing.

The MCP server instructions now mention WAV voice-overs and music in `media.prepare`, and the filler lift and windows.

The `transcripts` fixture conforms a two-second part of its source starting at 1 s. It checks the three moved words, their 1 s shift, the new binding and range, and that `timeline.outline` reads the words from the part. It also refuses a double-speed recipe and another file's document without publishing. A unit test covers rebinding and the out-of-range refusal. No scoring changed.

## 5 October 2026: windowed tightening and lifted fillers

The demo's finished timeline had a music bed and scenes cut on the bar line. `audio.tighten` proposed ripple-deleting 16.4 s across every track, music and picture included, and filler cuts would have done the same (ISSUES.md 25).
- Both proposals now take a `start`/`end` window.
- `transcript.fillers` takes `lift` with `track_ids`. Each filler is silenced on those tracks by an empty `overwrite`, and nothing moves.

The `transitions` fixture checks windowed and edge-clipped pause cuts and an empty window. The `transcripts` fixture checks the lift operation and renders it exactly: the picture is unchanged, and the audio is silent only over the filler. It also checks the required tracks and a window that excludes the filler. No scoring changed.

## 5 October 2026: fixes from the PixelForge progress demo

The narrated pixel-art demo (`C:\DEV\CutboltData\demo-progress-20261005`, ISSUES.md) recorded 25 problems. Four are being fixed in their own sessions: overlay export speed and cancellation, caption spacing and music labels, beat detection, and the scene caps. This batch fixes several others:
- **Capabilities.** The essentials no longer print "null fps" or the per-graph 64-clip limit as a timeline limit.
- **`timeline.check`.** It warns when transcripts were given but none matches an asset, and notes each unmatched one. Before, it reported "0 warnings" and silently skipped its word check.
- **`TEXT_OVERFLOW`.** The message names the line, its text, its measured width or baseline, and the box.
- **Type errors.** A type error says what was actually given when serde's wording would mislead. For example, a `graphics` list instead of an object read "invalid type: map, expected variant identifier".
- **Audio-only sources.** `media.inspect` proposes a silent-picture conform recipe for PCM16 WAV voice-overs and music, and `media.prepare` with a project runs it.
- **Faster `media.conform`.** Decoded content is hashed in Rust (`digest.rs`) instead of by FFmpeg's hash muxer (39 s for 80 s of 1080p). Output timing comes from packets instead of an `ffprobe -show_frames` decode (23 s). Audio-only sources get their black picture from FFmpeg's color source. The demo's 80.64 s music bed converts in 27 s instead of 74 s.

Fixtures: `transcripts` covers the unmatched-transcript findings, and `conform` covers WAV preparation and the proposed recipe, with each conversion identical to running its recipe through `media.conform`. Unit tests cover the overflow message, the type-error note, the audio recipe at 25 and 30000/1001 fps, and the zero-frame digests. No scoring changed.
## 5 October 2026: speech over music, caption spacing and known-text alignment

The 5 October demo found three speech problems (its issues 14, 23 and 16):
- **Caption spacing.** Recognized words kept the recognizer's leading space (`" tiny"`), and `captions.draft` joined them with another one. Every cue started with a space and had double spaces between words, and `timeline.outline` showed the same. Recognition now writes word text without surrounding whitespace, and `transcript.correct` trims every word of the revision it writes. Outline, captions, review, fillers and assembly read older documents' words trimmed, so those documents keep their fingerprints. `captions.draft` joins words with single spaces whatever the transcript holds.
- **Speech over music.** `export.review` with a runtime, and `media.transcribe` of the delivered cut, failed after about 30 s with `UNSUPPORTED_ALIGNMENT_TEXT`. The cause was not a `[Music]` label. A music bed leaves no quiet gap, so every recognition window ended at a fixed 12 s cut. One cut split "float" into "f" and a lone "-", and that punctuation-only token failed alignment. The fixes:
  - A window without a quiet gap now ends at the widest gap between the words recognized over the next 14 s (`word_gap`).
  - Bracketed annotations and music symbols are removed before alignment and reported as `non_speech` notes.
  - A punctuation token written against a word joins it.
  - A letter the acoustic vocabulary lacks aligns as its base letter.
  - Audio without speech gives an empty document instead of an error.
  - `export.review` checks the runtime configuration before decoding. If recognition fails after that, the picture, sound and timing sections are kept and the speech section reports the error.
- **Known text.** `transcript.transcribe` and `media.transcribe` accept `text`, such as a synthesized narration's script. Its words are aligned to up to 120 s of audio instead of recognized (profile `local-en-el-align-v1`, words without recognizer confidence).

On the demo's delivered cut, `media.transcribe` now returns 140 words, and every recognition window ends between words. `export.review` matches 136 of 138 expected words; the two differences are "PixelForge" and "Cutbolt" (demo issue 6). Aligning the scripts of two narration lines keeps "um," as its own word and "PixelForge" and "Cutbolt" as written.

Fixture coverage:
- `transcripts` adds recognizer-spaced words to its outline, caption, review and correction cases. A recognizer that fails after the configuration check leaves a complete review, and invalid `text` is rejected before any media work.
- `transcription` checks that words carry no whitespace, and aligns the English and Greek pilot passages within the recognition onset gates. It adds isolated words over a two-tone bed with no quiet gap: the old 12 s cuts would split four of them, and every window now ends between words, with all 54 words recognized. Pure checks cover annotation handling and word-gap cuts.
- The whole-file check that came with `media.transcribe` applied the 10% word-error gate to the six isolated Greek words. The recognizer hears "κύπος" for "κήπος" there, also with the previous engine, which is 17%. Gates skip this fixture when no speech runtime is configured, so the check had not run since it was added. It now uses the gates of direct recognition: every word found, and the error rate only for passages.

No scoring changed.
## 5 October 2026: two-minute scenes with 64 layers

The 5 October demo hit two scene limits. Scenes stopped at ten seconds, while its narration lines ran 7.8-11 s and the pilot brief plans 12-second scenes. Every story scene was therefore split into two shots, with loop phases and keyframes re-cut by hand across the split. A plain stage background took 7 of the 16 allowed layers, and `captions.scene` adds a layer per cue, so busy shots ran out. The ten-second cap dated from compositing into a raw-video scratch file; frames have since been streamed to the encoder.

Scenes now last up to 120 seconds at their frame rate (3,000 frames at 25 fps, 7,200 at 60 fps) and hold up to 64 layers:
- A compositing budget replaces the length cap as the bound on work. `scene.inspect` reports each scene's `work.composited_pixels`: every active layer's clipped destination, plus a tilemap's canvas, summed over frames. Scenes above 64 billion fail before any media is read, naming the layer with the largest share. The budget keeps the worst case near the former 600-frame, 16-layer, 8-megapixel limit.
- Text and shape layers keep only the bounding box of their visible pixels, and only that counts toward the 64-million decoded-pixel budget. Forty full-frame 1080p caption cues use 4.4 million instead of 83 million. Compositing a fully transparent straight-alpha pixel never changes the destination, so output is identical; layers with effects or spatial transforms, and 3D scenes, keep whole canvases.
- The decode that verifies every reference output frame now gets a timeout that grows with frames and pixels. A two-minute 60 fps output takes 85-100 s to decode, close to the former fixed 120 s.
- Each tile's `tile_selected_frames` is run-length encoded like the other per-frame arrays. Per-frame parameter records shrank from about 370 bytes to 64 by boxing the rarely used spatial mapping.
- Schema text no longer says scenes are 25 fps only.

Measured with the release build: a 120-second native 1080p stage of 18 layers built from the demo's art renders in 75-86 s at 156 MB engine peak. With 40 caption cues (58 layers) it takes 79 s and 189 MB, and at 60 fps 162 s and 170 MB. Receipts grow with movement (558 KB for that stage), so `SCENES.md` recommends `save_as` for long receipts.

Unit tests cover the limits at both rates, 64 and 65 layers, the work estimate and its rejection, run-length tile selections, record size, and trimmed graphics compositing exactly like whole canvases (blend modes, turns, crops, masks, transparent scenes, empty canvases). `tests/native_scenes.py` adds a 12-second scene of 24 layers (two minutes with `--long-form`, which the thorough run uses) with narration and 18 caption cues. It checks:
- every frame's count and the soundtrack exactly, and pixels against the oracle every second, on both sides of each caption boundary and at the last frame;
- the work estimate against an independent computation;
- that scratch holds only the output and PCM, with engine memory and time.
It also rejects 3,001 frames at 25 fps, 7,201 at 60 fps, 65 layers and an over-budget scene, and inspects a 64-layer, 3,000-frame scene. The captions fixture's layer-limit case now uses 64 cues. The evidence is stale until the next thorough run. No scoring changed.

## 5 October 2026: colour matching between cameras

Shots from two cameras rarely match, and grading applied only to scene layers, so an agent had no direct way to bring one camera's colour to another's. `color.match` samples frames of a reference and a target shot. It builds a per-channel 8-bit mapping, matching mean and spread or whole distributions, and writes it as a 256-entry `.cube`. It returns the `media.conform` recipe that bakes the table into a new target asset, with an identity normalization for encoded RGB assets.

The LUT fixture builds a target with per-channel gain, offset and gamma errors. It checks both methods:
- the table recomputed independently from the same sampled frames equals the written `.cube` byte for byte;
- the conformed asset equals that table applied to every target frame;
- with levels, the matched channel means land within one code of the reference's.

It also covers the rejections. The first version sampled mid-part times, and the last one fell past the final frame; default samples are now frame starts. No scoring changed.

## 5 October 2026: proposals piped by file

Proposals such as `audio.tighten` or `transcript.assemble` return `operations`, which an agent had to copy into `session.apply`. That spends output tokens on large batches and invites copying mistakes. Every command already accepted `save_as` in a workspace, but only document commands advertised it. Now the proposals and `job.wait` do too. A document reference's `select` can be a dotted path of fields and array indexes, such as `result.operations` inside a saved `job.wait` result. The MCP instructions tell agents to pass a saved proposal's `{"file", "select": "operations"}` to `session.apply`.

A documents unit test covers dotted and indexed paths and their errors. The agents fixture runs a workspace MCP session: a paper edit saved with `save_as` is applied by file reference, the saved session's clips equal the saved operations, and a `session.get` saved by file feeds `timeline.outline`.

To keep the workspace catalog within its 256 KiB budget, the shared `Time` description (repeated in 39 tools) and the `save_as` description were shortened. The full catalog is now 251 KB, and 258 KB with a workspace. No scoring changed.

## 5 October 2026: compact MCP catalog

The MCP catalog had grown to 83 tools and 255 KB of schemas, which a client loads into model context: about 60,000 tokens before any work. Most of that was repetition: every tool carries its own copy of shared definitions such as `Time`. `cutbolt mcp --tools core`, or `CUTBOLT_MCP_TOOLS=core`, now lists 31 everyday tools in full, plus `cutbolt_run`, which runs any other tool command by name with its usual arguments. That is 75 KB, 71% less, with every command still reachable. The full catalog remains the default.

A unit test checks that every core name is a real tool command and that the compact catalog stays under 96 KiB. The agents fixture covers:
- that the compact listing plus `cutbolt_run`'s commands equals the full catalog;
- that a routed call returns what the direct call does;
- that queued-only and unknown commands are refused;
- the environment-variable form and an invalid `--tools` value.

No scoring changed.

## 5 October 2026: static timeline check

Several kinds of mistake only showed up in a render, or not at all: a two-frame flash clip, unlinked sound placed a few frames off its picture, a missing file. The read-only `timeline.check` now reports them without rendering:
- errors: missing or changed media;
- warnings: black stretches, flash frames, unlinked picture and sound of one source out of sync (with which is late and by how much), and words cut by clip edges;
- notes: clips on disabled tracks, stretches with no audio, jump cuts within one source, and unused assets.

Findings come errors first, with a short text summary.

The transcripts fixture builds a project with one of each mistake and asserts the exact findings with their times, offsets and IDs. The clean paper edit reports only its deliberate jump cut. It also covers MCP and the argument rejection. No scoring changed.

## 5 October 2026: paper edits

Building a rough cut from transcripts meant converting word times to frame-aligned source ranges by hand for every selection. The read-only `transcript.assemble` takes word runs (transcript, first word, last word) and returns `clip.append` operations in order. Each covers its words plus optional padding, widened to whole frames so no word is clipped, with fresh clip IDs. The batch is checked to apply.

The transcripts fixture assembles three out-of-order runs with padding. The ranges are recomputed independently, and the render must equal the source frames and samples of those ranges in order. It also covers appending to an assembled project, which continues the IDs, and the rejections. A test variable that shadowed the fixture's source audio was renamed. No scoring changed.

## 5 October 2026: batch preparation

Bringing twenty camera files into a project took twenty `media.prepare` jobs, twenty waits and hand-built `media.add` operations. `media.prepare` now also takes `paths` and prepares them all in one job. Asset IDs come from the file names, made unique within the batch and against the project's existing assets. One file's failure is reported without stopping the others, and the result includes ready `media.add` operations.

The conform fixture batch-prepares four files: a duplicate name in a subfolder, an absolute path, and an unsupported audio-only file. Each converted output must be frame-identical to preparing that file alone. It also checks that the operations apply, that IDs avoid the project's assets on a second batch, and the argument rejections. No scoring changed.

## 5 October 2026: filler-word removal

Cutting the ums and uhs out of a talking-head edit took one hand-built ripple deletion per word. The read-only `transcript.fillers` now finds listed words (common English hesitations by default) wherever the timeline speaks them, using the shared transcript word projection. It proposes ripple deletions that merge consecutive fillers, keep optional padding out of the neighbouring words, and snap to the cut grid without entering them. It reuses the cut application from `audio.tighten`, now a shared helper, so each cut is checked on a working copy.

The transcripts fixture covers:
- a filler in the word-cut timeline, whose render must equal the original with exactly its frames deleted;
- a 29.97 fps sequential timeline, recomputed independently, with merged fillers, padding clamped at the neighbours, a custom word list and repeated split IDs;
- the rejections.

No scoring changed.

## 5 October 2026: scene stills

An agent designing a title, lower third or thumbnail could check its scene's structure with `scene.inspect`, but could not see it without compiling the whole movie. `scene.still` renders the one frame shown at a given time to a PNG at the scene's output size: RGB, or straight RGBA for a transparent scene. Over MCP it comes back as an inline image. It uses the same composition as `scene.render`. A thumbnail is a still of a one-frame scene.

The graphics fixture compares stills of the animated, masked, twice-enlarged scene with the independent expected frames at four times, one of them between frames. A transparent variant must equal its compiled movie's RGBA frames. The fixture also covers the MCP image, the range, overwrite and extension rejections, and leftover scratch files. No scoring changed.

## 5 October 2026: beats for cutting to music

An agent cutting a montage had no way to know where the beats of its music fell. The read-only `audio.beats` reports a music file's onsets, tempo and beat grid as exact file times, and optionally each beat's nearest frame. Onsets are sharp level rises on a 10 ms hop. The tempo comes from an amplitude-weighted onset-strength autocorrelation that tolerates periods between whole hops. The grid is aligned to the onsets and refined by least squares.

The first version read a 93 BPM pattern with accented downbeats and off-beat hi-hats at double tempo, and 128 BPM as 127.79. Weighting by amplitude, tolerant lags and the least-squares refinement fixed both. The audio-processing fixture checks against ground truth: synthetic drums at 120, 128 and 93 BPM. Every true beat must have a detected beat within one hop, with no extra beats, the tempo within 0.1 BPM, and exact frame snapping. It also covers a range, silence, validation and MCP. No scoring changed.

## 5 October 2026: whole-file speech recognition

Recognizing speech took one `transcript.transcribe` call per 120 s window, with `start` and `duration` worked out by hand. It also only read WAV files or 25 fps reference movies, so prepared 30 fps assets could not be transcribed. `media.transcribe`, queued with `job.start`, now extracts a file's audio losslessly and recognizes it in overlapping windows. It stitches the windows at word boundaries into documents that meet without overlapping, binds them to the source file, and saves them to one JSON file that outlines, captions, reviews and word cuts can use directly.

Verification is partial. Unit tests cover the window plan and the stitching, including a word straddling the overlap's middle. The transcripts fixture covers validation, the queued-only listing, and a recognition failure after extraction, which must leave no output. No speech runtime is installed on this machine, so the new runtime-fixture case is untested. That case transcribes each speech fixture whole and checks coverage, seams, binding, `transcript.inspect` and the reference word rate. No scoring changed.

## 5 October 2026: jump cuts from pauses in speech

Removing dead air from talking-head footage meant one ripple deletion per pause, each with hand-computed times and fresh IDs for every split clip and link. The read-only `audio.tighten` now proposes them all. It finds pauses in the voice track, or in a sequential timeline's whole program, with the same 10 ms detector as `audio.duck`. Each cut keeps some silence next to the speech, lies on a grid exact in frames and samples, and ripples every track so they stay in sync. Each cut is tried on a working copy first: refused cuts, for example inside a fade, are reported with the reason, so the returned batch always applies.

The transitions fixture adds a talking-head source with silences inside it. It recomputes the pauses, cuts and new IDs from the oracle's voice-only PCM. The tightened render must equal the original render with exactly the cut intervals deleted, on both a placed-track timeline (voice, linked picture and a music clip) and a sequential timeline. It also covers looser settings, a fade that refuses both cuts, and the rejections. No scoring changed.

## 5 October 2026: whole caption tracks as one overlay

Burned-in captions went through scenes, which hold at most ten seconds and 16 layers. A ten-minute video therefore needed about sixty caption scenes, each rendered, added and placed by hand. `captions.render`, queued with `job.start`, now renders a whole caption document as one transparent overlay asset for an `alpha_over` track. Internally it compiles consecutive transparent caption windows through the existing `captions.scene` path. Each window is as long as ten seconds and the 16-layer limit allow, in steps exact in samples and milliseconds. The windows are joined losslessly with exact lengths and checked before publication.

The captions fixture renders a 30-second, 22-cue track, a 3-second part and a 29.97 fps track. In the 30-second track, the first window shortens before its 16th cue, and one cue spans a window seam. Every frame is compared with the fixture's independent glyph rasterizer: each frame is empty or exactly the active cue's text. The audio must be silent, and the asset identity must be correct. Rejections leave no file behind. No scoring changed.

## 5 October 2026: captions drafted from transcripts

Captions for an edited timeline had to be written by hand, cue by cue, even when transcripts of every source existed. The read-only `captions.draft` takes the whole transcript words inside audible audio clips, at their timeline times, and groups them into cues. A new cue starts at a pause, after a sentence end, at a maximum duration, or when the line budget is full. Lines are balanced, and cue times are exact milliseconds, so the draft exports to SRT or WebVTT unchanged. Clip-edge words are left out and counted.

`export.review` and `captions.draft` now share one implementation of that word projection. Building this exposed an MCP trap: tool names map back to commands by turning underscores into dots, so a command name with an underscore cannot be called. A unit test now rejects such names.

The transcripts fixture recomputes every cue from the documented rules. It covers:
- a 29.97 fps sequential timeline with sentence ends, quotes, a pause, an overlong word and Greek text;
- tight and loose rule sets, a range, chosen tracks and a placed word-cut timeline;
- SRT export and re-import;
- the rejections.

No scoring changed.

## 5 October 2026: loudness normalization

Bringing a timeline to a delivery loudness took an agent several rounds of metering and editing gains by hand. The read-only `audio.normalize` now proposes `clip_audio` operations that scale every audio-track clip's level, and every gain-curve key, by one factor. The factor is the smallest of three: the one that reaches the target (default -14 LKFS), the one that keeps the sample peak under a ceiling (default -1 dBFS), and the one allowed by the clip gain range.

The first version predicted the outcome from one measurement, and the fixture caught the flaw. A mix that already clips reads 0 dBFS, so lowering it to a ceiling revealed a higher true peak. The engine now measures the mix at the proposed levels and refines the factor, up to three times, and reports the measured `result`.

`timeline.meters` now streams the rendered audio from disk, so its range limit rose from 600 s to 4 hours; reviews of delivered files use the same streaming meter.

The transitions fixture recomputes each proposal from meters of the oracle's independent mixes, following the same refinement. It covers:
- a quieter target;
- a peak-limited case on a clipping mix;
- a case limited by the clip gain range, with a disabled track;
- the rejections.

Each set of applied levels renders exactly, and `timeline.meters` on it equals the reported result. No scoring changed.

## 5 October 2026: reviewing a delivered cut

After an export, an agent could not easily check what it had made. The new `export.review` job reviews a rendered file into a new folder containing:
- a contact sheet and a small H.264 copy to watch;
- black runs;
- loudness over time, with silence and clipping;
- frame and sample counts against the project;
- the words the timeline should say, compared with the words heard in the file.

Heard words come from the local speech runtime, in overlapping windows, or from transcripts the caller supplies. The reply is a short text summary plus compact sections; `review.json` keeps the full detail.

Supporting changes:
- The loudness meters now stream, so reviews of long files do not hold the audio in memory.
- `job.wait` shows a finished review's sheet inline.
- A bug from the cut-review sheets is fixed: `preview.cuts`, `media.sheet` and `media.shots` left a hidden `.cutbolt-scene-*` folder, holding a second link to the sheet, beside each output. The scratch cleanup now removes it.

The transcripts fixture exports the word-cut timeline as H.264 and reviews it:
- expected words, cut words and differences are recomputed independently, including tolerance and muting;
- black runs match the timeline's video gaps exactly;
- integrated loudness is within 0.11 LU of FFmpeg's ebur128;
- peaks and silent and clipped runs are recomputed from the decoded PCM;
- the sheet is identical to `media.sheet`'s sheet of the same file;
- the same review runs as a queued job over MCP;
- rejections, including a recognition failure after decoding has started, leave no folder.

Speech recognition itself was not exercised, because no runtime is installed on this machine. No scoring changed.

## 5 October 2026: timeline outline

To read a cut, an agent had to scan the full project JSON or render previews. The new read-only `timeline.outline` returns a compact text reading instead. It lists, for each clip, its timeline and source spans, link, levels and transform. It also shows transitions and the stretches without picture or audio. Given transcripts of the sources, audio clips also show the words they contain, with words cut by a clip edge marked. This makes it cheap to check that a cut says what was intended. Over MCP the text is the tool's content.

The transcripts fixture recomputes every line independently from the project and the transcript documents:
- the word-cut timeline, with a transition, gain, a gain curve, a muted clip, picture-in-picture and a disabled, locked track;
- ranges and word limits;
- a 29.97 fps sequential timeline with adjacent transcripts and path matching;
- a child sequence;
- the rejections.

Tool listings now abbreviate the transcript document, as they do the project and scene schemas, which brings the catalog from about 262 KB back to 230 KB. `cutbolt_schema transcript` returns it in full. No scoring changed.

## 5 October 2026: gain automation and ducking on the timeline

Timeline audio clips had one constant gain plus linear fades, so lowering music under speech meant rendering a separate mix. Audio-track clips now take a `gain_curve` in the mix recipe's curve form, with up to 2,000 keys and any interpolation. Its key times are positions on the clip's source clock, which keeps it aligned through splits, trims and range renders.

The renderer computes each window's per-sample gains with the curve's own sampler and feeds them to the FFmpeg graph as a generated 16-bit stream. The existing single-rounding level expression reads that stream, so graph size does not grow with keys. The stream is written only when a render runs and removed afterwards.

The read-only `audio.duck` analyzes the voice track alone in 10 ms windows and proposes `clip_audio` operations. Each gives a music clip a curve that ramps down before speech, holds, and ramps back after.

The transitions fixture checks the curve and ducking against independent computations:
- A ramp-and-hold curve, its split, ranges starting inside it, and meters all match the independent PCM oracle exactly.
- Ducking speech regions and keys recomputed from the oracle's voice-only PCM equal the proposal, and the applied curves render exactly.

In a real-media run, ducking lowered the music bed by 12 dB during speech. Silence and clipping runs from `timeline.meters` now use reduced exact times like every other engine time. No scoring changed.

## 5 October 2026: one-step preparation of camera files

Getting a phone clip onto a timeline took three steps: inspect it, copy the proposed recipe, and queue a conversion. `media.prepare`, queued with `job.start`, now does this in one call. It returns a fitting ready file unchanged. Anything else it converts with the readiness recipe, at the target project's rate and size, or at the source's own rate. The readiness recipe now reads Matroska duration tags when streams carry no exact tick count.

In an end-to-end run, a 30 fps phone H.264 clip prepared for a 30 fps project kept all 240 frames, rendered at 30 fps and delivered H.264 at 30 fps. The conform fixture checks four things:
- A fitting ready file comes back unchanged.
- Prepared conversions at the source's own rate and at a project's rate are frame-identical to running their returned recipes through `media.conform`.
- An audio-only file and an HDR file are refused.
- The command is reachable only through jobs.

With this, the 30/60 fps path is complete: preparation, placed tracks, scenes and captions, and H.264 delivery all run at the native rate. Reading compressed video directly during render, without an FFV1 intermediate, remains future work. No scoring changed.

## 4 October 2026: scenes and captions at native frame rates

Scenes compiled to 25 fps only, so titles and caption windows could not be placed on the new 29.97 and 60 fps timelines. A scene now takes an optional `frame_rate`, one of the eight native rates, defaulting to 25. Durations, layer timing, strict holds, motion-blur sample times, soundtrack length, the encoder clock and output verification all use it. A scene may last up to ten seconds at its rate: 250 frames at 25 fps, 600 at 60. Caption windows sample cues on the base scene's clock.

The native timing fixture compiles a 29.97 fps scene and a transparent 60 fps scene whose strict one-frame holds alternate two images. Every frame matches exactly, both directly and when placed on a track timeline at the same rate, opaque or as an alpha overlay. The captions fixture samples a caption window on a 29.97 fps scene with the expected first and end frames.

Scene-layer tracking, stabilization and reframing still measure on their 25 fps clock. Existing 25 fps scenes serialize and render unchanged. No scoring changed.

## 4 October 2026: media conversion at the source's own frame rate

`media.conform` produced 25 fps assets only, so 30 and 60 fps footage lost or repeated frames even on a native-rate timeline. Recipes now take an optional `frame_rate`, one of the eight native rates, defaulting to 25 so existing recipes keep their fingerprints. `media.inspect` proposes the source's own rate when it is a timeline rate.

Frame selection now reads container timestamps at their own precision. Matroska rounds to whole milliseconds, so frame 1 of a 24 fps source is stored as 42 ms against an exact 41.67 ms. Strict "at or before" therefore repeated a frame and dropped the next. A frame within half a source tick after the output time now counts as at or before it. At 25 fps output times are whole milliseconds, so no 25 fps selection from a millisecond-based source changes.

The conform fixture now converts a 30000/1001 H.264 source, a 30 fps MOV and a 24 fps FFV1 source at their own rates. Every source frame is kept exactly once, and the output declares the native rate. The conform and remapping oracles apply the same selection rule, and all existing cases still match exactly. No scoring changed.

## 4 October 2026: placed tracks and H.264 at native frame rates

Placed tracks rendered at 25 fps only, and H.264 delivery required a 25 fps timeline. A 30 or 60 fps YouTube edit therefore had to be resampled, which made it judder. Track timelines, their previews, overlays, transitions and chunked renders now run on any of the eight native clocks. 25 fps renders keep their exact previous arguments.

H.264 delivery follows the timeline rate:
- a two-second GOP at the rounded rate;
- an MP4 timescale with a whole number of ticks per frame;
- the lowest H.264 level that carries the frame size and rate, 4.0 or 4.2, and 3.1 or 3.2 for baseline. Existing 25 fps outputs keep their level.

The native timing fixture now promotes 29.97 and 60 fps sequential timelines to tracks. Frames, samples and container timestamps match exactly. It also checks an upper track covering a gap, a native-rate dissolve against its integer equation, a preview frame inside it, and an H.264 export at the native rate.

Camera groups and proxies still require 25 fps and reject other rates explicitly. Scenes, captions and media conversion still produce 25 fps assets. The next steps are to let conversion keep a source's own rate and to render scenes at the timeline rate. No scoring changed.

## 4 October 2026: reviewing cuts, footage and loudness over time

An agent can only see stills and numbers, so it had no practical way to check an edit or log footage. This adds four read-only views:

- **`preview.cuts`** pages through every cut, 16 at a time, as a sheet of the frames on either side. The result says which clips and source times sit on each side, and which edit points are continuous splits rather than visible cuts.
- **`media.sheet`** shows frames from any decodable source file, before it is added to a project.
- **`media.shots`** finds shot boundaries with a frame-difference test that ignores motion and single-frame flashes. It can add a sheet with one frame per shot.
- **`timeline.meters` with `curve`** gives per-second short-term and momentary loudness, plus silent and clipped runs with exact sample times.

The new sheets return inline images over MCP. Frame previews also stop rejecting projects with more than 64 clips, because a preview reads only the frames it shows. This finishes the long-timeline change.

The tracks fixture checks each view:

- The cut table and paging on the 1,000-clip timeline, and pixel identity with the equivalent contact sheet.
- A continuous split.
- Source-sheet cells equal to the source frames.
- Three shots, with a flash ignored, in an FFmpeg test-pattern clip.
- Loudness curves within 0.11 dB of an independent K-weighted meter of the oracle PCM, with exact silence and clipping runs.

With 73 tools, the catalog budget unit test rises from 240 to 256 KiB. The new tools add about 11 KB, and the largest existing listings, `transcript.plan` and `captions.scene`, are the place to trim next. No scoring changed.

## 4 October 2026: long timelines render in exact chunks

One FFmpeg graph held at most 64 clips. A real-length edit with jump cuts and b-roll therefore failed to render at all, and track previews of any window failed once the whole arrangement passed 64 clips. Renders, range renders, previews, exports and meters now count only the clips a window reads. A window with more clips is planned as consecutive chunks of at most 64 clips. Each chunk renders through the ordinary path and they are joined by stream copy.

Chunk lengths are whole frames, samples and milliseconds, and the join is told each chunk's exact length. Without that, a container that rounds its duration up by a millisecond shifted every later frame. The joined output passes the same full decode verification as before.

The tracks fixture now renders a 1,000-clip timeline as 16 chunks, and it matches the independent oracle exactly. Before this change, the fixture asserted that this timeline was rejected. The native timing fixture renders 150-item sequential timelines with gaps at 30000/1001 and 24000/1001 as chunks. Frames, samples and every container timestamp match the exact clock, and the audio-only export matches too. No scoring changed.

## 4 October 2026: picture-in-picture overlay transforms

Overlay tracks could only cover the whole frame, so an inset camera or a corner b-roll had to be pre-rendered at its final size. Clips on `alpha_over` tracks now take an optional `transform`: a source `crop`, an integer `divisor` (1-8), an `opacity`, and a canvas `position` that may hang off the edge. The new `clip_transform` track edit sets it. The divisor shrinks each block to the floor of its mean, and opacity rounds to nearest. Shrinking is limited to opaque sources, because an exact alpha-weighted mean is not available in the pinned filters; this is rejected explicitly.

The steps map to FFmpeg's `crop`, `pixelize` average with neighbor decimation, `lutrgb` and `pad` filters. These were checked exact against independent integer arithmetic for divisors 2, 3, 4, 5 and 8 before use. The overlays fixture now builds a picture-in-picture timeline:

- a shrunk, cropped camera inset;
- a half-transparent inset hanging off the bottom-left edge;
- a cropped, faded and moved alpha title;
- a clip moved fully off the canvas.

Its independent numpy oracle matched all 150 rendered frames, three previews and a 20-frame range export exactly. The rejections are covered too. Existing projects serialize unchanged. No scoring changed.

## 4 October 2026: timeline loudness meters

Clip gain made levels editable, but an agent had no way to measure a timeline's loudness short of exporting it and probing the result. The read-only `timeline.meters` command (`cutbolt_timeline_meters`) renders a range's audio exactly as an audio-only export would. It reports sample peak, RMS and BS.1770 integrated loudness for the mix and for each enabled audio track played alone. A range is limited to 600 seconds.

The transitions fixture writes its oracle PCM to a WAV and meters it through an `audio.inspect` mix recipe. The meters of the leveled timeline, and of a sub-range, matched those values exactly. No scoring changed.

## 4 October 2026: run-length scene timing reports

Scene inspection and render receipts listed every layer's selected source frame and sampled parameters once per output frame. A ten-second title with several static layers cost tens of kilobytes of agent context to validate. Both arrays are now run-length encoded in frame order as `{count, value}` runs. The trial's four-second title card inspection dropped from 10,088 to 4,348 bytes, and a static layer is now one run however long the scene is. The scene fixtures expand the runs and keep their exact per-frame checks. No scoring changed.

## 4 October 2026: concurrent MCP tool calls and wait progress

The stdio server answered one request at a time, so a two-minute `job.wait` blocked every other tool call from the same agent. Tool calls now run on worker threads, up to eight at once, and responses are paired with requests by ID. Every accepted call is still answered when input ends. A `job.wait` sent with a progress token reports the job's phase once a second through `notifications/progress`.

A wire-level check in the agents fixture waits on a render job with a token while it sends a second call. The second call is answered first, and the progress values increase. No scoring changed.

## 4 October 2026: vertical text alignment and caption legibility

Text graphics always placed the first baseline at the box top plus the font size. Agents had to count wrapped lines themselves to center a title, and short caption cues sat at the top of their box instead of the bottom line. Text graphics and caption layouts now accept `valign`: `top` (the default, unchanged), `middle` or `bottom`. Each line takes a `line_height` slot. Bottom alignment leaves `line_height - size` below the last baseline for descenders. Overflow rejection also catches lines pushed above the box.

The captions trial also had no way to keep text readable over busy video. Text graphics and caption layouts now take an optional `background` (padded per-line boxes, drawn once where they overlap) and `outline` (the text's alpha dilated by a disc of radius 1-8). Both are composited under the unchanged fill.

The graphics fixture's independent oracle covers middle and bottom alignment, the new overflow rejection, and a decorated wrapped text with an empty line. That text matches with zero tolerance. All new fields are omitted at their defaults, so existing scenes keep their fingerprints. No scoring changed.

## 4 October 2026: clip gain and fades on audio tracks

Timeline audio tracks summed every clip at unity. In the trials, lowering a music bed or fading it out meant rendering a separate mix recipe and importing the result. Audio-track clips now carry optional `gain_milli`, `fade_in` and `fade_out`, set with the new `clip_audio` track edit or given at `place`. They share the mix recipe's linear semantics, with one rounding per sample before transitions and track summation. Fades are limited to 60 seconds and may not overlap, so the per-sample arithmetic stays exact.

Edits preserve the audible result:

- Fades follow edges through trims.
- Splits and interval edits keep only the fades at shared edges, and reject cuts inside a fade.
- Range previews and exports carry the original clip's envelope.
- A transition edge rejects a fade.
- Session diffs list a clip's levels.

The transitions fixture's independent PCM oracle now covers gain with fades next to a transition, a split that renders identically, ranges starting inside a fade, and the rejections. Defaults are omitted from snapshots, so existing projects and render graphs are unchanged. No scoring changed.

## 4 October 2026: media.inspect says what to do next

In the trials, `media.inspect` returned raw ffprobe output. Agents had to work out for themselves whether a file could be placed, compute its duration, and write a conform recipe. The result now also carries a `timeline` decision:

- A source that meets the renderer's profile is checked with the renderer's own packet-timed source inspection. The result reports the exact frame rate, frames and rational duration, plus an asset ready for `media.add`.
- Any other video gets its reasons and a whole-source `media.conform` recipe derived from its stream tags. For the trial's phone clip, that recipe passed `media.conform.inspect` unchanged.
- Stills, HDR sources and sources tagged with non-BT.709 color get a reason that points to the right command, and no recipe.

No scoring changed.

## 4 October 2026: declared project transfer

Every H.264 or PNG export and every scopes request had to repeat `input_transfer`, and agents in the trials guessed at it. A project can now declare the transfer of its encoded RGB values once, with the `project.transfer` operation. The declaration is a new optional `transfer` field, omitted when unset, so existing snapshots and fingerprints are unchanged.

`export.inspect`, `export.run` and `scopes.inspect` use the declaration when `input_transfer` is omitted. They reject a request value that contradicts it, and report the transfer they used. Session receipts show a declaration change. When neither is given, the error names the operation and explains the choice. Interchange export reports the declaration as a non-critical loss. The delivery and scopes fixtures cover the declared default and the contradiction. No scoring changed.

## 4 October 2026: listing workspace files

The MCP-only trials had no way to see which media existed, so every one of them fell back to a shell to list the folder. The new read-only `files.list` command (`cutbolt_files_list`) lists files and folders under `input_root`, which is the workspace in workspace mode. It returns sorted relative paths with sizes, can recurse and filter by extension, caps the entry count while reporting the total, and skips engine state. No scoring changed.

## 4 October 2026: transparent scenes for overlays

In the captions trial, burning captions into video meant rebuilding the clip as a scene of 250 PNG frames. That workaround hit the decoded-pixel limit at 640x360 and could not reach HD. A scene can now set `"transparent": true` and compile to a straight-alpha FFV1 `bgra` asset, which an `alpha_over` track composites over any video.

The compositor runs twice per frame: a color pass over black and a white matte pass, with the same weights. Straight color is derived from those two passes, and opaque or fully transparent pixels are exact.

An end-to-end check compiled the trial's title card as a transparent overlay through `job.start` and placed it over a clip. In the previewed frame, every pixel outside the title's text and logo area matched the underlying video exactly. Multiply and screen blending and 3D geometry are rejected for transparent output. Existing scenes serialize unchanged. No scoring changed.

## 4 October 2026: document files in a workspace

In the captions trial, an agent copied about 330 KB of scene and caption JSON from one call's result into the next call's arguments. In a workspace, any object argument can now be `{"file": "name.json", "select": "field"}`, read from a workspace file. `save_as` writes a call's whole result to a new `.json` file and returns a short summary. An inspected title scene went from a 10 KB response to 330 bytes and was compiled through `job.start` directly from its file. Existing files are never overwritten, documents are limited to 16 MiB, and a schema test keeps real request objects from looking like file references. No scoring changed.

## 4 October 2026: long-running commands as background jobs over MCP

In all three MCP-only trials the agents had to fall back to CLI-only commands. The blockers were H.264 delivery, media conversion and scene compilation.

`job.start` now queues `export.run`, `media.conform`, `scene.render`, `audio.render`, `audio.repair.render`, `hdr.conform`, `image.sequence.compile`, `proxy.generate`, `preview.range`, `cache.run` and `transcript.transcribe` in the existing background queue. That includes request-ID replay, output reservation and status. Arguments are prepared and validated at submission like a direct call. `job.wait` waits up to two minutes for a result instead of polling.

A queued job can be cancelled; a running one finishes, and an interrupted run is reported, not retried. The server instructions now describe the cut, graphics and caption workflows.

Two smaller fixes:
- Sequential-clip alignment errors name the clip and field.
- A command that can't be queued is refused before its arguments are checked.

A workspace end-to-end run exported H.264 from a saved-project reference and conformed a phone clip from a path-only identity, both over MCP. The catalog has 68 tools, about 230 KB. No baseline, criteria, evidence, weights, exclusions or denominators changed.
## 4 October 2026: serialized shipping

Concurrent sessions kept racing at the push: each gate passed, but another session's push landed during it, so the push was rejected. `tools/ship.py` now takes a lock in the shared state. Inside the lock it fetches, rebases onto the target branch, builds, gates and pushes, so every push is gated on exactly the commit it publishes. A waiting ship waits for at most one gate. Background verification starts after the lock is released.

## 4 October 2026: background runs give way to newer commits

Successive ships had left several background runs verifying overlapping fixtures for successive commits. Each background run now registers its commit and fixtures in the shared state. Before starting a fixture, it skips any fixture that a newer background run of a descendant commit will also verify; only the newest result matters. Skipped fixtures are listed as superseded and are neither passes nor failures.

## 4 October 2026: one retry for the real-time capture outside thorough runs

Background runs share the machine, and the recording fixture's real-time capture is correctly rejected when a packet is delayed by load: a 90 ms gap in one background run. Outside `--thorough`, that one fixture may now retry once, and its record notes the earlier failure. The thorough run still captures once, in its quiet phase.

## 4 October 2026: gate deadline and background yielding

Shipping while background verification ran showed that duration predictions fail under contention: one gate took six minutes.

- The gate's budget is now a hard deadline (85 s of fixtures by default). Fixtures still running at the deadline are stopped with their process trees and deferred; fixtures not yet started are deferred too.
- Timing history is kept per kind of run, so gate predictions come from earlier gates.
- A running gate leaves a marker in the shared state, and background verification starts no new fixtures while a live gate exists.
- Background runs default to four lanes and the gate to eight. Process creation saturates near eight concurrent fixtures on this machine, so more lanes only slow every fixture.

On a heavily loaded machine (two background runs) a broad gate finished in 125 s, reused 25 unchanged passes, and deferred the rest.

## 4 October 2026: background verification fixes

The first background runs exposed two harness problems, both now fixed:

- **Console windows.** The background verifier was started without a console, so every console program it launched opened its own window. Three fixtures were ended by console-close events. It now runs with one hidden console shared by all its children, in its own process group.
- **Missing build artifacts.** Fixtures that compile helpers against the library (`transcription`) or build examples (`recording`) expected `target/debug` in the worktree. Background runs now build into a shared, incremental directory in the common git directory, and `tests/engine.py` exposes it as `BUILD`, following `CARGO_TARGET_DIR`.

## 4 October 2026: agent usability fixes from MCP-only trials

Three fresh agents worked through an edit, a title card and a music-plus-captions job using only the MCP view. All three finished only by falling back to CLI-only commands, and 60 to 90% of their response bytes went to schema and capability lookups. This batch addresses most of what they hit:

- **Discovery:**
  - Large schemas come back as an outline, with `select` for one variant or definition; `scene.render`'s lookup drops from 72 KB to under 1 KB.
  - `capabilities` is a 3 KB summary with sections, down from 26 KB.
  - Workspace listings no longer claim that paths must be absolute.
  - The uninformative per-tool output schema is gone, saving about 18 KB of the catalog.
- **Inputs:**
  - Exact time literals: `2.5`, `"5/2"` or `3`.
  - File identities given as a path alone are hashed on request, and `media.inspect` returns identities.
  - `session.create` accepts dimensions directly.
- **Outputs:**
  - Previews return an inline downscaled image, and contact sheets are available over MCP.
  - Receipts summarize long ripples: one trim in a 500-clip timeline drops from 165 KB to 3.9 KB.
  - `scene.render` assets carry their identity.
- **Errors:**
  - Type errors name their field.
  - Missing references list the available IDs, and range errors state exact times.
  - Content mismatches give the file, its expected and actual values, and a remedy.

The catalog has 66 tools, 225 KB, inside its 240 KiB budget. No baseline, criteria, evidence, weights, exclusions or denominators changed. The recorded fingerprints are stale until the next thorough run.

## 4 October 2026: one packet listing per source inspection

Phase 1a of the [development-loop plan](DEVELOPMENT_LOOP.md). Reference-source inspection used three `ffprobe` runs per source: stream metadata, every decoded video frame, and every decoded audio frame. It now uses one packet listing, which decodes nothing. That listing returns metadata identical to a plain probe, FFV1 video packet timing, and exact PCM16 sample counts from packet sizes. Only strict inspection adds a second run, which decodes the video frames; validation still happens before any decoding, so unsupported media is rejected as before. Alpha overlays reuse the same metadata instead of probing again.

On the `tracks` fixture, engine tool launches fell from 454 to 345 (-24%), with no behaviour change. The impact map selected 59 of 61 fixtures for this core change, so the gate ran what fit in its budget and deferred the rest to background verification.

## 4 October 2026: two-minute push gate and background verification

A change can now be shipped in about two minutes while the full set of affected fixtures is still verified.

- **Impact map.** `tools/impact.py build` runs every fixture against a coverage-instrumented engine (in its own `target/coverage` directory) and records which Rust functions each fixture executes. Instrumented builds use `--cfg cutbolt_coverage`, which makes the engine flush coverage before `process::exit`; on Windows that call otherwise skips the profiler's exit hook, so most invocations recorded nothing. Normal builds are unchanged.
- **Gate.** `tools/verify.py --gate` maps the diff since the map's commit to fixtures:
  - changed lines inside recorded functions select the fixtures that executed them;
  - other changes in a Rust file select every fixture that executed code in that file;
  - test helpers select the fixtures that import them, and build files select everything.

  Passes with unchanged inputs are reused. The rest run shortest first within a 100-second budget, beside formatting, lint and Rust tests, and whatever does not fit is deferred.
- **Ship.** `tools/ship.py` gates the committed HEAD and pushes it, `--to main` included. It then verifies the deferred fixtures in a detached background worktree of the pushed commit, with its own engine copy at below-normal priority, so it never locks a checkout or blocks another session.
- **Shared state.** Run records, timing history and the map are kept in the repository's common git directory and shared by all worktrees. `tools/verify.py --status` lists recent runs, and the next gate warns about any fixture that failed and has not passed since.

No acceptance criteria or evidence changed; the recorded source fingerprints stay stale until the next thorough run.

## 4 October 2026: quick verification by default

An audit of the edit/test/verify loop is recorded in [DEVELOPMENT_LOOP.md](DEVELOPMENT_LOOP.md), with measurements and a phased plan. Its first phase is implemented here.

- **Quick by default.** `tools/verify.py` now runs Rust lint/tests and every correctness fixture concurrently, in each long-form fixture's short mode, with a 30-second capture. Wall-clock budgets are recorded rather than enforced, and nothing is written to the evidence. A complete quick run took 16.4 minutes for all 61 fixtures with every external runtime configured.
- **`--thorough` is the evidence run,** unchanged from the previous verifier: every budget enforced, long-form cases complete, budget-gated fixtures on a quiet machine, progress regenerated.
- **Targeted runs:**
  - `--only` runs named fixtures without the Rust prelude;
  - `--last-failed` reruns failures;
  - `--fail-fast` stops starting fixtures after the first failure;
  - `--strict` turns skipped external runtimes into errors.
- **Preflight.** External runtimes and tools (`ffmpeg`, `ffprobe`, `cargo`, `pwsh`) are checked before any work; the thorough run requires all of them.
- **Copied engine.** Fixtures run a private copy of the engine through `CUTBOLT_EXE` (`tests/engine.py`), so `target/debug` can be rebuilt while verification runs. Per-machine stage times and failures go to the ignored `verification/last-run.json`.
- **Budget helper.** All 19 wall-clock budgets in 15 fixtures go through `tests/budgets.py`. It enforces them by default, and only the quick check records them instead. Memory and correctness assertions are unchanged.

No acceptance criteria, budgets, evidence, weights, exclusions or denominators changed. The core and combined trackers remain 100/100 and 108/108. The recorded source fingerprints stay stale until the next thorough run.

## 4 October 2026: workspaces and saved project references

Every command that reads a project now also accepts `{"project_id", "revision"}`. That covers 27 fields, including the project nested in render.start and in cache tasks. The engine loads the saved revision itself, so agents no longer copy whole snapshots back into requests. An optional workspace, set with `--workspace DIR` or `CUTBOLT_WORKSPACE`:
- supplies omitted roots, with engine state under `.cutbolt/`;
- resolves relative paths;
- confines explicit roots;
- reports engine-produced paths relative to itself, without the Windows `\\?\` prefix.

Without a workspace, existing requests and results are unchanged. Request fingerprints hash the loaded snapshot, so stored receipts keep matching. New unit tests cover:
- defaults, containment and `..` rejection;
- reference loading and its errors;
- relative reporting;
- an MCP server answering without any roots.

A schema test fails if a root or project input appears where these passes do not look. The 65-tool catalog is 236,434 bytes, or 239,292 with a workspace. A full reference render ran end to end with relative paths and no roots. No baseline, criteria, evidence, weights, exclusions or denominators changed.

## 4 October 2026: native-resolution scenes, overlay tracks, large imports and agent ergonomics

These changes fix findings from two external capability demonstrations, a pixel-art reel and a narrated 1080p video. No acceptance criteria, weights, exclusions or denominators changed, and no points were awarded. The core and combined trackers remain 100/100 and 108/108; the new checks are additional regression evidence.

- **Scenes** render natively up to 4096 pixels per axis (eight million output pixels). Output scale 1 skips scaling, text reaches 512 px, and `tilemap` layers assemble canvases from up to 256 independently timed tiles in 4,096 cells. Frames are composited in parallel batches limited to each layer's footprint and streamed to the encoder, and `capabilities.scenes.limits` reports the bounds. Glyph rows were drawn one pixel low when rasterizer bounds fell just below a whole pixel; placement now follows the rasterizer's own offset.
- **Tracks:** `"composite": "alpha_over"` video tracks composite straight-alpha FFV1 sources over the opaque base with exact integer rounding. Previews, scopes, range exports and queued renders include them.
- **Media conversion** accepts 16 GiB, 108,000-frame, one-hour sources and 45,000-frame (30-minute) outputs. CPU forward and freeze mappings stream only the needed frames. Reverse, non-monotonic and hardware-decoded mappings use a bounded 4 GiB window, and audio decodes only its mapped window.
- **Audio-only exports** no longer decode, composite or encode pictures; source video timing comes from FFV1 packets.
- **Agent interface:**
  - `session.receipt` returns a committed request's stored receipt; MCP now has 64 tools, and the stale count of 61 in the docs is corrected.
  - Unaligned-time and scene errors name the field path and value, and SRT rejections name the cue.
  - Scopes on native tracks were already supported; the documentation now says so.
- **Verification** now schedules fixtures in a memory-aware parallel pool beside the real-time recording capture. Budget-gated fixtures run one at a time, with the long-form 4K render in its own lane, and every failure is reported. The 4K check hashes its 45,000 frames in eight parallel segments, with each frame's absolute index still asserted. Stage times are recorded under `verification_timing`.

New fixtures: `native_scenes` (12 checks, including exact native 1080p spatial rotation and tilemaps), `overlays` (7), `large_imports` (8) and `agent_ergonomics` (6). A full parallel verification of the combined tree, including the separately recorded schema change, took 45.5 minutes against 6,164 s for the previous serial run. 60 of 61 stages passed. The 15-minute sustained capture was rejected once for a 10 ms capture discontinuity and passed in an earlier run of the same capture code; it is a timing-sensitive real-time fixture, not a regression. Evidence and progress trackers were therefore not regenerated, and the recorded source fingerprints stay stale until the next thorough run. The speech fixtures needed PowerShell 7.6.5, which had to be reinstalled. Documentation records PixelForge 0.7.0 as a later observation and the Qwen CustomVoice checkpoint, now fetched and verified by `tools/download_qwen.py --repository`.

## 4 October 2026: right-sized agent schemas

Each MCP tool's `inputSchema` used to embed all 214 request type definitions. As a result, `tools/list` returned 5,417,140 bytes of compact JSON (roughly 1.4 million tokens) for 64 tools. Listings now carry only the definitions each tool uses, and five large shared types become short stubs: project, operation, scene, template and audio routing. A stub names the new read-only `schema` command, which returns the complete schema of any command or type, including CLI-only commands. The `operation` stub keeps every valid `op` tag.

Every request field, shared type and tagged variant now has a description taken from its Rust doc comment. Previously only 6 of 524 type properties had one. The 65-tool `tools/list` result is now 222,225 bytes, and the largest listing is 11,800 bytes. Unit tests fail when:
- a schema node lacks a description;
- a listing has an unresolved or deferred reference;
- a listing exceeds 16 KiB;
- the catalog exceeds 240 KiB.

The MCP fixtures' tool-count assertions move from 64 to 65. No baseline, criteria, evidence, weights, exclusions or denominators changed. The recorded source fingerprints are stale until the next full verification.

## 4 October 2026: drafted 1.0 roadmap

The user defined 1.0 as features and quality high enough that agents prefer Cutbolt over any other available video software: the fastest and most efficient option, with the best output quality. Windows and Linux are the 1.0 platforms; macOS follows 1.0. No headline demonstration is fixed in advance.

The [draft roadmap](ROADMAP_1_0.md) turns this into:
- five release gates;
- a growing comparative benchmark, which replaces a fixed demonstration;
- phases 0.5–0.9;
- interface planning for the sister Inkbolt engine;
- a proposed `cutbolt-local-v2` baseline of 152 checkpoints.

None of it is adopted yet. No baseline, criteria, evidence, weights, exclusions or denominators changed. The core and combined trackers remain 100/100 and 108/108.

## 4 October 2026: verified 108/108 implementation completion

The complete verifier passes **466 unique checks**, reaching **100/100 core, 8/8 supplemental and 108/108 total (100.0%)**. Both original checkpoints now pass for X01 3D planes/cameras/lighting, X02 exact shutter sampling, X03 typed property expressions/links and X04 optional local annotated segmentation. The supplemental fixtures add 28 acceptance checks and one exact-arithmetic Rust test to the 437-check core milestone. No criterion, weight, exclusion, performance gate or denominator was relaxed. Agent foundations remain separate at 10/10.

The full run took **6,164.391 seconds** with unchanged source and capability fingerprints. The 30-minute 4K fixture matched all 45,000 decoded frames and 86,400,000 stereo sample frames, with exact timestamps and preserved sources. Native rendering took 1,190.813 seconds with a sampled process-tree peak of 2,347,204,608 bytes, inside the 2,700-second/4-GiB gates. Sustained native recording captured all 43,200,000 stereo sample frames over 900 seconds, with zero reported QPC/sample-clock deviation. All earlier media, timeline, audio, color, graphics, export, persistence, interchange, hardware, failure and recovery groups passed too.

The final source, executable and generated reports are preserved in an external immutable checkpoint. Documentation now marks the supplemental profiles verified while retaining their bounds: 3D planes and declared encoded-color lights; bounded encoded-RGB shutter sampling; pure typed position/opacity expressions; and annotated binary masks with an optional external CPU worker. Natural-footage matting, automatic segmentation tracking, arbitrary meshes/shadows and general scripting are not implied by this score. Original code and public interfaces underpin these additions; raw research, third-party implementations, models and media remain outside the publishable tree. Repository material and source-freshness checks pass. The requested 100/100-core-then-108/108 delivery sequence is complete.

## 4 October 2026: prepared local foreground segmentation

The original optional annotation workflow uses the public GrabCut API with an external pinned CPU runtime. It preserves original PNGs, immutable mask/annotation revisions, actual fitted-model arrays/digests and producer package/runtime identities. Native scene frames accept binary mattes before effects/transforms and retain exact source holds. Focused acceptance matches all authored moving outlines exactly (IoU and boundary F1 1.0, motion-compensated disagreement zero), and separate fresh workers reproduce masks/models without cache downloads. Correction history, 64 complete rendered frames, 122,880 stereo sample frames, four previews, saved edits/retry/undo and 26 rejections pass. The actual 64-frame/4,194,304-pixel workload takes 2.125 seconds against the fixed 120-second gate. These synthetic binary-mask results do not claim natural-footage matting or automatic tracking; unsupported automation rejects. Package versions/licenses remain external and recorded. X04 is prepared for full verification only; official coverage stays **100/100 core / 100/108 total (92.6%)**.

## 4 October 2026: verified core completion

Full verification passes **437 unique checks**, reaching **100/100 core and 100/108 total (92.6%)**. The remaining five core points now have integrated evidence: broader lossless/color/alpha export, native containers/rates/image sequences, bounded exact-build native-project transfer and long-form 4K performance/stress acceptance. The run took 6,035.4 seconds with unchanged source and capability fingerprints, including complete long-form pixel/audio comparisons and sustained 900-second recording. No acceptance gate, criterion, weight, exclusion or denominator was relaxed. The 100-point source, executable and generated reports are preserved externally. Supplemental expression, temporal and geometry candidates have focused evidence only; local foreground segmentation remains to implement. The requested endpoint remains **108/108**, so the active work continues.

## 4 October 2026: prepared 3D planes and lighting

Original bounded camera-ray rendering now supports textured planes, per-pixel alpha/depth composition, camera and node hierarchy, clipping, unlit/Lambert materials and animated ambient/directional/point lighting. Unsupported meshes, shadows and conflicting 2D placement reject. An independent 60-digit forward-projection/clipped-polygon reference passes 332 frames, 637,440 stereo sample frames, four previews and 34 rejection cases, with zero observed pixel error. The maximum 16,777,216-visit fixture takes 15.851 seconds against its fixed 180-second gate, and all 32 nodes, 16 hierarchy levels, eight lights and 32,768 state records are exercised. Typed inspection, saved retries/undo and source protection pass. The expression and temporal fixtures also pass against the same engine. No dependency, acceptance wording or denominator changed. X01 is prepared but unscored until integrated verification; see [geometry](GEOMETRY.md).

## 4 October 2026: prepared temporal sampling

The external supplemental candidate now samples exact rational shutter midpoints, source holds, animation, effects and expression links before averaging complete encoded-RGB frames. Source/audio clocks and ordinary scene behavior retain their existing contracts. Focused acceptance passes 284 complete frames, 545,280 stereo sample frames, four previews and 17 rejection checks. The independent continuous-exposure fixture is exact at eight or more samples, with lower-sample approximation errors reported explicitly. All 67,108,864 raster sample visits render and decode in 10.142 seconds, within the fixed 90-second gate; the separate maximum 32,768-record fixture passes. The prior failed fixture used MCP for a CLI-only preview command; its call was corrected and the fixture rerun. X03's complete focused fixture also passes after the sampling refactor. Integrated verification remains required; no points, criteria, weights or denominators change.

## 4 October 2026: prepared typed property expressions

An external development copy adds an original exact rational property graph, scene position/opacity bindings and read-only typed inspection. Its focused acceptance passes 503 complete frames, 965,760 stereo sample frames, four previews and 83 rejection checks against authored closed-form motion/fades and independent full-frame geometry. Seeded/order checks and maximum graph work pass; sources and prior outputs remain preserved. Maximum inspection takes 0.874 seconds and maximum rendering/decoding 0.702 seconds, within the fixed 15/60-second gates. The implementation awaits integrated verification and adds no points. X03 retains both original criteria; X01, X02 and X04 remain required. No baseline, denominator or criterion changes.

Unscored native-project continuation, 4 October 2026: implemented original `native.import`, validating a source application's public-interface transfer against three distinct content-bound inputs and an explicit exact-build/adapter matrix. Actual original native fixtures were authored, saved and reopened in the installed application's background test session. The external adapter preserves flat editorial timing and reports appearance/audio/metadata omissions; nesting and other unsupported structures block import. No proprietary implementation was inspected or ported. Application-specific files, captures and original private adapter remain outside the repository.

Focused acceptance compares **300 rendered frames and 576,000 stereo sample frames**, with **21 rejected requests**, typed MCP proposals, saved edits/retry/undo, disabled/muted content, multiple-sequence diagnostics and blocked nesting. The matrix contains one exact observed build; alternate labels/hashes reject rather than implying compatibility. The first capture exposed asynchronous media readiness and correctly blocked an offline clip; a bounded public-state poll fixed capture timing. Full verification replays hash-bound captures and rechecks installed application/adapter identities; it does not claim a fresh application launch. The tested external launch requires exclusive ownership and an audio-device dialog dismissal, so no unattended-launch guarantee is made. I03 basic/extended are prepared, not awarded. Official progress remains **95/100 core / 95/108 total (88.0%)**, with all 100 core and eight supplemental criteria preserved.

Unscored long-form continuation, 4 October 2026: the complete 30-minute moving 4K fixture passes all **45,000 RGB frames and 86,400,000 stereo sample frames**, with exact timestamps and source preservation. The native pipeline takes **1,311.844 seconds** and **2,347,646,976 bytes sampled process-tree peak**, within the unchanged 2,700-second/4-GiB gates. The independent RGB comparison takes a further 1,227.188 seconds. This focused long run predates the subsequent cleanup-only fix; full acceptance will repeat it against the integrated final source.

Repeated 12-second native edits take 10.453/10.843/11.391 seconds, with two injected real-encoder write failures, running cancellation in 0.141 seconds, four observed render-tool processes exiting and the following queued edit matching every pixel/sample. A genuine Windows sharing lock exposed a leftover partial; bounded exact-path cleanup now passes both the stress fixture and the forced-lock unit case. A strengthened process-exit test initially included the persistent queue console host; observed process identities established the distinction, and the corrected test checks all descendants of the active tool scope. No latency or memory gate was relaxed. Renderer/MCP regressions, 73 Rust tests (four process helpers) and repository checks pass. P03 extended is prepared for full verification only; official coverage remains **95/100 core / 95/108 total (88.0%)**. The original 100/108 denominators and remaining native-project and supplemental criteria are unchanged.

Full verification completed 4 October 2026: **420 unique checks pass**, reaching **95/100 core and 95/108 total (88.0%)**. E02 extended and T05 extended now have integrated delivery-profile and exact native-rate evidence, including complete long-form synchronization and sustained 900-second recording. The run took 3,186.4 seconds with unchanged source and capability fingerprints. Five core and eight supplemental checkpoints remain. Lossless output formats and transparent numbered footage have passed focused acceptance and are integrated for the next full verification; they earn no points yet. The original criteria and denominators remain unchanged.

Unscored lossless-alpha continuation, 4 October 2026: original complete numbered-footage validation and explicit source-window repetition compile straight/premultiplied PNG sources into transparent FFV1 or PNG movies, or explicitly flattened native editing assets. Color interpretation, alpha conversion and silent 48 kHz PCM are declared; every source identity, output pixel/sample, timestamp and movie track duration is checked. Four focused groups pass with 54,405 decoded frames, 87,141,996 stereo sample frames, 20 rejection/preservation cases and 12 preserved originals, including every frame/sample of a 30-minute transparent movie. Saved edits/replay/undo, 19 existing renderer checks, 24 MCP/job checks and 12 repository checks pass. The additional read-only inspection tool brings the catalog to 61; it earns no agent-only editing point. E01 extended is a candidate pending stable full verification. Transparent output remains separate from native opaque timeline compositing; source images retain explicit 512-pixel/64-MiB bounds and staging is capped at 2 GiB. This does not award long-form 4K or native application compatibility. An initial tool-name mapping error was corrected without relaxing gates. No dependency, criterion, denominator or exclusion changed.

Unscored lossless-format continuation, 4 October 2026: reference sequential exports now accept eight native clocks, and PNG MOV/numbered-directory profiles preserve exact RGB with optional PCM soundtracks. Original focused acceptance verifies 700 decoded frames and 1,078,696 stereo sample frames across 42 exports plus a concurrent publication case, with 13 explicit rejections and 45 source files preserved. Portrait, odd/single-pixel, UHD/DCI-4K sizes, complete ordered file identities, nonzero/last numbering, exact range endpoints, Unicode/percent paths and source/publication failures pass. Initial development exposed the selected encoder's color-option alias, Windows writable-handle flush requirement and verbatim-path separator behavior; all were corrected without relaxing pixel/timing gates. The old regression case rejecting all 24 fps reference output is now covered positively by the new matrix; rejection coverage retains unsupported 23 fps native output and 24 fps H.264 delivery. E05 extended is assigned candidate evidence pending stable full verification. This does not award E01 alpha/long-render or P03 long-form 4K coverage; no criterion, denominator or dependency changed.

Full verification completed 4 October 2026: **409 unique checks pass**, reaching **93/100 core and 93/108 total (86.1%)**. E04 extended, I02 basic/extended, I01 extended and E06 extended now have integrated evidence for bounded render recovery, public editorial interchange, portable complete-history migration/recovery and encoding/publication failure handling. The stable 900-second recording case captures 43,200,000 stereo sample frames with 12,836,864-byte peak working set and zero reported QPC/sample-clock deviation. The run took 3,054.5 seconds; source and capability fingerprints stayed unchanged. Failed earlier evidence remains retained. Seven core and eight supplemental checkpoints remain; delivery controls and native timing are the next tested candidates. No criterion, denominator, dependency license or accepted exclusion changed.

Unscored native-timing continuation, 4 October 2026: sequential renders, previews, caches, contact sheets and scopes now use eight declared exact frame clocks. Fractional cuts require whole stereo sample frames; incompatible sources, VFR direct input and unsupported rates reject. Focused acceptance compares 54,745 decoded frames and 87,597,460 stereo sample frames, including every frame/sample of a 30-minute fractional render, explicit VFR conversion, saved editing/replay/undo and queued output. An actual publication crash verifies fractional queue recovery. Existing 25 fps rendering and all 24 MCP/job checks pass. T05 extended is a candidate pending stable full verification. This does not award long-form 4K/performance coverage or expand placed-track, proxy, scene or delivery clocks. Failed development evidence is retained; original checkpoint wording, thresholds, denominators and dependencies are unchanged.

Unscored delivery-control continuation, 4 October 2026: explicit constrained/main/high compatibility settings, bounded quality and two-pass bitrate control, and selectable AAC bitrates preserve the default export preset. Six original native groups pass, including a 12-case quality/rate/profile matrix, two concurrent repeatability cases, native size boundaries, audio-only choices, actual selected CUDA/software decode equality, both encoding-phase failures, typed inspection and source preservation. Two-pass target error is below 0.2%; matrix RGB PSNR is at least 27.11 dB and audio SNR at least 33.24 dB. The initial CRF-28 comparison missed its 27 dB gate; CRF 26 was selected, with the gate and failed evidence retained. The original 26-export fixture still passes its unchanged stricter chart thresholds. E02 extended is a candidate pending stable full verification; no point, new dependency or changed acceptance scope is claimed. Broader frame rates, lossless formats, image sequences, long-form 4K and native application compatibility remain required separately.

Unscored render-output failure acceptance, 4 October 2026: three original native groups inject Windows disk-full errors through a bounded writer receiving real encoded bytes, terminate an actual encoding worker/tree, and change synthetic source content after a complete encode. Normal failed attempts leave no published/partial output, bounded retries retain failure history, changed sources block publication without retry, and crash partials remain intact during fresh encoding. Independent comparison covers 128 frames and 245,760 stereo sample frames; existing outputs and source identities are preserved. This is explicit write-fault injection, not a physical full-volume test. E06 extended is assigned this evidence plus publication-crash checks pending the full verifier; no point or scope change is claimed.

Full-verification attempt, 4 October 2026: the integrated recovery/interchange run stopped after 2,840.3 seconds during sustained recording. The selected synthetic audio source process exited with a Windows audio-device error, and capture rejected with `CAPTURE_PROCESS_EXITED`. Source and capability fingerprints stayed unchanged; the diagnostic record is retained. The verified baseline remains 88/100 core and 88/108 total. No recording gate was relaxed or result substituted. The next stable run includes portable history and explicit render failure-injection acceptance.

Unscored portable-history continuation, 4 October 2026: implemented root-bound relative source/proxy resolution, content-checked `project.portable` proposals and saved `media.paths` operations. Explicit editing-store version-1 to version-2 migration preserves original snapshots, receipts, requests and history while adding revision-metadata checksums. Consistent checked backups and recovery preserve complete history without overwriting stores. An actual retained older engine supplies migration fixtures; decoded moved media, proxy previews, live-writer backup/recovery and corrupt/occupied-root cases pass focused acceptance. Six substantive Rust checks exercise child-process exits and genuine SQLite disk-full migration rollback. I01 extended remains a candidate until the complete verifier passes. The five tools bring the catalog to 60; no agent-only point, new dependency, changed checkpoint or denominator is introduced.

Interchange portability correction before scoring, 4 October 2026: a follow-up check found that relative explicit media bindings were returned unresolved even though the native renderer requires resolved paths. The first integrated verification was stopped with source/capability hashes unchanged, and its diagnostic record is retained. Import now validates and resolves used source/proxy paths under the supplied media root. A newly relocated original fixture verifies relative bindings through full-quality rendering and proxy preview. This correction does not award points; full verification is rerun after it.

Full verification completed 4 October 2026 (run dated 3 October): **379 unique checks pass**, reaching **88/100 core and 88/108 total (81.5%)**. P01 basic/extended adds identity-checked cache reuse, invalidation, bounded eviction and measured cold/warm latency; E03 extended adds contact sheets; P02 basic/extended adds actual optional device decoding, explicit fallback, numerical agreement and measured throughput. The stable 900-second recording fixture captures 43,200,000 sample frames with 12,808,192-byte peak working set, 900.5-second wall time and zero reported QPC/sample-clock deviation. Source and capability fingerprints stayed unchanged throughout the full run. Earlier failed recording evidence is retained; no continuity threshold was relaxed. All 50 groups and original checkpoint wording/weights remain unchanged. Twelve core checkpoints and all eight supplemental checkpoints remain required; the target remains 100/100 core, then 108/108 total. Render recovery and editorial interchange are integrated next as unscored candidates pending their own stable full run.

Unscored public editorial interchange candidate, 4 October 2026: added an original bounded OTIO JSON mapping with explicit local identity-bound media, exact rational source/track clocks, transparent gaps, enabled tracks, generic dissolves and per-path loss acknowledgements. Unknown structures block conversion; imports propose snapshots and exports preserve existing files. The pinned external OpenTimelineIO 0.18.1 library authors/reads/normalizes original fixtures; independently calculated decoded RGB/PCM, saved edits/undo and loss/failure cases pass focused checks. The three typed tools bring the MCP catalog to 55. I02 assignments are candidates for full verification, not earned points. I03 native application projects remains unchanged and unimplemented. No proprietary implementation, external library source, generated media or new Rust dependency is added.

Unscored core continuation, queue recovery, 4 October 2026: a separate original-code checkout adds explicit 1–3 total attempts, source/tool pinning, attempt history, transactional queue migration and durable publication receipts. Six substantive Rust checks and four real-media groups pass, including actual process termination before/after publication, exact output after retry, all 32 queue slots and cancellation. The independent media oracle compares 32 frames and 61,440 stereo sample frames, with four rejected submissions. All 64 library tests pass (three crash helpers are excluded from scored evidence), plus the existing 19 renderer and 24 MCP/job regressions. E04 extended assignments await stable full verification; E06 and I01 migration criteria remain separate and unawarded.

The first native recovery fixture found that a background worker inherited a caller pipe, delaying CLI EOF until the job exited. The corrected hidden Windows launcher inherits no caller handles; the retained rerun passes with spaces and Unicode in external paths. No publication or numerical gate was relaxed. The main cache/hardware verifier runs separately against frozen sources; this recovery candidate is not merged into that run.

Full-verification attempt, 3 October 2026: the cache/contact-sheet candidate passed its earlier suites but stopped during sustained recording with `CAPTURE_DISCONTINUITY`. Source and capability fingerprints remained unchanged. The device packet timestamp exceeded the existing one-millisecond continuity gate; no recording, cache or preview gate was relaxed, and the baseline remains **83/100 core and 83/108 total**. A more detailed diagnostic now reports the observed/expected packet interval and sample position without changing the acceptance limit. The next stable run combines the cache and optional hardware candidates; focused results do not award points.

Unscored core continuation, optional hardware decoding, 3 October 2026: implemented explicit local CUDA source-video decoding for the documented progressive H.264 subset. Existing software defaults, source clocks, color/audio handling, identities and no-overwrite publication remain in force. The expanded original fixture passes six groups with 1,170 decoded frames, 2,246,400 stereo sample frames and eleven rejected cases. RGB differences are zero within the declared one-level gate; PCM agrees exactly. Actual unavailable-device fallback, strict failure, later decode failure, truncated output, source change, timeout, typed inspection and saved assets pass. Three complete 100-frame full-HD repetitions per backend measure about 3.33 CPU versus 3.35 CUDA output fps, with no useful overall speedup established. P02 basic/extended assignments await full verification; no points are awarded by this focused run. The full verifier now requires an explicit hardware device and never substitutes software evidence. No acceptance wording or scope changed.

Unscored core continuation, caching and contact sheets, 3 October 2026: implemented explicit content-checked probe/proxy/frame/interval/sheet reuse, transactional LRU budgets, checked payload/metadata recovery and contact-sheet layout. A separate original-code development copy preserved the prior verifier's frozen sources until its 83-point milestone completed. The focused fixture passes nine check groups, comparing **338 images/video frames and 576,000 stereo sample frames**, with 25 rejected cases. Actual 64-cell and eight-million-pixel sheets, nested transitions, proxy/final agreement, moved/changed media, external tool identity, corruption, saved history, concurrent callers and publication collisions pass. Six substantive storage tests pass, including hot-journal recovery, SQLite-full rollback and physical page reclamation; the child-process test helper is excluded from scored evidence.

Three cold/warm repetitions per task produce median times in seconds of **probe 0.364/0.191, frame 0.942/0.516, proxy 1.604/0.520, interval 1.312/0.526 and sheet 1.351/0.518** in the focused fixture. These include source/tool hashes and output publication, and do not imply cold operating-system caches. A selected dependency's development optimization reduced mandatory hash overhead without removing integrity checks or changing algorithms/versions. Storage budgets count payloads, with index/journal/temporary overhead reported separately. Broader limits and known interruption behavior are in [CACHE_PREVIEWS.md](CACHE_PREVIEWS.md).

P01 basic/extended and E03 extended evidence assignments are prepared for full verification. **No cache or contact-sheet points have been awarded yet**; the last stable baseline remains **83/100 core and 83/108 total (76.9%)**. Full verification against unchanged merged source is required before promotion. Acceptance wording, weights and denominators remain unchanged; the goal remains 100/100 core, then 108/108 total.

Verified core continuation, local speech and transcript editing, 3 October 2026: the stable full verifier passed **358 unique checks** with unchanged source fingerprints, including both G04 checkpoints. Core coverage rises **81 → 83/100** and total implementation rises **81 → 83/108 (76.9%)**. All acceptance wording, weights, exclusions and denominators remain unchanged. The requested endpoint remains **100/100 core, then 108/108 total**.

Actual recognition and corrected/estimated cuts compare **663 frames, 1,272,960 stereo sample frames and six previews**, with 30 rejected editing cases. The authored editing regression separately verifies 666 frames, 1,278,720 stereo sample frames, eight previews and 37 rejects. Six short English/Greek cases pass the unchanged contextual timing gates. Short Greek recognition still includes explicit substitutions and corrections; no perfect-accuracy claim is made. Two-minute English/Greek inputs retain all 240/234 words with zero word-edit distance; contextual onset maximum/95th-percentile errors are 150/80 ms and 135/125 ms. Full-run times are 48.6/69.5 seconds, CPU peaks 2.41/4.17 GB and allocated GPU peaks 1.47/1.87 GB. Twenty-eight native rejection cases, library cancellation, caller termination and eleven supervisor cases pass; the documented bridge-termination scratch limitation remains. The full run also repeats sustained 900-second recording and all earlier editing evidence.

The history below retains earlier partial results and failed candidates. Current bounded behavior and limits are in [TRANSCRIPTS.md](TRANSCRIPTS.md). Models, generated speech and raw investigation remain external. No files were staged or committed.

Unscored core continuation, native local speech, 3 October 2026: integrated the original source-bound blocking transcription command, optional external English/Greek runtime, exact 48 kHz to 16 kHz conversion, explicit channel selection and partial-sample reporting, acoustic evidence and reviewed word cuts. Six fresh short speech fixtures pass independent contextual onset gates; the short isolated fixtures also pass end-time gates. Both estimated and explicitly corrected word selections produce independent exact rendered results through native and saved editing. The authored editing regression still passes 666 frames, 1,278,720 stereo sample frames and eight previews, with 37 explicit rejects.

The maximum two-minute fixture initially exposed repeated-phrase omissions. Those failures remain in external evidence. The revised recognition windows use real quiet gaps and keep acoustic alignment inside the window that produced each word. The passing focused maximum run retains all 240 English and 234 Greek fixture words with zero word-edit distance; onset maxima are 150 ms and 135 ms, and 95th percentiles are 80 ms and 125 ms. Runtime is approximately 46.5/69.3 seconds, CPU peaks 2.41/4.13 GB and allocated GPU peaks 1.47/1.87 GB. This is fixture evidence, not a guarantee for arbitrary speech. The same original onset limits remain 250 ms maximum and 150 ms at the 95th percentile. Raw phonetic times are reported separately from the explicit contextual editing intervals.

Production native rejection/cancellation checks pass 28 rejected cases plus library cancellation and caller termination, preserving sources and removing owned temporary files with no worker survivors. Eleven supervisor fixtures verify bounded output, changed worker, malformed results, deadlines and detached descendants. Forcefully killing the WSL bridge can interrupt scratch cleanup; the fixture records that limitation separately while confirming no descendant survives. Models, runtime packages and generated fixtures remain external; the dependency ledger records exact selected versions and licenses.

G04 evidence assignments are now prepared for the full verifier. No new score has been awarded: generated evidence still reflects the last verified **81/100 core / 81/108 total (75.0%)** and is stale against this source. Full verification must pass unchanged sources before promoting the two G04 checkpoints. The objective remains **100/100 core, then 108/108 total**; no criteria or denominators changed.

Unscored core continuation, transcript editing, 3 October 2026: implemented content-bound word documents with exact source-sample clocks, atomic caller corrections and native linked word-range cuts. Three local CLI/library/MCP inspection tools return immutable records and plans; `transcript.cut` reuses native timeline validation and saved transactions. Focused evidence compares **666 decoded frames, 1,278,720 stereo sample frames and eight previews**, with **37 rejected cases**; all decoded differences are zero. Eight focused Rust tests pass; the preceding complete library run passed all 49 tests before the additional transition-policy check. The original synthetic editing fixture uses authored anchors and makes no recognition-accuracy claim. See [transcript limits and remaining acceptance](TRANSCRIPTS.md).

This earns **zero new points**. Optional recognition, accuracy/language acceptance, bounded work and worker lifetime integration remain unfinished. The manifest and denominators are unchanged; the last full verified baseline remains **81/100 core / 81/108 total (75.0%)**. Current source changes require another stable full verification before any promotion. The objective remains **100/100 core, then 108/108 total**.

Core continuation, subject reframing, 3 October 2026: added `reframe.inspect` with authored or optionally tracked focus boxes, explicit crop/aspect windows, subject changes, cut resets, bounded pan motion and smoothing. The returned editable scene preserves original image identities, audio and exact source clocks. Crop decisions expose feasibility, movement and confidence. The fitting-window extension retains legacy defaults and states source-tap/transparent-edge semantics. See [subject reframing](REFRAMING.md).

The retained `C:\DEV\CutboltData\reframing-20261003-03` fixture and full verifier compare **513 decoded frames, 984,960 stereo sample frames and four previews**, with **70 rejection/failure cases**. Every observed RGB/PCM difference is zero; the declared RGB tolerance remains one unit. Independent enumerated crop graphs, authored subject trajectories, exact source clocks and high-precision forward geometry/alpha filtering verify complete output. Subject cuts and continuous changes, changing boxes, all easing modes, source offsets/holds, alpha, masks/effects, templates, saved retries/undo/restoration, typed MCP and preview ranges pass. Jitter-following motion falls from **186 to two pixels of total pan** while retaining the full padded subject. Known local tracks are exact, with minimum correlation **1.0** and uniqueness margin **0.769574**; unreliable observations reject explicitly.

The maximum fixture actually renders **128 frames and 16 subject segments** from a **512 × 512** source canvas. Full-run inspection uses **13,488,128 bytes peak working set** and **0.078 seconds**, within the 128 MiB/30-second bounds. The aggregate tracking-work gate, invalid requests, changed sources, output collisions and publication cleanup pass. The fitting-window regression separately compares 650 frames and 1,248,000 stereo sample frames across all three fitting modes, with explicit pixel aspect and edge sampling; it adds no extra spatial checkpoint.

This earns **G05 basic/extended**, raising core coverage **79/100 to 81/100** and total implementation to **81/108 (75.0%)**. Full verification passes **340 unique checks**, formatting, lint and repository boundaries. Three new Rust checks include 10,000 enumerated candidate crop graphs and fitting-window/pixel-aspect/default validation. No dependency, acceptance wording, weights, exclusions or denominators changed. Agent foundations remain 10/10 separately and supplemental coverage 0/8. **19 core checkpoints**, then all eight supplemental checkpoints, remain required: **100/100 core, then 108/108 total**. Local transcription and text edits are next; preparation adds no points and the goal remains active.

Core continuation, Unicode text layout, 3 October 2026: added optional `unicode_v1` text layout with external static TrueType fonts, contextual shaping, mixed writing directions, ligatures/kerning, combining placement, canonical decomposition, language-specific forms, grapheme fallback and word wrapping. Original text, font identities and shaping clusters remain inspectable. Existing scalar recipes retain their layout; transparency, templates, caption scenes and ordinary compiled-asset workflows share the same checked renderer. See [Unicode text](UNICODE_TEXT.md).

The retained `C:\DEV\CutboltData\unicode-20261003-05` fixture and final verifier compare **144 decoded frames, 276,480 stereo sample frames and four previews**, with **35 rejection/failure cases**. Every observed RGB difference is at most one level, inside declared one-level coverage/two-level animated-compositing tolerances; silent PCM is exact. All 1,024 characters in the maximum-text fixture are actually rendered. Full-run inspection uses **14,581,760 bytes peak working set**, **0.672 seconds** and **387,043 shaped input scalars**, within the unchanged 256 MiB, 30-second and 1,048,576-work bounds. Manual glyph plans, authored original font tables and Fraction rectangle-area coverage form an independent pixel reference without invoking the shaper. Templates, styled captions, saved retries/undo/restoration, typed MCP, frame/range previews, malformed fonts, work limits, changed-font rejection and output/source preservation pass.

This earns **G01 extended**, raising core coverage **78/100 to 79/100** and total implementation to **79/108 (73.1%)**. Full verification passes **330 unique checks**, formatting, lint and repository boundaries. External HarfRust **0.13.3**, unicode-bidi **0.3.18**, unicode-segmentation **1.13.3**, unicode-script **0.5.8** and unicode-linebreak **0.1.5** are recorded with exact licenses and the resolved dependency graph. Original fixture fonts stay outside the repository. No acceptance wording, weights, exclusions or denominators changed. Agent foundations remain 10/10 separately and supplemental coverage 0/8. **21 core checkpoints**, then all eight supplemental checkpoints, remain required: **100/100 core, then 108/108 total**. Explicit subject reframing is next; preparation adds no points and the goal remains active.

Core continuation, local input recording, 3 October 2026: added explicit Windows capture input discovery, read-only settings inspection, streamed 48 kHz stereo PCM16 recording and sample-exact native audio-track placement. A held endpoint or process identity prevents silent reselection; packet counts, QPC timestamps, device positions and discontinuities are retained or rejected under the declared timing contract. Streaming WAV validation checks the same held file before and after PCM inspection; publication preserves existing outputs and source identity. Placement returns ordinary transactional operations with explicit advance/delay correction, existing lock/collision checks and nested-sequence support. The MCP catalog now has 46 tools; capture remains blocking CLI/library work. See [recording](RECORDING.md).

The retained `C:\DEV\CutboltData\recording-20261003-05` development fixture and final full verifier compare **475 rendered frames and 912,000 stereo timeline sample frames**, with **26 rejection cases**. Original 44.1/48 kHz playback tests verify the selected process's two channel frequencies and exclude a concurrent process's distinct signal. Independently authored impulses prove sample-level placement and both signs of correction. Saved retries/undo/restoration, native WAV ranges and reduced previews, nested sequences, typed schemas, identities, unsupported formats and source/output preservation pass. Actual playback-process loss fails without final publication; a newly selected process and an exact one-sample capture succeed. Development runs deliberately omit the long-capture evidence ID.

The final full verifier separately completes a **900-second native capture** of its own muted helper: **43,200,000 sample frames**, **12,673,024 bytes peak working set**, **913.344 seconds** capture plus verification, and **0 maximum 100-ns units** of accumulated timestamp/sample-clock deviation. All PCM values obey the declared two-unit silence/dither bound. The gates remain 128 MiB, duration plus 30 seconds and 20 ms accumulated deviation. Separate Rust tests cover actual bounded two-hour writer processing with an independently computed digest, invalid WAV boundaries, disk-write failure, cancellation, packet gaps/timestamp faults, device changes and concurrent output publication. Hardware microphones were inspected without starting capture; automatic physical latency calibration and crash recovery of unfinished takes are not claimed.

This earns **A06 basic and extended**, raising core coverage **76/100 to 78/100**, total implementation **78/108 (72.2%)**. Full verification passes **322 unique checks**, formatting, lint and repository boundaries; all 12 audio points now have verified evidence. Windows **0.62.2** and windows-core **0.62.2** (MIT OR Apache-2.0) supply external typed platform bindings; original code handles capture accounting, WAV streaming and placement. Dependencies and exact resolved versions are recorded without vendoring. Acceptance wording, weights, exclusions and denominators are unchanged. Agent foundations remain 10/10 separately and supplemental coverage 0/8. **22 remaining core checkpoints**, then the eight supplemental checkpoints, remain required: **100/100 core, then 108/108 total**. Unicode shaping, bidirectional layout and cluster-safe fallback are next; preparation earns no points and the goal remains active.

Core continuation, local dialogue repair, 3 October 2026: added `audio.repair.inspect` and `audio.repair.render` with original fixed-profile spectral suppression, independent mono/stereo noise estimates, a bounded overlap accumulator, optional reconstructed-mean removal and the existing ordered EQ/compression. Exact rational source cuts and noise-profile regions preserve the selected sample count. Inspection exposes every learned noise spectrum and output PCM identity; rendering verifies a new extensible WAV and source identity before no-overwrite publication. Repaired media feeds routed scene soundtracks, templates, saved edits, retries/undo and previews. The MCP catalog now contains 43 tools. See [dialogue repair](DIALOGUE_REPAIR.md).

The retained `C:\DEV\CutboltData\audio-repair-20261003-06` fixture and full verifier each compare **11,700,392 sample frames / 15,283,840 individual samples**, **nine scene/session frames**, **two previews** and **27 rejection cases**. Independent NumPy transforms and whole-buffer reconstruction, original analytic signals, external EQ and closed-form compressor references compare every PCM value; actual differences are zero, within declared one/two-unit processing tolerances. Tests cover original-source noise clocks outside trimmed output, unordered/multiple regions, exact first/last samples, channel independence, explicit/zero-profile bypass, DC removal, noncommuting effect order, final clipping and malformed/unsupported input. A Rust test changes the source after preparation and verifies failed publication, scratch cleanup and preservation of existing output.

Twelve held-out original spoken/noise cases cover white and colored noise at two levels, 50/100 Hz hum and mixed 60 Hz hum/noise. Speech-interval signal/error improves **4.0048–15.3284 dB**; noise-only reduction is **8.3810–17.9468 dB**. Overall aligned voice gain stays **0.8844–0.9945** and 3–10 kHz voice projection **0.6651–1.0**, inside predeclared quality gates. The white-noise tonal-concentration increase stays below 2.697 dB against a 6 dB limit. Clean inputs with zero noise profiles retain every sample. A sharp onset has **zero sample shift**, **0.87852 peak gain** and **1.56% relative pre-echo**, within its 2% limit. Known 20 Hz rumble falls **27.9645 dB**, with a **-0.000399 dB** change to the 1 kHz foreground. These controlled metrics expose attenuation/artifact tradeoffs; they do not claim a listening panel or universal speech intelligibility.

The 60-second stereo boundary fixture executes spectral processing with a ten-second profile and checks all **2,880,000 output sample frames**. Retained inspection takes **14.984 seconds** and **143,036,416 bytes peak working set**, within its 40-second/256-MiB gates. Maximum region count/settings, exact clocks and preserved originals/previous outputs also pass. The documented workflow creates a fresh **563,256-sample mono WAV** whose PCM identity matches inspection. These supplementary workflow/boundary measurements add no separate points.

This earns **A05 basic and extended**, raising core coverage **74/100 to 76/100**, and total implementation to **76/108 (70.4%)**. Full verification passes **311 unique checks**, formatting, lint and repository boundaries. Suppression remains an explicitly authored fixed-profile operation; changing backgrounds, overlapping speakers, clicks, clipped-speech restoration and reverberation remain outside this profile. The independent tests select external NumPy **1.26.4 (BSD three-clause)** and installed local system speech synthesis with recorded identities; no Rust/runtime dependency, proprietary implementation or generated media was added. Acceptance wording, weights, exclusions and denominators are unchanged. Agent foundations remain 10/10 separately; supplemental coverage remains 0/8. The **24 remaining core checkpoints** precede the eight supplemental checkpoints: **100/100 core, then 108/108 total**. Local input recording is next; read-only endpoint preparation earns no implementation points and the goal remains active.

Core continuation, audio buses and surround routing, 3 October 2026: added optional `mix.routing` with explicit track/bus/output layouts, signed channel matrices, parallel routes, linear/equal-power mono panning, stereo balance, and exact-clock pan/bus-gain automation. A deterministic acyclic graph preserves wide summation headroom and applies final-only PCM16 saturation. Buses support gain, mute and the existing ordered EQ/compressor chain, with independent channel filter state and linked compression. Named mono, stereo, quad, two 5.1 layouts and 7.1 export through an original bounded WAVEFORMATEXTENSIBLE reader/writer. Existing stereo recipes retain their sample behavior. Stereo routed soundtracks compile into scenes and existing saved-session edits/previews. See [audio routing](AUDIO_ROUTING.md).

The retained `C:\DEV\CutboltData\audio-routing-20261003-03` fixture and full verifier compare **2,945,109 sample frames / 23,349,915 individual channel samples**, plus **nine scene/session frames, two previews and 47 rejection cases**. Independent Fraction graph algebra, 60-digit Decimal panning, externally decoded channel layouts/EQ, and closed-form compressor steps cover six layouts, three rates, mixed tracks, matrix rounding, fan-out, bus cancellation/mute/clipping, automation, processing order, templates, saved retries/undo and preview agreement. All observed PCM differences are zero; declared one/two-unit effect-chain tolerances remain explicit. Graph cycles/disconnections, hidden invalid parameters, ambiguous/malformed WAV data, identity conflicts, source/output boundaries and excessive work/headroom reject. A Rust publication test changes a source after preparation, verifies no output or owned scratch remains, restores the fixture and checks existing-output preservation.

The maximum-duration fixture verifies every sample in a **60-second 7.1 output**. Retained inspection uses **101,314,560 bytes peak working set and 7.234 seconds**, inside its 256-MiB/45-second gates; graph state holds 16 live values in that case. Maximum 16-bus depth and 64 routes also pass. The documented inspect/render workflow produces a fresh 1,920-sample stereo WAV with matching PCM identity. These boundary/workflow checks add no separate points.

This earns **A03 extended only**, raising core coverage **73/100 to 74/100**, and total implementation to **74/108 (68.5%)**. Full verification passes **303 unique checks**, formatting, lint and repository boundaries. Stereo scene output remains explicit; non-stereo integrated loudness is reported as unmeasured, and general surround delivery is not implied. No dependency version, proprietary material, acceptance wording, weight, exclusion or denominator changed. Agent foundations remain 10/10 separately and supplemental coverage remains 0/8. The **26 remaining core checkpoints** precede the eight supplemental checkpoints: **100/100 core, then 108/108 total**. Local dialogue cleanup is next. External noise-reduction design experiments earn no implementation points; the goal remains active.

Core continuation, exact variable-speed remapping, 3 October 2026: added optional `remap` to the existing conversion recipe. Up to 64 authored speed segments integrate linear endpoint rates exactly, with continuous source position, declared reversals, zero-speed holds and sample-aligned boundaries that may fall between video frames. Previous/nearest/linear temporal sampling uses decoded timestamps; interpolation follows each source frame's normalization/LUT and precedes spatial resize. Inspections expose every source clock, contributor and blend weight. Explicit audio pitch policy either follows instantaneous speed through exact PCM resampling or mutes the whole conversion. Reverse/frozen segments require mute. Existing constant-rate conversion, proxy and synchronization recipes retain their behavior. See [remapping](REMAPPING.md).

The retained `C:\DEV\CutboltData\remapping-20261003-03` fixture and full verifier each compare **735 decoded frames, 1,411,200 stereo sample frames and four previews**, with **30 rejection/failure checks**. Independent signed Fraction polynomial integration, full RGB/PCM references, known encoded-intensity behavior and analytic tone phase verify acceleration/deceleration, equivalent split ramps, starts/stops, very slow/high rates, all 64 segments, sample/between-frame boundaries, reverse/freeze continuity, end holds, fractional/VFR/reordered sources, mono/stereo/missing audio, normalization/LUT order, resize, MCP schemas, saved retries/undo and range previews. Source/LUT mutation after encoding, invalid maps/policies/identities and existing outputs fail without publication or changed originals.

The linear sampler's mean intensity error is **0.2567 RGB units**, versus 0.5333 for nearest and 0.9875 for previous-frame sampling on the authored chart. Six pitch measurements agree with the independently predicted changing frequency within 0.000012 Hz (declared limit 0.15 Hz). Every non-LUT RGB and all PCM values match exactly; the LUT case retains its pre-existing one-unit rounding tolerance and independently distinguishes the processing order. A separate maximum-duration ramp compares **1,500 frames and 2,880,000 stereo sample frames** exactly over 60 seconds. A deliberately excessive derived audio precision fails after successful frame inspection with no output or scratch files. The documented workflow also produces a fresh 50-frame/96,000-sample asset. These supplemental checks add no points.

This earns **V07 extended only**, raising core coverage **72/100 to 73/100**, and total implementation to **73/108 (67.6%)**. Full verification passes **295 unique checks**, formatting, lint and repository boundaries. Interpolation blends encoded working values; optical flow, pitch-preserving stretch and reverse audio remain open. Output remains the declared 25 fps reference profile, so T05's fractional-output/long-form timing gate is unchanged. No dependency, proprietary material, acceptance wording, weight, exclusion or denominator changed. Agent foundations remain 10/10 separately and supplemental coverage remains 0/8. The **27 remaining core checkpoints** precede the eight supplemental checkpoints: **100/100 core, then 108/108 total**. Audio buses, channel routing, panning and surround output are next; the goal remains active.

Core continuation, measured camera stabilization, 3 October 2026: added read-only `stabilization.inspect` over content-bound scene image layers. Distributed background patches measure translation or rigid planar camera motion. A symmetric binomial measurement filter and quarter-pixel refinement of distinct correlation peaks reduce sampling-phase artifacts while keeping original render pixels intact. The rigid fit checks every patch residual, measured roll, confidence, step and acceleration. Declared cut segments start fresh templates and separate smoothing windows. The public integer mask-tracking profile retains its previous behavior and passing evidence.

Lock and triangular-window smoothing produce exact-time editable correction curves with an explicit strength. Correction and constant zoom compose before the authored spatial mapping, preserving nonuniform scale, mirroring, aspect fitting, changing anchors, masks and animation. A compensated source viewport clips independently. Crop policy either preserves 1× scale with disclosed uncovered edges or selects the smallest bounded constant zoom that fills the selected image/crop footprints. The report retains measurement settings, confidence, residuals, target/correction poses, identities, zoom and retained-area tradeoffs. Compilation remains explicit; no source or session is changed by inspection. The native MCP catalog now contains 42 tools. See [stabilization](STABILIZATION.md).

The retained `C:\DEV\CutboltData\stabilization-20261003-06` fixture and full verifier each compare **248 decoded frames, 476,160 stereo sample frames and five previews**, with **31 rejection/failure cases**. Independent known camera poses, source-plane landmarks, rational smoothing and ideal image sampling check actual stabilization; a separate high-precision geometry/Fraction oracle checks every rendered pixel. Cases cover translation lock, camera roll up to ±4.8 degrees, intentional pan, partial/zero strength, rational source holds, declared cuts, crop/zoom limits, trimmed images, animated/nonuniform/mirrored authored transforms, masks, straight/premultiplied equivalence, templates, saved retries/undo and frame/range previews. Moving foreground patches, repeated/flat evidence, undeclared cuts, excessive roll/residuals, invalid settings/work budgets, changed media and existing outputs reject.

Translation lock has zero residual motion. The ordinary roll fixture improves from **1.9075 to 0.0772 source pixel RMS**, and the stronger roll case from **2.1916 to 0.0658**. Pan, fractional-hold and cut cases also pass the independent **0.25-pixel RMS, greater-than-fourfold reduction and eight-unit mean ideal-image error** limits. Maximum observed ideal-image mean error is 5.967 RGB units; complete renderer-reference differences are zero (one-unit arbitrary-geometry tolerance). PCM is exact, and equivalent alpha encodings match exactly. A separate 128-key loop renders 132 frames and 253,440 exact stereo sample frames, with all 128 active frames identical after known-motion cancellation. An original stereo soundtrack retains its sample-1920 start, all 30,720 output sample frames, source hash and unchanged stabilized video. The documented command also compiles a fresh 16-frame output. These supplemental checks add no points.

This earns **V06 basic and extended**, raising core coverage **70/100 to 72/100**, and total implementation to **72/108 (66.7%)**. Full verification passes **288 unique checks**, formatting, lint and repository boundaries. The declared model covers planar translation and camera roll; row-dependent rolling-shutter repair, projective/3D parallax correction, scale estimation, automatic cut recovery and subject-aware reframing are not implied. No dependency, proprietary material, acceptance wording, weight, exclusion or denominator changed. Agent foundations remain 10/10 separately and supplemental coverage remains 0/8. All **28 remaining core checkpoints** remain required before the eight supplemental checkpoints: **100/100 core, then 108/108 total**. Variable-speed remapping and its interpolation/audio pitch policy are next; the goal remains active.

Core continuation, original motion tracking and mask feathering, 3 October 2026: added read-only `tracking.inspect` over content-bound scene image layers. An original fixed-template normalized correlation search returns exact source-frame selections, layer/global clocks, displacement, confidence and ambiguity margins. Explicit search, motion, acceleration, texture and whole-canvas change limits reject unreliable trajectories without partial output. Tracking measures the restored source canvas before masks/effects/transforms; trim offsets, changing anchors, rational frame holds and alpha interpretation remain explicit. Returned hold-keyframe mask curves and replacement scene are editable values that require an explicit render to apply. The native MCP catalog now has 41 tools.

Layer rectangles now accept inner, centered and outer feather ramps with a bounded source-pixel radius, declared square outside corners and exact inversion/empty behavior. Coverage uses a 1/65,536 grid and scales associated color and alpha without intermediate RGBA quantization. The integer and spatial paths preserve legacy hard-mask output; bilinear sampling filters already-masked taps. Generated graphics, animated rectangles, all existing blends and both alpha encodings retain their documented order. No dependency, model download, proprietary material or runtime service was introduced. See [motion tracking and mask edges](TRACKING.md).

The retained `C:\DEV\CutboltData\tracking-20261003-02` fixture and full verifier each compare **486 decoded frames, 933,120 stereo sample frames and five previews**, with **38 rejection/failure cases**. Authored coordinates and independent Fraction/geometric references cover known motion, brightness changes, partial occlusion, boundaries, rational holds, transforms/effects, premultiplied inputs, feather profiles, inversion, zero/one alpha, all blends, quarter/arbitrary rotations, animated empty masks, extreme coordinates/radii and graphics. Ambiguous/repeated patches, low texture, transparent evidence, severe occlusion, jumps, acceleration violations, cuts and unsupported rotation reject. Typed MCP schemas, templates, saved retries/undo, frame/range previews, identities, no-overwrite and changed-source publication failures pass. Actual pixel error is zero throughout; the general geometric/color tolerance remains one RGB unit, and equivalent alpha encodings plus silent PCM must match exactly.

A separate retained boundary check renders **132 additional frames and 253,440 stereo sample frames** with 128 mask keys spanning repeated source loops; every pixel/sample and source hash matches the independently verified cycle. A separate mean-centered-vector calculation verifies correlation and uniqueness margins for 80 observations to below 2.1e-15. The documented command sequence also compiles a fresh 20-frame output successfully. These supplemental checks add no acceptance points.

This earns **V05 extended only**, raising core coverage **69/100 to 70/100**, and total implementation to **70/108 (64.8%)**. Full verification passes **281 unique checks**, formatting, lint and repository boundaries. The tracker supports integer translation, with explicit unsupported scale/rotation, subpixel motion and automatic reacquisition; confidence is similarity evidence rather than a probability of object identity. Stabilization, reframing and segmentation retain their own gates. No acceptance wording, weight, exclusion or denominator changed. Agent foundations remain 10/10 separately and supplemental coverage remains 0/8. The **30 remaining core checkpoints** precede the eight supplemental checkpoints: **100/100 core, then 108/108 total**. Stabilization is next; the goal remains active.

Core continuation, interpolated and animated spatial transforms, 3 October 2026: added optional `transform.spatial` to original scene recipes. It supports subpixel translation, independent axis scale, clockwise rotation, mirroring, declared rational pixel aspect and contain/cover/stretch fitting, with an explicit destination viewport. Geometry preserves selected full-canvas anchors and trimmed-image offsets; inspection reports sampled values and forward/inverse matrices. The existing integer compositor remains unchanged when the option is absent. All four tested quadrant/scale mappings also matched the new identity path exactly.

The new sampler maps destination pixel centers onto a 1/65,536-source-pixel grid. Nearest or bilinear taps use transparent or clamped crop edges, apply source masks and ordered effects, then accumulate premultiplied color/alpha without intermediate RGBA rounding. Existing normal/multiply/screen blends round at the final opaque backdrop. Five new transform curves reuse exact rational layer clocks, easing, independent retiming and endpoint rules. No additional MCP tool, dependency or runtime service is introduced. Spatial metadata survives typed template scene payloads; compiled assets use existing saved edits, retries, undo and full/range/proxy previews.

The retained `C:\DEV\CutboltData\spatial-20261003-03` fixture and full verifier each compared **602 decoded frames, 1,155,840 stereo sample frames and seven still previews**, with **31 rejection/failure cases**. An independent 60-digit Decimal reference transforms basis points, derives the inverse analytically and performs rational premultiplied interpolation/compositing. Cases cover four exact legacy quadrants, nine aspect fits, both mirror axes, composed arbitrary rotations, changing trim anchors, both edge policies, straight/premultiplied equivalence, all blends, animated transforms/opacity/masks, graphics/effects, layered output enlargement, template/MCP schemas, saved history, large-coordinate bounds and source changes during encoding. Every observed pixel difference was zero; the declared arbitrary-angle/graded-color tolerance is one RGB unit, while exact cases and all PCM require zero. The documented spatial declaration also passed inspection and rendering.

This earns **V01 extended**, raising core coverage **68/100 to 69/100** and total implementation to **69/108 (63.9%)**. Full verification passed **275 unique checks**, formatting, lint, repository-boundary tests and material checks; source fingerprints remain current. Existing scene limits remain explicit, including 25 fps, bounded logical canvases, encoded-sRGB filtering, opaque output and bilinear-only interpolation without area minification or temporal integration; see [spatial transforms](SPATIAL.md). No proprietary material, dependency, acceptance wording, weight, exclusion or denominator changed. Agent foundations remain 10/10 separately and supplemental work 0/8. All **31 remaining core checkpoints** remain required before the eight supplemental checkpoints: **100/100 core, then 108/108 total**. Motion tracking and robust mask feathering are next; the goal remains active.

Core continuation, camera groups and synchronization, 3 October 2026: added `multicam.create` and `multicam.edit` to retain camera alternatives, source coverage, sample-aligned audio offsets and recoverable selection cuts in reusable sequences. Fixed-master, follow-video and muted audio project deterministically into native tracks. Every alternative participates in cycle, deletion and transitive lock checks, including unused cameras. Saved diffs, retries, atomic rollback, undo and restoration retain camera metadata; manual projection changes and ordinary child-track edits reject for managed groups. Previews, proxies, ranges and queued original-quality output use the existing nested renderer.

The new read-only `sync.inspect` CLI/library/MCP command measures bounded audio windows or maps declared 25 fps non-drop labels with explicit day and in-source anchors. Original normalized correlation reports confidence and ambiguity, fits an exact constant clock rate, and rejects insufficient signal, excessive drift and inconsistent measurements. Returned identity-bound recipes require explicit `media.conform` calls to new output files; source media and sessions remain unchanged. Actual drift-corrected recordings were registered and rendered as a saved camera program. The MCP catalog now contains 40 tools. See [camera groups](MULTICAM.md) and [synchronization](SYNCHRONIZATION.md) for the complete bounds and workflow.

The two new independent fixtures compared **1,143 decoded frames, 2,194,560 stereo sample frames and 11 still previews**, with zero tolerance against their declared camera/resampling references, plus **70 rejection/failure cases**. Physical-clock accuracy is separately measured: +800/-600 ppm input drift was estimated as +798.611/-597.222 ppm; matched windows were within 0.6 samples. Corrected stereo RMS errors were 166.95/54.24 PCM16 units, against uncorrected left-channel errors of 7,429.24/7,284.32, meeting the explicit 256-unit and twentyfold-improvement bounds. Timecode tests include day rollover and nonzero media anchors. Retained fixtures are `C:\DEV\CutboltData\multicam-20261003-01` and `C:\DEV\CutboltData\synchronization-20261003-03`. Separate maximum-search and reversed-reference checks passed, and the documented camera operation and both synchronization methods executed successfully.

This earns **T10 basic and extended**, raising verified core coverage **66/100 to 68/100** and total implementation to **68/108 (63.0%)**. Full verification passed **268 unique checks**, formatting, lint, repository-boundary tests and material checks. Source fingerprints are current. The profile remains bounded 25 fps RGB8/48 kHz stereo, up to 16 camera alternatives and explicit constant-rate correction; confidence is estimated, timecode is caller-declared, and nonlinear/general-rate synchronization remains outside this slice. No dependency, proprietary material, acceptance wording, weight, exclusion or denominator changed. The roadmap's remaining-work table was also corrected to remove already delivered boundary/nesting checkpoints from its arithmetic. Agent foundations remain 10/10 separately and supplemental coverage 0/8. All **32 remaining core checkpoints** precede the eight supplemental checkpoints for **100/100 core, then 108/108 total**. The active goal continues; animated transforms are next.

Core continuation, reusable nested sequences, 3 October 2026: added named native child definitions and explicit `sequence_id` clip references. New `sequence.create`, `sequence.edit` and `sequence.remove` operations retain child arrangements in the existing snapshot and saved-session contract. Every instance maps its exact source window into the shared definition; edits propagate through all direct and indirect instances. Catalog validation rejects cycles, missing references, invalid source windows, duplicate definitions and excessive depth. Definition edits protect child tracks and every transitive locked reference, including disabled or unused parents. Saved diffs record changed definitions, affected root instances and root reference changes; retries, rollback, undo and restoration retain the catalog.

The original track compiler now composes child video/audio windows recursively, preserving independent parent/child transition clocks and off-window handles. Child video is opaque, including black child gaps. Each child's stereo mix saturates to PCM16 before parent mixing, keeping reused sound deterministic. Proxy selection follows enabled references; exact frame/range previews, reference exports and queued original-quality output use the same dependency graph. Every used source and effect handle is checked, including covered child video, with identities rechecked before publication. The original transition regression caught a changed validation order for extreme clocks; explicit overflow checks now precede handle inspection, and all original transition tests pass again.

The retained `C:\DEV\CutboltData\sequences-20261003-03` fixture and the complete verifier each compared **423 decoded frames, 812,160 stereo sample frames and 17 frame previews** across 16 rendered cases, with zero pixel or PCM tolerance. The independent reference builds complete child buffers with integer effect/mix equations before selecting parent windows. Cases include repeated and multilevel reuse, opaque gaps over a background, source/effect/mix edits, distinct subframe offsets, split instances inside effects, explicit source namespaces, eight levels, cycle/depth/expansion limits, all lock paths, source bounds, saved/MCP behavior, proxy ranges, missing proxies and queued full quality. All **23 rejection/failure cases** passed. The documented six-operation creation/placement batch and shared-child edit also executed successfully; a separate nested numerical-scope check matched the verified frame and both physical source interpretations.

This earns **T09 basic and extended**, raising core coverage **64/100 to 66/100** and total implementation to **66/108 (61.1%)**. Full verification passed **256 unique checks**, plus formatting, lint, 12 repository-boundary tests and material checks. The contract remains bounded 25 fps RGB8/48 kHz stereo, exact unit-rate child windows, 32 definitions, eight child levels and explicit graph-expansion limits; see [nested sequences](SEQUENCES.md). No dependency, proprietary material, acceptance wording, weight, exclusion or denominator changed. Agent foundations remain 10/10 separately and supplemental work 0/8. All **34 remaining core checkpoints** remain required before the eight supplemental checkpoints: **100/100 core, then 108/108 total**. Multicam, audio/timecode synchronization, drift handling and recoverable angle edits are next; the goal remains active.

Core continuation, native boundary edits, 3 October 2026: added linked splits, source slips, rolling cuts, three-clip slides, interval insertion/overwrite and ripple deletion through the existing typed `tracks.edit` contract. Splits retain original synchronization anchors, allocate explicit right-child clip/link IDs and preserve transition clocks across continuous source fragments, including repeated and individual-sample audio splits. Roll/slide expand through linked neighbors while preserving their distinct timeline/source offsets. Interval edits expand to whole linked partner tracks and require explicit end and affected-transition policies. Every affected lock, range, handle, collision and link remains subject to atomic validation.

Independent acceptance compared **725 decoded frames, 1,392,000 stereo sample frames and 15 frame previews** across 25 rendered cases, with zero pixel or PCM tolerance. References use rational source mapping, integer transition equations, hand-computed slip/slide/roll placements and byte splices for interval edits. Tests cover source offsets differing by seven samples, split output invariance, linked-neighbor discovery, fixed/resized ends, explicit effect removal, unselected late content, all seven MCP edit schemas, saved diffs/retries/rollback/undo/restoration, range previews, proxies, reference exports and queued full quality. All **34 rejection/failure cases** passed, including changed media after encoding and existing destination preservation. The initial retained fixture at `C:\DEV\CutboltData\track-edits-20261003-01` compared 695 frames and 1,334,400 sample frames; the complete verifier additionally covers a successful repeated split and saved execution of all interval schemas. Five documented operations were executed successfully against the retained original sources.

This earns **T03 extended, T06 extended and T07 extended**, raising core coverage **61/100 to 64/100**, and total implementation to **64/108 (59.3%)**. Full verification passed **250 unique checks**, plus formatting, lint, 12 repository-boundary tests and material checks. Documentation is in [native boundary edits](TRACK_EDITS.md). The reference renderer remains bounded to 25 fps RGB8 and 48 kHz stereo PCM; fractional-rate/VFR/long-form timing, nesting and multicam retain their own requirements. No dependency, proprietary material, acceptance wording, weight, exclusion or denominator changed. Agent foundations remain 10/10 separately; supplemental coverage remains 0/8. All **36 remaining core checkpoints** are still required before the eight supplemental checkpoints: **100/100 core, then 108/108 total**. Reusable nested sequences and their dependency/time/effect validation are next; the goal remains active.

Core continuation, editable transitions and source handles, 3 October 2026: native tracks now retain explicit transition IDs, adjacent endpoint clips, before/after-cut intervals and styles in their saved state. Video supports encoded-RGB8 dissolve, dip to black and wipes revealing incoming pixels from either side. Stereo audio supports linear crossfades and dips through silence, with exact sample-center weights and declared signed rounding before track summation. Declared and decoded source handles are checked separately. Overlapping intervals, broken adjacency, unavailable handles and locked edits reject the complete batch. Linked endpoint moves/retargeting carry transitions; endpoint removal/replacement reports incident transition removal in the existing track-layout diff.

The original track compiler now evaluates selected windows against the intact arrangement, retaining the transition's clock and off-range source handles. Frame/range previews, full-quality reference/delivery output, proxy previews and queued renders share those interval rules. Transition frame receipts list inspected sources; final publication rechecks their identities. Numerical scopes validate every input's color declaration, including conflicting metadata on the second transition source. Existing sequential range behavior and saved-session schemas remain compatible. No additional MCP tool or dependency was introduced.

The retained `C:\DEV\CutboltData\transitions-20261003-02` fixture compared **510 decoded frames, 979,200 stereo sample frames and 29 frame previews** across 32 rendered cases with exact independent Fraction/integer references. All four video styles, both audio styles, asymmetric/one-sided handles, one-frame effects, touching transitions, original motion/still/black content, temporary occlusion, mixed audio, subframe offsets, linked movement/retargeting, transition/endpoint removal, collateral replacement, locks, saved preview/retry/undo/restore, atomic rollback, inside-transition ranges, scopes, reference/H.264 exports, proxies and queued full quality passed. The retained run checked 20 rejection/failure cases. Review of extreme-clock arithmetic found an unchecked doubling of an audio interval; checked arithmetic and its regression test now return `TIME_OVERFLOW` without publishing output. The separate regression and full suite pass all **21 rejection/failure cases**, including changed-source preservation. Both documented edit operations passed with clip placements and the independent audio transition intact.

This earns **V03 basic and extended**, raising core coverage **59/100 to 61/100** and total implementation to **61/108 (56.5%)**. Full verification passed **243 checks**, plus formatting, lint, 12 repository-boundary tests and material checks. The transition profile remains bounded 25 fps encoded RGB8 and 48 kHz stereo PCM; linear-light/HDR transitions, native linked split/trim/ripple/rolling extensions, nesting and broader rate/sync behavior retain their separate requirements. No proprietary material, dependency version/license, acceptance wording, weight, exclusion or denominator changed. Agent foundations stay 10/10 separately and supplemental coverage stays 0/8. All **39 remaining core checkpoints** precede the eight supplemental checkpoints for **100/100 core, then 108/108 total**. Native linked boundary edits, including preservation of transition clocks across splits, are next.

Core continuation, native tracks and linked editing, 3 October 2026: added an original explicitly placed video/audio track model alongside existing sequential projects. `tracks.edit` creates or promotes timelines, adds/reorders/enables/locks tracks, places and retargets clips, moves/removes linked selections, and applies explicit reject/whole-clip replacement policies. Links retain rational content anchors, including subframe audio offsets. Every source, target and collateral linked-partner lock is checked before the existing atomic session transaction can commit. Session diffs expose track IDs, ordered track state and links; array-order-only changes within a placed track do not report unrelated clips as edited. Retry, undo, restoration, MCP schemas and queued full-quality rendering retain their existing contracts.

The original render graph selects the highest enabled opaque video track, fills uncovered video with black, and sums enabled stereo PCM at exact sample placements with one final saturation. A one-frame concat boundary initially dropped an output frame; assigning the final frame clock from exact retained frame counts fixes it. Independent output comparisons cover this regression. Frame/range previews, proxy selection, reference/delivery exports, sequential promotion and source identity checks use the native model without flattening its saved editing structure.

The retained `C:\DEV\CutboltData\tracks-20261003-05` fixture and the full verifier each passed all eight new track checks. **348 decoded frames and 668,160 stereo sample frames** matched independent Fraction interval selection, original per-pixel frame identifiers and integer PCM references with zero tolerance across 21 render cases. Twelve full-size previews and a half-size proxy preview were exact. Coverage includes simultaneous retargeting, linked seven-sample offsets, whole-group replacement, locks, sync rejection, exact touching endpoints, explicit gaps, saved preview/retry/undo/restore, failed-batch rollback, 32 simultaneous audio voices, 1,000-clip model validation, renderer/model limits, disabled missing media and 38 invalid/failure cases. A controlled source change prevented publication, and the fixture restored its synthetic source. Both documented track-edit examples passed too.

This earns **T08 basic and extended plus T04 extended**, raising core coverage **56/100 to 59/100** and total implementation to **59/108 (54.6%)**. Full verification passed **236 checks**, plus formatting, lint, 12 repository-boundary tests and material checks. Native track rendering remains a bounded 25 fps RGB8/stereo PCM profile. Track transitions, linked trim/split extensions, interval overwrite/ripple, slip/slide/roll, nesting, multicam and broader rate/sync cases remain required; none earned points here. No dependency version/license, proprietary material, acceptance wording, weight, exclusion or denominator changed. Agent foundations stay 10/10 separately and supplemental coverage stays 0/8. All **41 remaining core checkpoints** precede the eight supplemental checkpoints for **100/100 core, then 108/108 total**. The next slice establishes transition/source-handle behavior and extends linked boundary edits with independent output and atomicity checks.

Core continuation, high-bit-depth and HDR processing, 3 October 2026: added original native RGB/YUV444 10/12/16-bit conversion with explicit PQ, HLG, sRGB/BT.709, full/limited range, D65 primary conversion, exposure and clip/extended-Reinhard tone policies. `hdr.inspect` shares CLI/library/MCP schemas and reports source interpretation and exact rational selection; `hdr.conform` remains synchronous CLI/library work. RGB16 intermediates carry declared transfer/primaries and standard Matroska display metadata. RGB8 SDR results become ordinary saved-session editing assets. The catalog now contains 39 MCP tools.

The retained `C:\DEV\CutboltData\hdr-20261003-03` fixture checked **131 decoded frames and 251,520 stereo sample frames** with independent 50-digit Decimal transfer/tone equations and exact Fraction primary/time/audio references. Every 16-bit code is covered for both PQ and HLG identity conversion. Native RGB10/12/16, full/limited YUV444, HLG peak/black variation, exposure, gamut conversion, tone mapping, SDR upconversion, standard display metadata, re-import, fast seeking, reverse/freeze/rate/resize, single-pixel/tall/wide/1080p output, saved sessions, previews, range export and delivery are exercised. Maximum RGB16 error was one code value; RGB8, identities and PCM were exact. External PQ-to-linear comparisons stayed below 0.489 nit under the declared `0.5 + 0.0002 * expected_nits` tolerance. Thirty-one invalid/failure cases preserved existing outputs and source identities. A controlled source change prevented final publication; its original synthetic bytes were restored. The documented commands passed on the retained fixture, as did a separate nonblack single-pixel exactness check.

A two-row timeline/scene experiment exposed the selected encoder's version-3 slice-grid corruption; requesting one version-3 slice also fails at larger dimensions. All engine FFV1 writers now share an explicit version-1/one-slice choice when either dimension is below four, and version-3/four-slice choice otherwise. External RGB8/RGB16 dimension matrices and engine acceptance fixtures verify this without removing supported dimensions. The full two-row scene chart, saved timeline and range preview are exact. These correctness fixes and the MCP catalog boundary check earn no separate editing points.

This earns **C05 basic and extended**, raising core coverage **54/100 to 56/100** and total implementation to **56/108 (51.9%)**. Full verification passed **228 checks**, including three additional Rust checks, eight HDR checks and one scene regression, plus formatting, lint, 12 repository-boundary tests and material checks. The existing general timeline remains 8-bit SDR; high-bit-depth/HDR processing is an explicit bounded conversion path with declared display assumptions. HDR distribution codecs, dynamic metadata, calibrated display control and general high-precision timeline effects are outside this profile. No dependency package/version/license, proprietary material, acceptance wording, weight, exclusion or denominator changed. Agent foundations stay 10/10 separately; supplemental coverage stays 0/8. All 44 remaining core checkpoints remain required, followed by eight supplemental checkpoints for the requested **100/100 core, then 108/108 total** endpoint. Native timeline tracks and linked editing are next.

Core continuation, LUT conversion and numerical scopes, 3 October 2026: added original bounded ASCII `.cube` loading with source identity checks, 1D nearest/linear and 3D nearest/trilinear/tetrahedral interpolation. Optional media-conform LUTs apply after explicit SDR normalization and before resizing, with per-channel domain clamping and clipped/rounded RGB8 output. The read-only `lut.inspect` tool reports table/sample facts. `scopes.inspect` returns every-pixel histogram, waveform/parade, vectorscope and min/max/sum values for one exact full-quality timeline frame, with declared color interpretation. Both commands share CLI/library/MCP dispatch, bringing the catalog to 38 tools. Generated tables and media stay external; `.cube` files are ignored by Git.

The retained `C:\DEV\CutboltData\luts-scopes-20261003-05` fixture checked **83 decoded video frames and 159,360 stereo sample frames** across 18 LUT conversions, a seven-frame edited timeline and a four-frame two-row proxy. Exact Fraction references cover one-dimensional knots, all tetrahedral orderings, multilinear cross terms, nonunit domains, out-of-range inputs and clipped output. Thirteen external filter comparisons supply a second independent implementation reference. **Maximum RGB difference was one 8-bit level**, within the declared one-level tolerance; identity interpolation, PCM samples and every scope bin/aggregate matched exactly. Five exact frame previews agree with scope input and final timeline pixels. Coverage includes maximum 1D/3D table sizes, color normalization before lookup, 1/7/256-column scopes, uneven bins, cut/gap endpoints, original quality with an offline selected proxy, MCP schema/results, saved-session replay/immutability and 55 invalid/failure cases. A controlled LUT change during conversion prevented publication, and the fixture restored its synthetic table. Documented inspect/convert/scope examples passed.

The fixture exposed an existing tiny-proxy issue in the installed encoder's default FFV1 slice layout. An independent 128x2 encode/decode comparison failed with default/four slices and matched exactly with one slice. Media conversion now selects one slice explicitly; the regression fixture verifies every proxy pixel and sample. The verification runner also refuses to publish evidence if fingerprinted sources change during its run. These correctness fixes add no separate editing points.

This earns **C04 basic and extended**, raising core coverage **52/100 to 54/100** and combined implementation to **54/108 (50.0%)**. Full verification passed **216 checks**, including two additional Rust numerical checks and seven LUT/scope checks, plus formatting, lint, 12 repository-boundary tests and material checks. No dependency package/version/license, proprietary material, acceptance wording, weight, exclusion or denominator changed. The LUT/scopes contract remains 8-bit encoded SDR and numerical single-frame inspection; HDR, display management, combined shapers, temporal scopes and live LUT scene effects remain outside this bounded profile. Agent foundations stay 10/10 separately and supplemental coverage stays 0/8. High-bit-depth/HDR processing is next. All 46 remaining core checkpoints remain required, followed by the eight supplemental checkpoints for the requested **100/100 core, then 108/108 total** endpoint.

Core continuation, explicit SDR normalization, 3 October 2026: the existing media-conform commands now accept an optional `source.sdr` declaration and required matching `working_transfer`. Original Rust conversion reads native bgr0/YUV444/YUV420 samples and applies declared RGB/BT.709 matrix, full/limited range and sRGB/BT.709 transfer interpretation. It produces a new tagged full-range RGB FFV1/PCM editing asset. Missing tags require an explicit reject/use-declared policy; all assumptions are reported, and known conflicting tags fail. Available decoded-frame color tags are checked too. Legacy conversion behavior, saved-session editing, proxy generation and local-only execution remain intact.

The retained `C:\DEV\CutboltData\color-20261003-02` fixture checked **252 decoded video frames and 483,840 stereo sample frames**, covering 30 normalization renders plus a mixed saved-session reference sequence. An independent 48-digit Decimal reference applies public transfer/matrix equations to original native samples and checks every output channel; Fraction mapping checks retiming. **Maximum RGB error was zero**, within the unchanged one-level threshold, and all PCM matched exactly. Coverage includes both transfers and conversion directions, full/limited RGB and YUV, out-of-nominal clipping, identity precision, tagged/untagged media, native YUV420 block reconstruction, output tags, reverse/freeze/rate changes and decoded repeatability. A mixed normalized timeline passed saved-session retry/immutability, MCP schema/inspection equality, exact reference assembly and delivery validation. Twenty-five invalid/failure cases preserved sources and existing outputs. The documented normalization example passed. The initial fixture attempt exposed the encoder's RGB-matrix option spelling; the generator and output command were corrected before successful verification, with no threshold change.

This earns **C01 basic and extended**, raising core coverage **50/100 to 52/100** and combined implementation to **52/108 (48.1%)**. Full verification passed **207 checks**, including one new Rust numerical test and six normalization checks, plus formatting, lint, 12 repository-boundary tests and material checks. The MCP catalog remains at 36 tools. Public sRGB and BT.709 references and the original conversion policy are documented in [COLOR.md](COLOR.md). No dependency package/version/license, bundled material, acceptance wording, weight, exclusion or denominator changed.

This is 8-bit SDR input normalization to common BT.709 primaries/D65 with explicit OETF interpretation. The timeline does not automatically infer or enforce a global working space. HDR, ICC/wide-gamut conversion, display transforms and higher-quality chroma reconstruction remain outside this profile; their applicable broader criteria stay open. Agent foundations remain 10/10 separately and supplemental coverage 0/8. LUTs and numerical scopes are next. The requested endpoint remains **100/100 core, then 108/108 total**.

Core continuation, range/stream exports and a validated delivery preset, 3 October 2026: added read-only `export.inspect` and blocking `export.run` for exact 25 fps timeline intervals, whole sequences, and audio/video-only output. Reference formats preserve FFV1 RGB and PCM samples. The fixed H.264 High/AAC-LC preset exports opaque limited-range BT.709 MP4/M4A using the existing external tools, with an explicit caller choice of sRGB or BT.709 input interpretation. Original public transfer equations and declared matrix/range/chroma conversion replace implicit transfer defaults. Full-quality originals are selected even when an offline proxy preview is active. Supplied snapshots and saved-session revisions are unchanged.

The retained `C:\DEV\CutboltData\delivery-20261003-04` fixture checked **790 decoded video frames and 1,514,880 presentation stereo sample frames across 26 exports**, plus **28 rejected/failure cases**. Independent Fraction source slices and PCM expectations prove lossless equality, frame identity and exact range boundaries across cuts/gaps. Decimal public transfer/matrix calculations measured **zero flat-patch YUV error**, minimum delivery RGB PSNR **34.351 dB** and minimum nonsilent AAC SNR **33.882 dB**, above the unchanged 30 dB RGB and 28 dB audio thresholds; best audio alignment was zero samples. Tests cover both input transfers, one-frame and AAC-block-aligned ranges, 1080p/minimum dimensions, odd-size reference output, stream-only exports, metadata removal, faststart, decoded repeatability and original hashes. MCP inspection/schema equality and saved-session retries/immutability pass. Controlled generated-output corruption and a temporarily changed synthetic source both prevent publication; the fixture restores its controlled source change. Existing outputs and sources remain intact. The documented inspect/export workflow also passed.

An initial transfer-filter candidate failed the color threshold and was replaced with explicit public equations; the threshold was not weakened. An initial 192 kb/s AAC setting failed the one-frame quality check, so the fixed preset uses 320 kb/s. Runtime verification checks exact video timestamps and track presentation duration, a 1,024-sample AAC priming interval and separately reported 0..1023 trailing decoder-padding samples. It does not misreport raw decoded AAC padding as added timeline duration or promise lossless delivery audio.

This earns **E02 basic and E05 basic**, raising verified core coverage **48/100 to 50/100**, combined implementation **50/108 (46.3%)**. Full verification passed **200 checks**, including six delivery checks, plus formatting, lint, 12 repository-boundary tests and material checks. The MCP catalog now has 36 tools. Exact external encoder/component identities and the existing executable's reported GPL-3.0-or-later license are recorded in the dependency ledger; no dependency package/version or bundled material was added. See [the export contract](EXPORT.md) for the profile, evidence and limits.

This completes the initial 32-point route from 18/100 to the intermediate 50/100 milestone. No acceptance criteria, weights, exclusions or denominators changed. Agent foundations remain 10/10 separately and supplemental coverage remains 0/8. Broader device/bitrate/format matrices, project-wide color normalization and queued delivery/recovery remain open. The roadmap retains all 50 remaining core checkpoints; explicit SDR normalization is next, followed by LUTs/scopes. The requested endpoint remains **100/100 core, then 108/108 total**.

Core continuation, chroma keying and reusable presets, 3 October 2026: ordered scene effects now include an original opponent-channel chroma key with explicit hard/soft thresholds, existing-alpha multiplication, optional encoded screen-color subtraction and named-channel spill suppression. Overall key strength and source-canvas feathered mask rectangles share the rational layer-local animation clock. Keys, primary grades and selective corrections can be ordered independently on each layer; alpha is quantized only after the complete chain. Disabled/unaffected pixels preserve their original alpha interpretation. A new read-only `effects.preset` command returns four independent editable green/blue hard/soft recipes, available through CLI/library and MCP. Presets leave optional screen subtraction off and require explicit strength/spill arguments.

The retained `C:\DEV\CutboltData\keying-20261003-02` fixture compared **182 decoded frames and 349,440 silent stereo sample frames** across 42 scene renders and one saved-session cut. Independent Fraction opponent geometry, masks and alpha products, 48-digit Decimal color recovery/processing and forward composition check hard threshold ties, soft edges, low alpha, eight-stage alpha accumulation, all blend modes, mask transforms, mixed effect order, layer isolation and animated looping sources. Known original neutral foreground edges and single-pixel strands recovered exactly with screen subtraction; the same deliberately constructed case had up to 64 levels of error without it. General numerical comparison stayed within **one 8-bit RGB level**, and all PCM samples matched exactly. All four presets, independent copies, MCP schemas, template reuse and saved-session retries passed. Twenty-nine rejected/output-preservation cases and source hashes verified failure safety. One direct Rust test checks chroma anchors, gray-offset cancellation and hard threshold boundaries. The documented preset/inspect/render workflow also passed. An initial test expected an omitted mask default to remain omitted; the corrected fixture compares an explicit default before crediting template round-trip evidence.

This earns **V08 basic and extended**, raising verified core coverage **46/100 to 48/100**, combined implementation **48/108 (44.4%)**. Full verification passed **194 checks**, including eight keying checks, plus formatting, lint, 12 repository-boundary tests and material checks. The MCP catalog now has 35 tools. No dependency versions/licenses, acceptance criteria, weights, exclusions or denominators changed. See [the keying contract](KEYING.md) for original equations, presets, evidence and limits.

The PNG/graphics scene path remains bounded to ten seconds, 16 layers and eight effects per layer; compiled reference output is flattened RGB. These fixture results do not claim arbitrary-footage matting quality, automatic screen estimation, spatial/temporal matte cleanup, tracking or a general native video-track effects path. Agent foundations remain 10/10 and supplemental coverage 0/8. This completes the six planned grading/selective/keying checkpoints in the initial route to 50. A validated delivery preset and selected-range/audio/video exports are next. The requested endpoint remains **100/100 core, then 108/108 total**.

Core continuation, selective color correction, 3 October 2026: ordered scene effects now include an original `selective_grade` effect that applies primary grading through HSL color qualifiers, feathered source-canvas rectangular masks, or both. Color bands have explicit inclusive hard thresholds, soft falloff, hue wraparound, achromatic behavior and whole-qualifier inversion. Qualification measures the color entering each effect using deterministic integer HSL coordinates derived from quantized straight sRGB; the working correction retains linear-light precision. Mask rectangles, correction strength and grade controls use the existing rational layer-local animation clock. Unselected pixels retain their original alpha interpretation, including fractional stored premultiplied colors, and selected corrections preserve alpha. Inspection, templates and compiled assets in saved sessions share the implementation.

The retained `C:\DEV\CutboltData\selection-20261003-01` fixture compared **158 decoded frames and 303,360 silent stereo sample frames** across 34 scene renders and one saved-session cut. Independent Fraction HSL geometry, color-band and mask weights, 48-digit Decimal grading and forward composition verify hue wraparound, half-tie thresholds, grays/near-grays, inverted/product qualifiers, thin/empty/outside masks, all four rotations with crop/trim offsets, blend modes, low alpha, ordered chains and layer isolation. Animated mix/masks/grades, looping source frames, shapes, template reuse, MCP/schema validation and saved-session retries are covered. Every RGB value matched exactly within the allowed one-level tolerance; PCM and unselected/neutral bypass matched exactly. Twenty-seven rejection/output-preservation cases and source hashes verified failure safety. Two direct Rust tests check known HSL values, half ties and mask coverage. The documented replacement/render workflow also passed.

This earns **C03 basic and extended**, raising verified core coverage **44/100 to 46/100**, combined implementation **46/108 (42.6%)**. Full verification passed **185 checks**, including seven selective-correction checks, plus formatting, lint, 12 repository-boundary tests and material checks. The MCP catalog remains at 34 tools and no dependencies were added. Public HSL definitions are cited in [the selective-correction contract](SELECTIVE_COLOR.md); quantization, weights, masks, processing and fixtures are original project design.

This bounded PNG/graphics scene path retains its ten-second, 16-layer and eight-effect-per-layer limits. Chroma key, tracking, broader color management and direct general video-track effects remain open. No acceptance criteria, weights, exclusions or denominators changed; agent foundations remain 10/10 and supplemental coverage 0/8. Reusable keying/effects are next, followed by delivery presets and stream/range exports toward the intermediate 50-point milestone. The requested endpoint remains **100/100 core, then 108/108 total**.

Core continuation, primary grading, 3 October 2026: scene layers now support up to eight ordered original grade effects with exposure, contrast about linear 18% gray, explicit diagonal RGB white balance and master/channel tone curves. Five numerical controls share the existing rational layer-local animation clock, easing, delay/rate/reversal and endpoint rules. Grading decodes declared sRGB to linear light, applies the documented control order and per-grade clipping, then quantizes straight sRGB before the existing compositor. Alpha is preserved, stored premultiplied colors are unpremultiplied before processing, and wholly neutral chains retain the original integer compositor exactly. PNG sequences, text and shapes share the path. Scene inspection reports declared effects and sampled controls; templates retain complete grade recipes and compiled assets enter normal saved-session editing.

The retained `C:\DEV\CutboltData\grading-20261003-02` fixture compared **128 decoded frames and 245,760 silent stereo sample frames** across 24 scene renders and one saved-session cut. An independent 48-digit Decimal reference, analytical exposure/gray anchors, Fraction clocks, original glyph/shape geometry and forward composition check full grayscale ramps, original RGB charts, neutral-patch correction, extrema, nonmonotonic/master/channel curves, clipping and effect-order differences. Coverage includes eight-stage chains, all blend modes, low/zero/full alpha, fractional stored premultiplied colors, transparent trimmed-image regions, looped source frames, all five animated controls, text/shapes, MCP/schema validation, template reuse and saved-session retries. Maximum RGB error was **one 8-bit level**, within the one-level tolerance; neutral bypass and all PCM samples matched exactly. Thirty rejected cases and source/output hashes verified preservation. The documented grade-replacement/render workflow also passed.

This earns **C02 basic and extended**, raising verified core coverage **42/100 to 44/100**, combined implementation **44/108 (40.7%)**. Full verification passed **176 checks**, including seven grading checks, plus formatting, lint, 12 repository-boundary tests and material checks. The MCP catalog remains at 34 tools because effects extend the existing scene schema. Public sRGB transfer-function facts are cited in [the grading contract](GRADING.md); grading behavior and fixtures are original, with no new dependencies or bundled materials.

General color management, secondary qualifiers/masks, LUT/scopes, HDR, keying and direct general video-track effects remain open. Existing scene duration, layer, format and output limits remain explicit. No acceptance criteria, weights, exclusions or denominators changed. Agent foundations stay 10/10 and supplemental coverage 0/8. Selective correction and reusable keying/effects are next, followed by delivery work toward the intermediate 50-point milestone. The full target remains **100/100 core, then 108/108 total**.

Core continuation, timed captions, 3 October 2026: added six original CLI/library/MCP commands for bounded UTF-8 SRT/WebVTT import, native document inspection, immutable revision-guarded edits, encoding/loss previews, safe sidecar export and caption-to-scene conversion. Cues retain exact rational half-open intervals independently of video frames. Edits add/replace/remove cues, shift selected times and change color styles/overlap policy atomically. WebVTT preserves whole-cue colors, alignment and speaker metadata; SRT reports renumbering and removed formatting, requiring an explicit loss policy before publication. Existing outputs and original sources remain protected.

The retained `C:\DEV\CutboltData\captions-20261003-03` fixture compared **47 decoded frames and 90,240 silent stereo sample frames** with exact RGB/PCM agreement. Independent Fraction clocks, original font geometry and forward image composition verify multiline layout, fallback, simultaneous styled cues, frame-boundary and between-frame cues, a one-hour window, skipped cues and a saved-session cut. External FFprobe independently checks exported subtitle packet text and exact timing, including Unicode sidecars and reported-loss exports. The fixture covers atomic edits, deterministic replay, six MCP commands, schema validation, 43 invalid/output-preservation cases and source hashes. A class named `default` is explicitly tested to leave unclassed text white. The documented import/edit/encode/export example also passed against the retained fixture.

This earns **G03 basic and extended**, raising verified core coverage **40/100 to 42/100**, combined implementation **42/108 (38.9%)**. Full verification passed **169 checks** across the Rust, rendering, session, MCP/job and feature suites, including six new caption checks, plus formatting, lint, 12 repository-boundary tests and material checks. The MCP catalog now has 34 tools. No dependency versions, licenses, acceptance wording, weights, exclusions or denominators changed. See [the caption contract](CAPTIONS.md) for the supported format subset and public specification references.

Caption documents remain caller-managed snapshots; compiled assets use ordinary saved sessions. Scene rendering remains bounded to ten seconds and 16 total layers, with explicit external fonts/layouts and frame-start sampling. General WebVTT/CSS layout, complex text shaping, transcription, embedded delivery subtitle streams and production review integration remain open. Agent foundations stay 10/10 and supplemental coverage 0/8. This completes the five planned graphics/template/caption checkpoints in the initial route to 50. Grading, selective correction and reusable keying/effects are next, followed by delivery work. The requested endpoint remains **100/100 core, then 108/108 total**.

Core continuation, reusable graphics templates, 3 October 2026: `graphics.instantiate` now expands original portable scene templates through explicit typed bindings. Text, integers, RGBA colors, font identities, curves, rational times and rectangles have declared defaults/constraints and compatible target properties. One parameter may control several layers; duplicate targets, static/animated conflicts, unknown/missing values, incompatible fields and invalid resolved scenes fail before returning a result. Each instance is independent and editable, with template/scene digests, resolved values, default-use reporting and complete source/layout inspection. The operation is read-only and available through CLI/library and MCP. Original lower-third and title-card JSON recipes are included; fonts remain external.

The retained `C:\DEV\CutboltData\templates-20261003-02` fixture compared **70 decoded frames and 134,400 silent stereo sample frames**, with exact RGB/PCM agreement across five scene renders and one two-instance saved-session sequence. Independently assembled expected scenes and original font geometry verify preset variants, shared fades/movement, colors, multiline text, timing and typed layout bindings. Reordered requests, reordered parameter declarations, repeated MCP calls, schema validation, isolated instance digests and saved-session retries are exercised. Forty invalid cases reject malformed values, conflicting/missing bindings, limit violations, identity failures and post-binding timing/layout errors without partial results or filesystem writes. Original examples and external fonts remain unchanged.

This earns **G02 extended**, raising verified core coverage **39/100 to 40/100**, combined implementation **40/108 (37.0%)**. Full verification passed all existing suites plus five template checks, formatting, lint, 12 repository-boundary tests and material checks. Template examples are included in source fingerprints so changes require fresh verification. The MCP catalog now has 28 tools; dependency versions and licenses are unchanged. See [the template contract and runnable workflow](TEMPLATES.md).

Agent foundations remain 10/10 and supplemental coverage 0/8. All acceptance criteria, weights, exclusions and denominators remain unchanged. Template binding does not implement property expressions, complex shaping or captions. Timed caption import/edit/export, styles and overlap handling are next, followed by the remaining core work toward **100/100**, then the eight supplemental checkpoints for **108/108 total**.

Core continuation, original text and shape layers, 3 October 2026: scenes now accept text with explicit external TrueType font identities and original rectangle/ellipse shapes with fill and inside strokes. Bounded LTR scalar layout provides ordered font fallback, multiline alignment, scalar wrapping and explicit overflow behavior. Generated straight-alpha pixels reuse scene crop/rotation/scale, blending, masks and exact rational position/opacity animation. Inspection exposes glyph layout, chosen fonts and sampled properties; compiled assets enter ordinary saved-session editing. Existing PNG recipes keep their behavior. See [the graphics contract](GRAPHICS.md).

The retained `C:\DEV\CutboltData\graphics-20261003-03` fixture compared **100 decoded frames and 192,000 silent stereo sample frames**, covering 12 scene renders plus a saved-session timeline cut. Original abstract TrueType outlines are generated outside the repository. Independent known-outline geometry, analytic pixel-area coverage, rational layout/blending and forward transforms check every output pixel. Integer-aligned cases match exactly; fractional glyph edges differ by at most one 8-bit RGB level within the declared one-level tolerance. Individual text and shape layers are checked for visible animation, alongside combined mask/transform behavior. Thirty-five invalid inputs fail without publishing output; font/source identities and existing outputs remain unchanged. An earlier fixture whose mask completely hid the animated shape was corrected before the checkpoint was awarded.

This earns **G01 basic and G02 basic only**, raising verified core coverage **37/100 to 39/100**, combined implementation **39/108 (36.1%)**. Full verification passed all existing suites and five graphics checks, with formatting, lint, 12 repository-boundary tests and material checks. Fontdue 0.9.4 and its exact parser/math dependencies were selected for glyph rasterization from the external Cargo cache; FontTools 4.25.0 generates original test fonts externally. Versions and licenses are recorded in the dependency ledger. No font, copied implementation or dependency source was vendored.

Complex shaping, bidi/combining behavior, reusable templates and captions remain open; basic LTR fallback does not earn G01 extended. Agent foundations remain 10/10, supplemental work 0/8, and all acceptance criteria, weights, exclusions and denominators remain unchanged. Reusable graphics templates and captions are next. The requested endpoint remains **100/100 core followed by 108/108 total**.

Core continuation, explicit gaps and mixed-source boundaries, 3 October 2026: sequential timelines now accept explicit gap items without a media asset, producing exact black RGB and silent PCM. Gaps participate in append/trim/split/move/remove, insert/overwrite/ripple and neighboring roll/slide edits; source-in remains zero in every gap fragment. Frame/range and proxy-sized previews, saved diffs/replay/undo, gap-only output and queued renders share this representation. Missing media references do not silently become gaps. Existing media-only JSON retains its serialized form. Rendering still uses the declared 25 fps reference profile, with at most 64 items and 180,000 frames per gap.

The retained `C:\DEV\CutboltData\timeline-edges-20261003-01` fixture compared **727 decoded frames and 1,368,960 stereo sample frames**, covering 24 edit/trim render cases, gap-only odd-size output, boundary previews and queued rendering. Independent Fraction clocks and RGB/PCM lists check original 24 fps, 30000/1001 fps keyframe-coded and audio-only inputs through the explicit media-conform path, including first/last-frame trims, a non-keyframe start crossing a keyframe, and final converted mono samples. Eighteen invalid cases were rejected with saved-state atomicity and source/output preservation. Source decoding uses the existing external codec boundary; arbitrary direct native-codec timeline playback, subframe audio edits and general tracks are not claimed.

This earns **T01 extended and T02 extended**, raising verified core coverage **35/100 to 37/100**, combined implementation **37/108 (34.3%)**. All prior verification suites and six new timeline-edge checks passed, along with formatting, lint, 12 repository-boundary tests and material checks. Dependencies, criteria, exclusions and denominators are unchanged. Agent foundations remain 10/10; supplemental work remains 0/8. This completes the six planned source-format/proxy/timing checkpoints in the initial route to 50. Text/shape overlays, animated graphics and captions are next; every remaining core checkpoint remains required before the eight supplemental checkpoints and **108/108 total**.

Core continuation, proxy editing, 3 October 2026: added identity-bound half/quarter/eighth-dimension proxy generation for full-resolution reference assets. Optional proxy bindings and preview selection persist in existing saved sessions with visible diffs, retries, detach, undo and restore. Frame/range previews honor the selected scale and explicitly reject missing or mismatched variants. Separate content-checked proxy relinking supports moved media; final synchronous and queued exports always read full-quality assets and can finish while proxies are offline. Native mixed-rate inputs first use the declared media-conform path, preserving its exact selected frame clock. See [the proxy contract and bounds](PROXIES.md).

The retained fixture at `C:\DEV\CutboltData\proxies-20261003-03` compared **568 decoded frames and 1,086,720 stereo sample frames** against independent timestamp selection and spatial sampling. It covers original 24 fps, 30000/1001 fps and VFR inputs, all three scales, frame/range previews, source boundaries, saved switching/replay/undo/detach, offline masters/proxies, identity-based relinking and both export paths. Seventeen invalid cases were rejected, with original native/master/proxy bytes preserved through controlled fixture moves and existing outputs protected. Source decoding uses the existing external codec boundary; no general speed or long-form performance claim is made.

This earns **M04 basic and extended**, raising core coverage **33/100 to 35/100**, combined implementation **35/108 (32.4%)**. Full verification passed all existing Rust, render, session, MCP/job, scene/preview, animation, compositing/mask, easing/retiming, registry/performance, sequential-edit, audio and media-conform suites, plus six proxy checks, formatting, lint, 12 repository-boundary tests and material checks. The MCP catalog now has 27 tools. Dependencies, criteria, exclusions and denominators are unchanged; agent foundations remain 10/10 and supplemental work 0/8. Gaps and broader mixed-source trim/edit boundaries are next. The active endpoint remains **100/100 core, then 108/108 total**.

Core continuation, validated media formats and retiming, 3 October 2026: added `media.conform.inspect` and blocking `media.conform` to validate identity-bound local sources and compile new reference editing assets. The declared matrix covers FFV1/PCM MKV, tagged limited BT.709 H.264/AAC MP4/MOV and PCM16 WAV, including fractional/VFR video timestamps and 24/44.1/48 kHz mono/stereo audio. Original rational timestamp selection provides constant speed, reverse and freeze, with explicit nearest resize and linear audio conversion. Forward speed changes pitch; reverse/freeze require mute. Source files stay unchanged and complete decoded output hashes are checked before no-overwrite publication. See [the complete contract and limits](CONFORM.md).

Independent acceptance compared **381 decoded frames and 731,520 stereo sample frames across 15 conversions and one saved-session sequence**, using Fraction clocks, source timestamp lookup and independent resize/resample expectations. The fixture covers B-frames, fractional/VFR selection, speed bounds, reverse/freeze, audio-only clips, saved trimming/assembly and MCP inspection. Twenty-two malformed, unsupported or invalid cases were rejected; source hashes and existing outputs were preserved. Source codec decoding is delegated to external FFmpeg on both sides; the reference independently tests engine mapping and conversion, not the codec implementation. Retained fixture: `C:\DEV\CutboltData\conform-20261003-03`.

This earns **M01 extended and V07 basic only**, raising verified core coverage **31/100 to 33/100**, combined implementation **33/108 (30.6%)**. Full verification passed 22 Rust, 19 render, 13 session, 24 MCP/job, 13 scene/preview, six animation, eight compositing/mask, seven easing/retiming, seven registry/performance, four sequential-edit, seven audio-mix, five audio-processing and six media-conform checks, plus formatting, lint, 12 repository-boundary tests and material checks. The MCP catalog now exposes 25 tools and correctly routes names with multiple command separators. No package versions, criteria, exclusions or denominators changed. Agent foundations remain 10/10; supplemental work remains 0/8. Proxies, broader mixed-format timeline edges, speed ramps, motion interpolation, pitch-preserving audio and color management remain open. Continue toward **100/100 core, then 108/108 total**.

Requested delivery sequence, 3 October 2026: the user requested continuing from **100/100 core to 108/108 total implementation** once the core milestone is complete. The eight existing supplemental checkpoints (3D geometry/lighting, temporal integration, typed expressions/links and local foreground segmentation) are now explicitly the follow-on delivery milestone. No criteria, evidence, scores, exclusions or denominators changed. Current verified coverage remains **31/100 core, 0/8 supplemental, 31/108 total (28.7%)**, with agent foundations separate at 10/10. Core media formats, proxies and timing remain the immediate next work.

Core continuation, audio processing, 3 October 2026: mix recipes now accept up to eight ordered master effects: low-pass/high-pass/peaking EQ and a project-defined linked-stereo compressor with attack, release, ratio and makeup gain. Processing follows wide voice summation and precedes final clipping; empty chains retain the exact integer path. Final PCM reports stereo integrated loudness using public 48 kHz K-weighting/gating equations, per-channel sample peaks and RMS, explicit short/silent results and gate/tail counts. See [processing behavior and references](AUDIO.md#master-processing-and-meters). True-peak, surround metering and certification are not claimed.

Independent acceptance compared **470,400 stereo sample frames across 15 output comparisons**, with zero PCM error in the retained run against external EQ filters, closed-form compressor step responses and inverse-filter expectations (declared tolerance: one PCM unit). Seven loudness comparisons against a separate meter differed by at most **0.045871 LU** (tolerance: 0.11 LU, including its display rounding). Tests cover calibrated tones, absolute/relative gating, silent/short signals, incomplete final windows, output peak/RMS accuracy, eight-effect chains, noncommuting processing order, pre-clipping headroom, recipe/MCP replay, 12 rejected requests and unchanged source hashes. Retained fixture: `C:\DEV\CutboltData\audio-processing-20261003-03`.

This earns **A04 basic and extended**, raising core coverage **29/100 to 31/100**, combined implementation **31/108 (28.7%)**. Full verification passed 22 Rust, 19 render, 13 session, 24 MCP/job, 13 scene/preview, six animation, eight compositing/mask, seven easing/retiming, seven registry/performance, four sequential-edit, seven audio-mix and five audio-processing checks, plus formatting, lint, 12 repository-boundary tests and material checks. No dependencies, criteria, exclusions or denominators changed. Agent foundations remain 10/10 and supplemental work 0/8. The **100/100 goal remains active**; broader source formats, proxies and media timing are next.

Core continuation, audio mixing, 2 October 2026: the original PCM recipe now supports sample-based source cuts and placement, 24/44.1/48 kHz mono/stereo inputs, explicit channel mapping, clip/track gain and mute, linear fades, gain automation, crossfades and wide multitrack summation with final saturation. It exports a verified WAV or compiles directly as a scene soundtrack; compiled assets retain the existing saved-session contract. The editable mix recipe remains separate from session revisions. Limits are 60 seconds, 16 tracks, 128 clips, eight million summed clip sample frames and 64 MiB of source files; scene limits still apply. See [audio behavior](AUDIO.md).

Independent acceptance compares **10,543 stereo sample frames across 22 WAV renders**, plus scene/session pixels and PCM, MCP recipe reload, 16 rejected cases, source hashes and no-overwrite behavior. The retained audio fixture is `C:\DEV\CutboltData\audio-20261002-02`. A one-frame integration fixture exposed missing output-rate metadata after concatenation; reference rendering now explicitly declares its required 25 fps and the complete regression suite passes.

This earns **A01 extended, A02 basic/extended and A03 basic**, increasing core coverage **25/100 to 29/100** and combined implementation **29/108 (26.9%)**. Full verification passed 22 Rust, 19 render, 13 session, 24 MCP/job, 13 scene/preview, six animation, eight compositing/mask, seven easing/retiming, seven registry/performance, four sequential-edit and seven audio-mix checks, plus formatting, lint, 12 repository-boundary tests and material checks. Agent foundations remain 10/10; supplemental work remains 0/8. No dependencies or acceptance criteria changed. EQ/dynamics, loudness/true-peak metering, buses/pan/surround and broader timeline audio remain open.

Goal update: during this batch the user expanded the active target from **50/100 to 100/100** under the same 50 capability groups, criteria, exclusions and denominator. The initial route to 50 remains an intermediate milestone. All remaining core checkpoints, including compatibility and performance, are still required; no planning or research earns points. Next add and independently verify bounded EQ, dynamics and loudness/sample-peak meters before broader media-format work.

Core-50 milestone, second batch, 2 October 2026: explicit insert, overwrite and ripple-delete operations now preserve surviving source intervals and require caller-chosen IDs for split survivors. Slip changes selected source content, roll moves a shared cut, and slide trims both neighbors while preserving the middle clip and total duration. All use exact frame-aligned rational times, validate source handles, expose placement/source diffs and retain transactional retry/undo semantics. Independent acceptance compared **2,080 decoded frames and 3,993,600 stereo sample frames across 14 renders**, plus 14 rejected cases and atomic saved-state failure. The retained fixture is `C:\DEV\CutboltData\editing-20261002-01`.

This earns **T06 basic and T07 basic**, increasing core coverage **23/100 to 25/100** and combined implementation **25/108 (23.1%)**. The full suite passed 22 Rust, 19 render, 13 session, 24 MCP/job, 13 scene/preview, six animation, eight compositing/mask, seven easing/retiming, seven registry/performance and four sequential-edit checks, plus formatting, lint, 12 repository-boundary tests and material checks. A final acceptance review strengthened the registry fixture to physically move/reload its serialized project, relink its moved media, save to a new project file and confirm the transported original remains unchanged; the complete rerun passed. Track locks, gaps, transitions, mixed media and subframe audio operations remain open. Scope, criteria, exclusions, dependencies and the 100-point denominator are unchanged. The **50/100 goal remains active**; sample-based audio editing/mixing is the next foundation before broader format work.

Core-50 milestone, first batch, 2 October 2026: searchable asset bins/tags/fields and content-identity relinking now use ordinary project snapshots and saved-session operations, diffs, retries and undo/history. Render and preview enforce bound identities; moved media must match an explicit candidate and ambiguous matches fail. A 1,000-asset/clip fixture verifies paged search, metadata/duplicate behavior, validation and a complete 1,000-edit batch under five seconds with Windows peak working set below 256 MiB. The retained run at `C:\DEV\CutboltData\registry-20261002-01` measured about 0.060 s validation, 2.442 s batch editing and 41 MiB peak working set, and compared all 25 relinked frames and 48,000 stereo sample frames. The renderer's separate 64-clip bound remains unchanged; long-form 4K performance is still open.

This earns **M02 basic/extended, M03 basic/extended and P03 basic**, increasing core coverage **18/100 to 23/100**, combined implementation **23/108 (21.3%)**. Agent foundations stay 10/10, supplemental work 0/8. Full verification passed 22 Rust, 19 render, 13 session, 24 MCP/job, 13 scene/preview, six animation, eight compositing/mask, seven easing/retiming and seven registry/performance checks, plus formatting, lint, 12 repository-boundary tests and material checks. The initial full attempt caught a stale SDK tool-count assertion; both catalog checks now cover the four additional tools, and the complete rerun passed. No scope/criteria/denominator/exclusions or dependencies changed. The user-requested **50/100 target remains in progress**.

Research implementation continuation, 2 October 2026: added original quadratic ease-in, ease-out and ease-in-out interpolation plus independent per-curve retiming for layer position, opacity and rectangular masks. Retiming anchors playback at a declared layer-local time, supports rational rates from 1/16 to 16 and optional reversal, preserves authored key spacing and clamps endpoints. Source-frame selection, audio and layer visibility stay unchanged. The evaluator uses exact rational times and checked integer arithmetic; excessive derived precision fails explicitly before output publication. Independent full-frame references, reversed hold boundaries, shuffled-time evaluation, per-property clocks and repeated MCP inspection earn **V04 extended only**. Core coverage increases **17/100 to 18/100**; total implementation increases **17/108 (15.7%) to 18/108 (16.7%)**. Agent foundations remain **10/10**, supplemental work **0/8**. No acceptance criteria, denominators, exclusions or dependencies changed.

The retained fixture at `C:\DEV\CutboltData\easing-20261002-01` compared **950 decoded frames across 19 renders** against independent Fraction polynomials and forward image/mask operations. Fourteen invalid or precision-exceeding inputs were rejected without publishing output; original sources and existing outputs were preserved. Full verification passed **22 Rust, 19 render, 13 session, 24 MCP/job, 13 scene/preview, six animation, eight compositing/mask and seven easing/retiming checks**, plus 12 repository-boundary tests, formatting, lint and material checks. The verifier refreshed both progress trackers and evidence. General transform interpolation, control-handle curves, media retiming, tracking/feathering and later phases remain open. See the [roadmap](IMPLEMENTATION_ROADMAP.md) and [scene contract](SCENES.md).

Research implementation continuation, 2 October 2026: added original normal/multiply/screen compositing with explicit straight or stored premultiplied alpha, single-round channel arithmetic, invalid premultiplied-pixel rejection, and one source-canvas rectangular opacity mask per layer. Masks support inversion and layer-local rational hold/linear curves for position and dimensions, applied before crop/rotation/scale. Full decoded-frame comparison against independent normalized blend equations and forward mask/image transforms earns **V02 extended and V05 basic only**. Core editing increases **15/100 to 17/100**, and the combined plan increases **15/108 (13.9%) to 17/108 (15.7%)**. Agent foundations stay **10/10**, supplemental work **0/8**. All criteria, denominators and exclusions are unchanged. Feathering/tracking, easing/retiming, general transforms, linear-light/HDR and transparent output remain open.

The retained compositor fixture at `C:\DEV\CutboltData\compositing-20261002-01` checks 465 decoded frames across 31 renders, including low/zero/full alpha, straight/premultiplied equivalence, hidden colors, rotated and inverted masks, save/reload, shuffled keys and MCP inspection. Eleven invalid inputs fail without publishing outputs; source and existing-output hashes are preserved. Full verification passed **19 Rust, 19 render, 13 session, 24 MCP/job, 13 scene/preview, six animation and eight compositing/mask checks**, plus 12 repository-boundary tests, formatting, lint and material checks. No dependencies were added. Progress and evidence were generated by the verifier; the [roadmap](IMPLEMENTATION_ROADMAP.md) records the delivered limits and remaining phase-1 work.

Research implementation start, 2 October 2026: the user requested an implementation plan covering the reviewed investigations and an initial delivered slice. Established `research-implementation-v1` as a separate combined **108-point** plan: the unchanged `cutbolt-local-v1` core denominator of 100 plus eight new checkpoints for 3D geometry/lights, temporal integration, typed property expressions and local segmentation. All eight additions begin unimplemented at 0/8; no original capability, criterion, weight, evidence or exclusion was removed. The prior 14/100 core score therefore starts at 14/108 (13.0%) on the expanded plan. A private mapping covers all investigated areas; research setup and audit completion earn no editing points.

The first original implementation adds optional layer-local position/opacity keyframes to bounded pixel scenes, with exact rational hold/linear interpolation, clamped endpoints, integer rounding, insertion-order independence and explicit validation. Independent sampled-value and full decoded-pixel checks earn **V04 basic only**, raising core editing to **15/100** and combined implementation to **15/108 (13.9%)**; agent foundations stay **10/10**, supplemental work **0/8**. General easing/retiming, animated scale/rotation and other phases remain open. The retained animation fixture compared all 150 decoded frames and rejected twelve invalid cases without publishing outputs or changing sources. Full verification passed 16 Rust, 19 render, 13 session, 24 MCP/job, 13 scene/preview and six animation checks, plus the 12 repository-boundary tests, formatting, lint and material checks. Generated progress/evidence were refreshed through the verifier. See the [roadmap](IMPLEMENTATION_ROADMAP.md) and [combined tracker](IMPLEMENTATION_PROGRESS.md).

Percentages measure the fixed scoped acceptance checklist, not source-code coverage of another application, time spent, or cross-product output equivalence.

| Date | Baseline | Score | Change |
| --- | --- | ---: | --- |
| 2026-10-02 | cutbolt-local-v1 | 0.0% | Established 50 capability groups with 100 acceptance checkpoints. User accepted exclusions for accounts/activation, cloud services, stock marketplaces, telemetry and GUI-only workflows. |
| 2026-10-02 | cutbolt-local-v1 | 10.0% | First verified slice: local media inspection, assembly, trim, split, reorder/remove, exact timing foundation, synchronized audio cuts, reference export, source/output protection, and native snapshot round trips. All broader checkpoints remain open. |
| 2026-10-02 | cutbolt-local-v1 | 10.0% | Renamed the project to Cutbolt. Reliability first: local saved sessions, durable retries, undo/restoration, semantic diffs and history; process-crash and concurrent-writer evidence. Agent foundations increase 5/10 to 8/10, separately. No additional editing points: I01 extended still requires migrations and relative media paths. Scope, weights and exclusions unchanged. |
| 2026-10-02 | cutbolt-local-v1 | 10.0% | Prepared the user-agreed PixelForge/Qwen YouTube pilot: agent handoff, draft local production contract, original six-scene brief and P1-P6/Y01-Y14 acceptance plan. Downloaded and digest-verified the pinned Qwen Base snapshot with bundled speech tokenizer outside Git, using an explicit setup helper. No inference, cross-product compatibility or new editing acceptance claimed; agent foundations remain 8/10 and the full baseline/denominator/exclusions are unchanged. |
| 2026-10-02 | cutbolt-local-v1 | 11.0% | v0.3 adds persisted Windows render jobs, phase/frame progress, queued/running cancellation, interruption detection and MCP stdio. Agent foundations increase 8/10 to 10/10 against explicit bounded criteria. Editing gains only E04 basic (queued exports with progress/cancellation), independently verified against reference frames/audio; E04 extended stays open for automatic retry and publication-crash reconciliation. Denominator, exclusions and weights unchanged. |
| 2026-10-02 | cutbolt-local-v1 | 14.0% | v0.4 adds bounded PNG animation scenes with position, integer scale, quarter-turn rotation/crop (V01 basic), straight-alpha layered opacity (V02 basic), and timeline frame/still previews (E03 basic). Exact range previews, explicit WAV conversion and the separately verified live PixelForge handoff support the five-second 1080p pilot; they earn no additional points. Broader transforms/audio/tracks/color/delivery and pipeline review/recovery remain open. Agent foundations stay 10/10. All 50 groups, checkpoint wording, weights and exclusions remain unchanged. |

Original project code is MIT licensed. Agent interface checks are tracked separately and do not inflate editing coverage. Research evidence does not establish an implemented compatibility adapter.

Pipeline preparation verification note: document/example checks, model-file integrity, repeat-download preservation, output-root rejection and the repository material check passed. Full `tools/verify.py` attempts stopped at formatting checks in concurrently edited Rust sources, before engine tests. The 10/100 and 8/10 figures above remain the prior verified baseline, not a fresh verification of the working tree; regenerate evidence through `tools/verify.py` once that work is ready. No generated progress file or acceptance evidence was hand-edited to bypass the failure.

Subsequent v0.3 verification passed all 69 engine, session, renderer and MCP/job checks plus formatting, lint and repository checks. The current verified counts are 11/100 editing and 10/10 agent foundations. This supersedes the earlier engine-verification limitation above; it does not claim PixelForge/Qwen inference or pipeline compatibility.

The v0.4 suite adds 13 scene/preview checks to the 69 existing checks, plus a separate passing live PixelForge handoff check. All pixels in the 125-frame 1080p fixture and the six supported rate/channel conversion cases are checked independently. Evidence and partial pipeline cases are recorded in [pipeline/RESULTS.md](pipeline/RESULTS.md).

Publication-boundary update, 2 October 2026: product-specific audit records and original provenance were preserved privately and excluded from Git. Public docs now use project-owned capability names. The baseline identifier is relabeled `cutbolt-local-v1` without changing its 50 groups, 100 checkpoint criteria, evidence assignments, weights or accepted scope. I03 remains an unimplemented native third-party project-compatibility target; its exact private target is unchanged. Editing remains 14/100 and bounded agent foundations 10/10. Added an indexed-content guard and local commit policy. All 12 commit-boundary tests and the full verification suite passed: 13 Rust, 19 render, 13 session, 24 MCP/job and 13 scene/preview checks, plus format, lint and repository checks. Generated progress and evidence were refreshed through the verifier.


## 3 October 2026 — Generated-shot research scope expanded

The user authorized additional external investigations of numbered-image ingestion/relinking, stepped timing, pixel-preserving shot layout and transparent/opaque delivery. Original research criteria and prior results were retained; all new checkpoints began untested. Product-specific plans, scores, fixtures and results remain private. The new [workflow requirements](IMAGE_SEQUENCE_WORKFLOWS.md) refine existing engine acceptance areas without changing their denominator or awarding implementation points. The pipeline contract now distinguishes a planned numbered-frame adapter from the implemented atlas route.

The expanded external investigations have now been executed on pinned builds. Their selected verification checks pass, including preservation of all 259 original fixture files and 19 tracked installation files. Findings strengthen the requirements for complete source identity, exact output endpoints, explicit alpha/color interpretation and separately verified export presets/resolutions. Failed defaults and unresolved older offline testing remain in the private records. This research awards no engine implementation points, changes no engine acceptance criteria or weights, and does not replace verification of concurrent engine development.
