//! A short path over sequential clips, saved operations, exact preview and the render queue.
//! The edit and its exports are separate commits. An immutable edit can be delivered again
//! under a fresh output name. Neither a replay nor an old file is proof of a current delivery.
use crate::{
    Result, delivery, error, jobs, media,
    model::{Asset, Clip, Decode, Operation, Project},
    preview, registry, render, scene, store,
    time::Time,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Edit {
    /// Existing absolute directory containing the source.
    pub input_root: PathBuf,
    /// Existing absolute directory containing the destinations.
    pub output_root: PathBuf,
    /// Local session database directory.
    pub store_root: PathBuf,
    /// Local render queue directory.
    pub job_root: PathBuf,
    /// Saved project name. Use a new one on import.
    pub project_id: String,
    /// Stable for retries. Use a new ID for a new edit.
    pub request_id: String,
    /// Import a supported H.264/HEVC recording or reference FFV1/PCM MKV.
    pub path: Option<PathBuf>,
    /// Pin a saved version for any revision, including trims. Use 1 directly
    /// to change the first cut. A stale version cannot overwrite later work.
    pub expected_revision: Option<u64>,
    /// Reorder only. Instead of expected_revision, give all existing clip
    /// names in their current order. Keeps the current ranges intact.
    pub expected_order: Option<Vec<String>>,
    /// Initial named ranges in playback order. On revision, reorder by target
    /// and to_index, or trim with start/end seconds or start_frame/frames.
    pub edits: Vec<Cut>,
    /// Require this exact frame count before saving.
    pub expect_frames: Option<u64>,
    /// Zero-based frame in the new timeline. Defaults to zero.
    #[serde(default)]
    pub preview_frame: u64,
    /// Seconds to wait for delivery, 1 to 120. Default 10.
    pub wait_seconds: Option<u32>,
    /// New .mp4 (H.264/AAC) or .mkv (FFV1/PCM) with a sibling .png preview.
    pub output: PathBuf,
}

/// An exact source range or an ordered change to a saved sequential clip.
#[derive(Deserialize, Serialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Cut {
    /// Unique clip name. New on import, existing on revision.
    target: String,
    /// Zero-based source frame. Pair with frames.
    #[serde(skip_serializing_if = "Option::is_none")]
    start_frame: Option<u64>,
    /// Number of complete source frames to keep.
    #[serde(skip_serializing_if = "Option::is_none")]
    frames: Option<u64>,
    /// Inclusive source start in seconds. Pair with end instead of frame fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    start: Option<Time>,
    /// Exclusive source end in seconds. Both times must lie on frame and 48 kHz sample boundaries.
    #[serde(skip_serializing_if = "Option::is_none")]
    end: Option<Time>,
    /// Move a saved clip by name. Zero puts it first. Omit the range to preserve it.
    #[serde(skip_serializing_if = "Option::is_none")]
    to_index: Option<usize>,
}

impl Cut {
    fn move_only(&self) -> bool {
        self.to_index.is_some()
            && self.start.is_none()
            && self.end.is_none()
            && self.start_frame.is_none()
            && self.frames.is_none()
    }

    fn range(&self, rate: Time) -> Result<(Time, Time)> {
        use crate::At;
        let clock = Time::new(48_000, 1)?;
        match (self.start_frame, self.frames, self.start, self.end) {
            (Some(first), Some(count), None, None) if count > 0 => {
                let source_in = seconds(first, rate)?;
                let duration = seconds(count, rate)?;
                source_in.units(clock).at(|| "start_frame".into())?;
                duration.units(clock).at(|| "frames".into())?;
                Ok((source_in, duration))
            }
            (None, None, Some(start), Some(end)) => {
                for (field, time) in [("start", start), ("end", end)] {
                    time.units(rate).at(|| field.into())?;
                    time.units(clock).at(|| field.into())?;
                }
                if !end.compare(start)?.is_gt() {
                    return Err(invalid("end must be later than start").with_path("end"));
                }
                Ok((Time::new(start.num, start.den)?, end.minus(start)?))
            }
            _ => Err(invalid(
                "Use start and end in seconds, or start_frame and a positive frames count. Omit both pairs only to move a saved clip.",
            )),
        }
    }
}

pub fn cut_help() -> Value {
    json!({
        "cut":"cutbolt cut PROJECT --from FILE --keep NAME START END [--keep ...] --out NEW.mp4",
        "time":"Source seconds [start,end) or --clip NAME FRAME COUNT",
        "output":"Checked H.264 High CRF18 BT.709 + AAC stereo 48kHz target 320k, or .mkv FFV1/PCM",
        "revise":"--rev 1 --move NAME INDEX (0 first)"
    })
}

pub fn help(usage: &str) -> Value {
    json!({"usage":usage,"requests":"JSON on stdin or in a file. Use --workspace DIR for relative paths.",
        "cli":["cutbolt cut demo --from video.mkv --clip intro 0 10 --clip detail 15 10 --out one.mkv",
               "cutbolt cut demo --rev 1 --move detail 0 --out two.mkv",
               "cutbolt cut demo --rev 2 --trim intro 1 9 --out three.mkv"],
        "cut":cut_help(),
        "footage":"H.264/HEVC or reference FFV1/PCM. Frame indices start at zero. Repeat identical command if pending.",
        "example":{"command":"footage.edit","project_id":"demo","request_id":"cut","path":"source.mkv",
          "edits":[{"target":"intro","start_frame":0,"frames":10},{"target":"detail","start_frame":15,"frames":10}],"expect_frames":20,"output":"first.mkv"},
        "revise":{"command":"footage.edit","project_id":"demo","expected_revision":1,"request_id":"reorder",
          "edits":[{"target":"detail","to_index":0}],"expect_frames":20,"output":"next.mkv"},
        "trim":{"command":"footage.edit","project_id":"demo","expected_revision":2,"request_id":"shorter",
          "edits":[{"target":"intro","start_frame":1,"frames":9}],"output":"short.mkv"},
        "history":"Use session.history or session.undo. Retry the same edit with the same request_id."})
}

/// Keep the new MP4 shell path short. JSON and MCP clients retain the full
/// receipt, as do errors and completed MKV shell commands.
pub fn shell_result(mut result: Value) -> Value {
    if !result["next"].is_null() {
        result["next"] =
            json!("Repeat the same cut command in the same workspace to check the queued export.");
    }
    if result["status"] == "completed"
        && result["profile"]["video"] == "H.264"
        && let Some(fields) = result.as_object_mut()
    {
        fields.retain(|key, _| {
            matches!(
                key.as_str(),
                "project_id"
                    | "revision"
                    | "current_revision"
                    | "warning"
                    | "status"
                    | "checked"
                    | "output"
                    | "preview"
                    | "frames"
                    | "samples"
                    | "order"
                    | "size"
                    | "frame_rate"
                    | "profile"
            )
        });
    }
    result
}

fn invalid(message: &str) -> crate::Error {
    error("INVALID_ARGUMENT", message)
}

/// Translate a short shell invocation into the same checked request as JSON.
pub fn cli(args: &[std::ffi::OsString]) -> Result<Value> {
    let usage = || {
        invalid(
            "Use cut PROJECT (--from FILE | --rev N) --keep NAME START END ... --out FILE. Times are source seconds, end excluded. For frames use --clip NAME FIRST COUNT on import or --trim NAME FIRST COUNT on revision. Move with --rev N --move NAME INDEX. Indices start at 0.",
        )
    };
    let words: Vec<_> = args
        .iter()
        .map(|w| w.to_str().ok_or_else(usage))
        .collect::<Result<_>>()?;
    let [project, mode, source, edits @ .., "--out", output] = words.as_slice() else {
        return Err(usage());
    };
    let number = |s: &str| s.parse::<u64>().map_err(|_| usage());
    let time = |s: &str| {
        serde_json::from_value::<Time>(json!(s))
            .map_err(|_| invalid("--keep takes nonnegative seconds such as 1, 1.2 or 6/5"))
    };
    let mut request = json!({"command":"footage.edit","project_id":project});
    match *mode {
        "--from" => request["path"] = json!(source),
        "--rev" => request["expected_revision"] = json!(number(source)?),
        _ => return Err(usage()),
    }
    let mut rest = edits;
    let mut ops = Vec::new();
    while !rest.is_empty() {
        match rest {
            ["--keep", name, start, end, more @ ..] => {
                ops.push(json!({"target":name,"start":time(start)?,"end":time(end)?}));
                rest = more;
            }
            ["--move", name, index, more @ ..] if *mode == "--rev" => {
                ops.push(json!({"target":name,"to_index":number(index)?}));
                rest = more;
            }
            [flag, name, start, count, more @ ..]
                if matches!((*mode, *flag), ("--from", "--clip") | ("--rev", "--trim")) =>
            {
                ops.push(
                    json!({"target":name,"start_frame":number(start)?,"frames":number(count)?}),
                );
                rest = more;
            }
            _ => return Err(usage()),
        }
    }
    if ops.is_empty() {
        return Err(usage());
    }
    request["edits"] = json!(ops);
    // Excluding the destination permits re-delivery without a second mutation.
    request["request_id"] = json!(format!("{:x}", Sha256::digest(request.to_string())));
    // A shell call can wait through a short encode without a second agent
    // interaction. The timeout is delivery policy, outside the stable edit ID.
    request["wait_seconds"] = json!(120);
    request["output"] = json!(output);
    Ok(request)
}

fn proof_ranges(project: &Project) -> Option<Vec<Value>> {
    if project.tracks.is_some() || project.clips.iter().any(|c| c.gap) {
        return None;
    }
    project
        .clips
        .iter()
        .map(|c| {
            let start = c.source_in.units(project.frame_rate).ok()?;
            let count = c.duration.units(project.frame_rate).ok()?;
            Some(json!({"target":c.id,"start_frame":start,"frames":count}))
        })
        .collect()
}

fn seconds(frames: u64, rate: Time) -> Result<Time> {
    Time::new(frames, 1)?.times(Time::new(rate.den, rate.num)?)
}

fn recording(id: &str, file: &Path, root: &Path, mp4: bool) -> Result<Project> {
    let path = media::allowed_file(file, root)?;
    let info = media::probe(&path)?;
    let streams = info["streams"]
        .as_array()
        .ok_or_else(|| invalid("Missing streams"))?;
    let mut videos = streams.iter().filter(|s| s["codec_type"] == "video");
    let stream = videos
        .next()
        .ok_or_else(|| invalid("Expected a video recording"))?;
    if videos.next().is_some()
        || streams
            .iter()
            .filter(|s| s["codec_type"] == "audio")
            .count()
            > 1
    {
        return Err(invalid(
            "Choose a recording with one video and at most one audio stream",
        ));
    }
    let dimension = |key: &str| {
        stream[key]
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(|| invalid("Missing video dimensions"))
    };
    let (width, height) = (dimension("width")?, dimension("height")?);
    // This shortcut never resizes. Reject an incompatible canvas before
    // hashing, indexing or inspecting the whole recording.
    if mp4 {
        delivery::H264::default().validate_dimensions(width, height)?;
    }
    let relative = path
        .strip_prefix(root.canonicalize()?)
        .ok()
        .and_then(Path::to_str)
        .ok_or_else(|| invalid("Source needs a relative UTF-8 path inside input_root"))?;
    let (mut project, asset) = if stream["codec_name"] == "ffv1" {
        let rate = crate::cut_review::rate(stream)
            .ok_or_else(|| invalid("Expected a constant video frame rate"))?;
        let project = Project::new(id.to_owned(), width, height, rate)?;
        let source =
            render::inspect_reference_at(&path, width, height, rate, &media::Uncontrolled)?;
        let asset = Asset {
            id: "footage".into(),
            path: relative.replace('\\', "/"),
            duration: seconds(source.frames, rate)?,
            identity: Some(registry::Identity {
                sha256: source.sha256,
                bytes: fs::metadata(&path)?.len(),
            }),
            metadata: Default::default(),
            decode: None,
            provenance: None,
            proxy: None,
        };
        (project, asset)
    } else {
        let identity = crate::identity::relative(&path, root)?;
        let (ready, index) = crate::readiness::inspect(&path, &identity, &info)?;
        let index = index.unwrap_or_default();
        let unsupported = || {
            error("UNSUPPORTED_MEDIA",
            "Choose a native constant-rate recording or prepare it with media.prepare before cutting.")
            .with_detail(json!({"reasons":index["reasons"],"error":index["error"],"preparation":ready["reasons"]}))
        };
        let rate =
            serde_json::from_value(index["frame_rate"].clone()).map_err(|_| unsupported())?;
        let mut project = Project::new(id.to_owned(), width, height, rate)?;
        project.transfer = Some(crate::color::Transfer::Bt709);
        let mut asset = if ready["direct"] == true {
            serde_json::from_value::<Asset>(ready["asset"].clone())?
        } else {
            // Keep the original frame clock and complete duration. Never silently
            // resize, rotate, retime or shorten a recording to make it fit.
            let recipe = &ready["conform"]["recipe"];
            let duration = seconds(index["frames"].as_u64().ok_or_else(unsupported)?, rate)?;
            if recipe["width"] != width
                || recipe["height"] != height
                || !recipe["source"]["geometry"].is_null()
                || recipe["duration"] != json!(duration)
                || (!index["audio"].is_null()
                    && (index["audio"]["continuous"] != true
                        || index["audio_policy"]["start"] != "aligned"))
            {
                return Err(unsupported());
            }
            let original = Asset {
                id: "footage".into(),
                path: relative.replace('\\', "/"),
                duration,
                identity: Some(registry::Identity {
                    sha256: identity["sha256"].as_str().expect("file hash").into(),
                    bytes: identity["bytes"].as_u64().expect("file size"),
                }),
                metadata: Default::default(),
                decode: None,
                provenance: None,
                proxy: None,
            };
            crate::converted::bind(&project, original, root)?
        };
        asset.id = "footage".into();
        (project, asset)
    };
    let duration = asset.duration;
    project.assets.push(asset);
    project.clips.push(Clip {
        id: "original".into(),
        asset_id: Some("footage".into()),
        gap: false,
        source_in: Time::ZERO,
        duration,
    });
    project.validate()?;
    Ok(project)
}

// Only undo the decoder's 2x2 chroma expansion when the edit leaves
// the source grid intact. Other layouts keep the ordinary export filter.
fn source_blocks(project: &Project, root: &Path) -> Result<bool> {
    let [asset] = project.assets.as_slice() else {
        return Ok(false);
    };
    if project.tracks.is_some() || project.working_context().is_some() {
        return Ok(false);
    }
    match &asset.decode {
        Some(Decode::Direct { .. }) => Ok(true),
        Some(Decode::Converted { recipe }) if recipe.source.geometry.is_none() => {
            let path = media::project_file(Path::new(&asset.path), root)?;
            let metadata = media::probe(&path)?;
            Ok(metadata["streams"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|s| s["codec_type"] == "video")
                .is_some_and(|v| {
                    v["width"] == project.width
                        && v["height"] == project.height
                        && matches!(
                            v["pix_fmt"].as_str(),
                            Some("yuv420p" | "yuvj420p" | "yuv420p10le")
                        )
                }))
        }
        _ => Ok(false),
    }
}

fn matches_file(path: &Path, digest: &Value) -> Result<()> {
    if fs::symlink_metadata(path).is_ok_and(|m| m.is_file())
        && digest.as_str().is_some()
        && media::file_hash(path).ok().as_deref() == digest.as_str()
    {
        return Ok(());
    }
    Err(error(
        "OUTPUT_CHANGED",
        format!(
            "{} changed or is missing. Retry the same edit with a fresh output name.",
            path.display()
        ),
    ))
}

// For short sequential edits, compare an independent decoder pass directly
// with the selected source slices. No filter graph or re-encoding here.
fn decoded(path: &Path, bytes: usize, audio: bool) -> Result<Vec<u8>> {
    let mut args = [
        "-v",
        "error",
        "-nostdin",
        "-threads",
        "2",
        "-protocol_whitelist",
        "file,pipe",
        "-i",
    ]
    .map(String::from)
    .to_vec();
    args.push(path.to_string_lossy().into_owned());
    if audio {
        args.extend(["-map", "0:a:0", "-f", "s16le", "pipe:1"].map(String::from));
    } else {
        args.extend(
            [
                "-map",
                "0:v:0",
                "-fps_mode",
                "passthrough",
                "-pix_fmt",
                "rgb24",
                "-f",
                "rawvideo",
                "pipe:1",
            ]
            .map(String::from),
        );
    }
    let mut reader = media::StreamReader::spawn(
        &media::tool("ffmpeg"),
        &args,
        std::time::Duration::from_secs(30),
    )?;
    let mut data = vec![0; bytes];
    reader.read_exact(&mut data)?;
    reader.finish()?;
    Ok(data)
}

fn compare_delivery(
    project: &Project,
    plan: &render::Plan,
    movie: &Path,
    png: &Path,
    index: u64,
) -> Result<Value> {
    let [source] = plan.sources.as_slice() else {
        return Ok(json!({"compared":false,"reason":"Requires one reference source"}));
    };
    if project.tracks.is_some()
        || project.preview_scale.is_some()
        || project.working_space.is_some()
        || project.clips.iter().any(|c| c.gap)
        || source.conversion.is_some()
        || project.assets.iter().any(Asset::direct)
    {
        return Ok(
            json!({"compared":false,"reason":"Requires full-resolution sequential FFV1/PCM clips"}),
        );
    }
    let stride = u64::from(project.width) * u64::from(project.height) * 3;
    let space = source
        .frames
        .saturating_add(plan.frames)
        .saturating_mul(stride)
        .saturating_add(
            source
                .samples
                .saturating_add(plan.samples)
                .saturating_mul(4),
        );
    if space > 128 * 1024 * 1024 {
        return Ok(
            json!({"compared":false,"reason":"Source and export exceed 128 MiB of decoded RGB and PCM"}),
        );
    }
    let mismatch = || {
        error(
            "RENDER_VALIDATION_FAILED",
            "Decoded pixels, preview or audio differ from the saved ranges. Inspect the recording and job.",
        )
    };
    let clock = Time::new(48000, 1)?;
    for (audio, rate, step, source_units, units) in [
        (
            false,
            project.frame_rate,
            stride,
            source.frames,
            plan.frames,
        ),
        (true, clock, 4, source.samples, plan.samples),
    ] {
        let original = decoded(&source.path, (step * source_units) as usize, audio)?;
        let delivery = decoded(movie, (step * units) as usize, audio)?;
        let mut rest = delivery.as_slice();
        for clip in &project.clips {
            let start = clip.source_in.units(rate)?;
            let count = clip.duration.units(rate)?;
            if start > source_units || count > source_units - start {
                return Err(mismatch());
            }
            let selection = &original[(start * step) as usize..((start + count) * step) as usize];
            rest = rest.strip_prefix(selection).ok_or_else(mismatch)?;
        }
        if !rest.is_empty() {
            return Err(mismatch());
        }
        if !audio {
            let pixels = decoded(png, stride as usize, false)?;
            if index >= units
                || pixels != delivery[(index * stride) as usize..((index + 1) * stride) as usize]
            {
                return Err(mismatch());
            }
        }
    }
    source.verify(&media::Uncontrolled)?;
    Ok(
        json!({"compared":true,"rgb_frames":plan.frames,"pcm_stereo_pairs":plan.samples,"preview_matches_frame":index}),
    )
}

impl Edit {
    // A name guard permits moves only. Resolve against the current snapshot,
    // or the original parent on retry. mutate still compares the exact revision
    // inside its transaction and checks the stored operation digest on replay.
    fn for_reorder(&self, names: &[String]) -> Result<Project> {
        if names.is_empty() || self.edits.iter().any(|c| !c.move_only()) {
            return Err(invalid(
                "expected_order needs all current names and moves only. Pin expected_revision for a trim.",
            ));
        }
        let revision = match store::receipt(&self.store_root, &self.project_id, &self.request_id) {
            Ok(receipt) => Some(receipt.parent_revision.ok_or_else(|| {
                invalid("This request_id belongs to project creation. Use a new request_id.")
            })?),
            Err(e) if e.code == "REQUEST_NOT_FOUND" => None,
            Err(e) => return Err(e),
        };
        let original = store::get(&self.store_root, &self.project_id, revision)?;
        if original.tracks.is_some() || !original.clips.iter().map(|c| &c.id).eq(names) {
            return Err(invalid(
                "expected_order must match all saved sequential clips before moving. Check session.get or the original request on retry.",
            ).with_path("expected_order").with_detail(json!({"revision":original.revision,
                "clip_count":original.clips.len(),"first_names":original.clips.iter().take(16).map(|c| &c.id).collect::<Vec<_>>()})));
        }
        Ok(original)
    }

    fn operations(&self, rate: Time) -> Result<Vec<Operation>> {
        use crate::At;
        if self.edits.is_empty() || self.edits.len() > 1000 {
            return Err(invalid("Supply 1 to 1000 named edits"));
        }
        let mut result = vec![];
        if self.path.is_some() {
            result.push(Operation::Remove {
                clip_id: "original".into(),
            });
        }
        for (i, cut) in self.edits.iter().enumerate() {
            let clip_id = cut.target.clone();
            if !cut.move_only() {
                let (source_in, duration) = cut.range(rate).under(|| format!("edits[{i}]"))?;
                if self.path.is_some() {
                    result.push(Operation::Append {
                        clip: Clip {
                            id: clip_id.clone(),
                            asset_id: Some("footage".into()),
                            gap: false,
                            source_in,
                            duration,
                        },
                    });
                } else {
                    result.push(Operation::Trim {
                        clip_id: clip_id.clone(),
                        source_in,
                        duration,
                    });
                }
            }
            if let Some(to_index) = cut.to_index {
                if self.path.is_some() {
                    return Err(invalid(
                        "Give initial clips in playback order. to_index is for revisions",
                    ));
                }
                result.push(Operation::Move { clip_id, to_index });
            }
        }
        Ok(result)
    }

    pub fn run(self) -> Result<Value> {
        if self.request_id.trim().is_empty() || self.request_id.len() > 128 {
            return Err(invalid("request_id needs 1 to 128 bytes"));
        }
        let wait = self.wait_seconds.unwrap_or(10);
        if !(1..=120).contains(&wait) {
            return Err(invalid("wait_seconds must be 1 to 120"));
        }
        let extension = match self.output.extension().and_then(|v| v.to_str()) {
            Some(ext @ ("mkv" | "mp4")) => ext,
            _ => return Err(invalid("output must end in .mkv or .mp4")),
        };
        let original = match (&self.path, self.expected_revision, &self.expected_order) {
            (Some(path), None, None) => {
                recording(&self.project_id, path, &self.input_root, extension == "mp4")?
            }
            (None, Some(rev), None) => store::get(&self.store_root, &self.project_id, Some(rev))?,
            (None, None, Some(names)) => self.for_reorder(names)?,
            _ => {
                return Err(invalid(
                    "Give exactly one of path for import, expected_revision for saved clips, or expected_order for moves only",
                ));
            }
        };
        let rate = original.frame_rate;
        // Revisions skip recording(), and only the indexed clock can
        // establish the required H.264 level. Check before normalization.
        if extension == "mp4" {
            delivery::H264::default().validate(original.width, original.height, rate)?;
        }
        let ops = self.operations(rate)?;
        let edited = original.apply(original.revision, ops.clone())?;
        let duration = edited.duration()?;
        let frames = duration.units(rate)?;
        if self.expect_frames.is_some_and(|n| n != frames) {
            return Err(error(
                "FRAME_COUNT_MISMATCH",
                format!(
                    "Edit has {frames} frames. Check the source ranges or change expect_frames."
                ),
            ));
        }
        if self.preview_frame >= frames {
            return Err(invalid(
                "preview_frame must be inside the edited timeline, counting from 0",
            ));
        }
        let replay = store::receipt(&self.store_root, &self.project_id, &self.request_id).is_ok();
        let png = self.output.with_extension("png");
        // Check containment even when a previous delivery already exists.
        for (dest, ext) in [(&self.output, extension), (&png, "png")] {
            match render::destination_extension(dest, &self.output_root, ext) {
                Ok(_) => {}
                Err(e) if e.code == "OUTPUT_EXISTS" && replay => {}
                Err(e) => return Err(e),
            }
        }
        let staging =
            scene::Scratch::new(&render::output_folder(&self.output, &self.output_root)?)?;
        if edited
            .assets
            .iter()
            .any(|a| matches!(a.decode, Some(Decode::Converted { .. })))
        {
            crate::converted::prepare(&edited, &self.input_root)?;
        }
        // Preflight the exact delivery settings against a fresh destination,
        // including on retries where the real output may already be present.
        let mut export = None;
        let plan = if extension == "mp4" {
            let mut args = json!({"project":edited, "input_root":self.input_root,
                "output_root":self.output_root,"output":staging.0.join("output.mp4"),
                "profile":"h264_aac","streams":"audio_video",
                "input_transfer":edited.transfer.unwrap_or(crate::color::Transfer::Bt709)});
            if source_blocks(&edited, &self.input_root)? {
                args["h264"] = json!(delivery::H264 {
                    chroma_filter: delivery::ChromaFilter::Block2x2,
                    ..delivery::H264::default()
                });
            }
            let plan = serde_json::from_value::<delivery::Export>(args.clone())?.plan()?;
            args["command"] = json!("export.run");
            args["output"] = json!(self.output);
            export = Some(args);
            plan
        } else {
            render::plan(
                &edited,
                &self.input_root,
                &self.output_root,
                &staging.0.join("output.mkv"),
            )?
        };
        let still = staging.0.join("frame.png");
        let picture = preview::frame(
            &edited,
            &self.input_root,
            &self.output_root,
            &still,
            seconds(self.preview_frame, rate)?,
        )?;
        if png.try_exists()? {
            matches_file(&png, &picture["sha256"])?;
        }

        if self.path.is_some() {
            let import_id = format!(
                "footage-{:x}",
                Sha256::digest(serde_json::to_vec(&original)?)
            );
            if import_id == self.request_id {
                return Err(invalid("Choose a separate edit request_id"));
            }
            store::create(&self.store_root, original.clone(), &import_id)?;
        }
        let saved = store::mutate(
            &self.store_root,
            &self.project_id,
            &self.request_id,
            original.revision,
            store::Mutation::Apply { operations: ops },
        )?;
        let recover = |e: crate::Error| {
            e.with_detail(json!({"edit_committed":true,"project_id":self.project_id,
            "revision":saved.revision,"request_id":self.request_id,
            "next":"Retry the same request. Use a fresh output filename for changed files or a failed job."}))
        };
        let pinned = store::get(&self.store_root, &self.project_id, Some(saved.revision))
            .map_err(recover)?;
        if pinned != edited
            || store::get(&self.store_root, &self.project_id, Some(original.revision))
                .map_err(recover)?
                != original
        {
            return Err(recover(error(
                "REVISION_CONFLICT",
                "Saved edit differs from preview. Check session.receipt.",
            )));
        }
        if png.try_exists()? {
            matches_file(&png, &picture["sha256"]).map_err(recover)?;
        } else {
            media::publish(&still, &png).map_err(recover)?;
        }
        let key = serde_json::to_vec(&(
            "footage.edit",
            &self.store_root,
            &self.project_id,
            &self.request_id,
            &self.output,
        ))?;
        let job_request = format!("{:x}", Sha256::digest(key));
        let ticket = if let Some(args) = export {
            // The preflight snapshot was just checked against the saved revision.
            match jobs::start_command(&self.job_root, &job_request, args.clone()) {
                // A job created before the block filter was introduced still
                // belongs to its original payload. Only an exact replay can match.
                Err(e)
                    if replay && e.code == "REQUEST_ID_CONFLICT" && args.get("h264").is_some() =>
                {
                    let mut previous = args;
                    previous
                        .as_object_mut()
                        .expect("export request")
                        .remove("h264");
                    jobs::start_command(&self.job_root, &job_request, previous)
                }
                result => result,
            }
        } else {
            jobs::start(
                &self.job_root,
                &job_request,
                jobs::RenderRequest {
                    project: pinned,
                    input_root: self.input_root,
                    output_root: self.output_root,
                    output: self.output.clone(),
                    retry: None,
                },
            )
        }
        .map_err(recover)?;
        let id = ticket["job_id"]
            .as_str()
            .ok_or_else(|| recover(invalid("Missing job ticket")))?;
        let state = jobs::wait(&self.job_root, id, wait).map_err(recover)?;
        let head = store::get(&self.store_root, &self.project_id, None)
            .map_err(recover)?
            .revision;
        let mut result = json!({"project_id":self.project_id,"revision":saved.revision,"current_revision":head,
            "request_id":self.request_id,"changes":self.edits,"frame_rate":rate,"frames":frames,"samples":plan.samples,
            "reopened_revisions":[original.revision, saved.revision],
            "preview":png,"preview_frame":self.preview_frame,"job_id":id,"status":state["status"]});
        if head != saved.revision {
            result["warning"] = json!("Historical export. Review current_revision before editing.");
        }
        if state["status"] == "completed" {
            let receipt = &state["result"];
            matches_file(&self.output, &receipt["sha256"]).map_err(recover)?;
            matches_file(&png, &picture["sha256"]).map_err(recover)?;
            result["size"] = json!([edited.width, edited.height]);
            if extension == "mp4" {
                // Completed export.run jobs checked the decoded profile, tags
                // and presentation clock. Keep this visible in the shell too.
                result["checked"] = json!(format!("H.264 High, BT.709, AAC LC, {duration}s"));
                result["decoded_check"] = json!({"compared":false,
                    "reason":"Lossy MP4. Export checks decoded streams and timing, not pixel or sample equality.",
                    "decoded_audio_samples":receipt["verification"]["decoded_audio_samples"],
                    "audio_tail_padding_samples":receipt["verification"]["audio_tail_padding_samples"]});
                result["profile"] = json!({"video":"H.264","crf":receipt["video"]["crf"],
                    "chroma_filter":receipt["video"]["chroma_filter"],
                    "audio":"AAC","aac_bitrate":receipt["audio"]["bitrate"],
                    "sample_rate":48000,"channels":2,"transfer":receipt["video"]["transfer"]});
            } else {
                let proof =
                    compare_delivery(&edited, &plan, &self.output, &png, self.preview_frame)
                        .map_err(recover)?;
                if proof["compared"] == true {
                    matches_file(&self.output, &receipt["sha256"]).map_err(recover)?;
                    matches_file(&png, &picture["sha256"]).map_err(recover)?;
                }
                result["decoded_check"] = proof;
                result["profile"] =
                    json!({"video":"FFV1","audio":"PCM s16le","sample_rate":48000,"channels":2});
            }
            if edited.clips.len() <= 16 {
                if let Some(ranges) = proof_ranges(&edited) {
                    result["ranges"] = json!(ranges);
                }
                result["order"] = json!(edited.clips.iter().map(|c| &c.id).collect::<Vec<_>>());
                result["previous_order"] =
                    json!(original.clips.iter().map(|c| &c.id).collect::<Vec<_>>());
            }
            result["output"] = json!(self.output);
            result["sha256"] = receipt["sha256"].clone();
        } else if state["finished"] == true {
            return Err(error("EXPORT_FAILED","Edit saved. Inspect the failed job and retry with a fresh output name.")
                .with_detail(json!({"edit_committed":true,"revision":saved.revision,"job_id":id,"error":state["error"]})));
        } else {
            result["next"] = json!({"command":"job.wait","job_id":id,"timeout_seconds":30});
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shell(args: &str) -> Edit {
        let args: Vec<_> = args.split_whitespace().map(Into::into).collect();
        let mut request = cli(&args).unwrap();
        request.as_object_mut().unwrap().remove("command");
        for root in ["input_root", "output_root", "store_root", "job_root"] {
            request[root] = json!(".");
        }
        serde_json::from_value(request).unwrap()
    }

    #[test]
    fn keep_uses_exact_half_open_source_times_on_import_and_revision() {
        let rate = Time::new(25, 1).unwrap();
        let a = shell("show --from a.mkv --keep intro 0.2 3/5 --out first.mkv");
        let b = shell("show --from a.mkv --keep intro 1/5 0.60 --out again.mkv");
        assert_eq!(a.request_id, b.request_id);
        for (seconds, frames) in [
            (
                a,
                shell("show --from a.mkv --clip intro 5 10 --out first.mkv"),
            ),
            (
                shell("show --rev 1 --keep intro 0.24 0.6 --out next.mkv"),
                shell("show --rev 1 --trim intro 6 9 --out next.mkv"),
            ),
        ] {
            assert_eq!(
                json!(seconds.operations(rate).unwrap()),
                json!(frames.operations(rate).unwrap())
            );
        }
    }

    #[test]
    fn keep_rejects_partial_mixed_reversed_and_unaligned_ranges() {
        let mut edit = shell("show --rev 1 --keep intro 0 1 --out next.mkv");
        for mut cut in [
            json!({"start":0}),
            json!({"end":1,"to_index":0}),
            json!({"start":0,"end":1,"start_frame":0,"frames":25}),
            json!({"start":1,"end":1}),
            json!({"start":2,"end":1}),
        ] {
            cut["target"] = json!("intro");
            edit.edits = vec![serde_json::from_value(cut).unwrap()];
            let err = edit.operations(Time::new(25, 1).unwrap()).unwrap_err();
            assert_eq!(err.code, "INVALID_ARGUMENT");
        }
        for (num, den, end) in [(25, 1, "0.01"), (30_000, 1001, "1001/30000")] {
            let rate = Time::new(num, den).unwrap();
            let edit = shell(&format!("show --rev 1 --keep intro 0 {end} --out next.mkv"));
            let err = edit.operations(rate).unwrap_err();
            assert_eq!(err.code, "UNALIGNED_TIME");
            assert_eq!(err.path.as_deref(), Some("edits[0].end"));
        }
    }
}
