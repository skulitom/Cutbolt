//! A short path over sequential clips, saved operations, exact preview and the render queue.
//! The edit and its exports are separate commits. An immutable edit can be delivered again
//! under a fresh output name. Neither a replay nor an old file is proof of a current delivery.
use crate::{
    Result, error, jobs, media,
    model::{Asset, Clip, Operation, Project},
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
    /// New project only. A reference FFV1/PCM MKV inside input_root.
    pub path: Option<PathBuf>,
    /// Pin a saved version for any revision, including trims. Use 1 directly
    /// to change the first cut. A stale version cannot overwrite later work.
    pub expected_revision: Option<u64>,
    /// Reorder only. Instead of expected_revision, give all existing clip
    /// names in their current order. Keeps the current ranges intact.
    pub expected_order: Option<Vec<String>>,
    /// Initial named ranges in playback order. On revision, reorder by target
    /// and to_index, or trim by target, start_frame and frames.
    pub edits: Vec<Cut>,
    /// Require this exact frame count before saving.
    pub expect_frames: Option<u64>,
    /// Zero-based frame in the new timeline. Defaults to zero.
    #[serde(default)]
    pub preview_frame: u64,
    /// Fresh .mkv destination. The preview uses the same stem and .png.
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
    /// Reorder a saved clip by name. Zero puts it first. Omit start_frame
    /// and frames to preserve its range, or supply both to trim then move.
    #[serde(skip_serializing_if = "Option::is_none")]
    to_index: Option<usize>,
}

pub fn help(usage: &str) -> Value {
    json!({"usage":usage,"requests":"One JSON object on stdin or in a request file. Use --workspace with an existing absolute directory. Use capabilities for commands and schema for fields.",
        "cli":["cutbolt cut demo --from video.mkv --clip intro 0 10 --clip detail 15 10 --out one.mkv",
               "cutbolt cut demo --rev 1 --move detail 0 --out two.mkv",
               "cutbolt cut demo --rev 2 --trim intro 1 9 --out three.mkv"],
        "check":"cut PROJECT works here by default. New cut: --from FILE with --clip NAME START COUNT for each range. This creates revision 1. Revision only: --rev 1 --move NAME INDEX reopens it directly, preserving ranges. Do not combine --from and --rev. Each call checks history and reports ranges. For short direct cuts decoded_check compares all frames, audio samples and the PNG against the source.",
        "footage":"footage.edit cuts, reorders or trims by clip name. Each call saves history, a sibling PNG preview and a lossless MKV from reference FFV1/PCM. If pending, job.wait with job_id. Frame and position indices start at zero.",
        "example":{"command":"footage.edit","project_id":"demo","request_id":"cut","path":"source.mkv",
          "edits":[{"target":"intro","start_frame":0,"frames":10},{"target":"detail","start_frame":15,"frames":10}],"expect_frames":20,"output":"first.mkv"},
        "revise":{"command":"footage.edit","project_id":"demo","expected_revision":1,"request_id":"reorder",
          "edits":[{"target":"detail","to_index":0}],"expect_frames":20,"output":"next.mkv"},
        "trim":{"command":"footage.edit","project_id":"demo","expected_revision":2,"request_id":"shorter",
          "edits":[{"target":"intro","start_frame":1,"frames":9}],"output":"short.mkv"},
        "saved":"To revise the first cut, use expected_revision 1 directly without session.get. A mismatch stops the edit. For moves only, expected_order with all current names also works. Omit ranges to preserve them.",
        "history":"session.history with project_id shows revisions. session.undo takes project_id, expected_revision and a new request_id. Retry identical edits with the same request_id."})
}

fn invalid(message: &str) -> crate::Error {
    error("INVALID_ARGUMENT", message)
}

/// Translate a short shell invocation into the same checked request as JSON.
pub fn cli(args: &[std::ffi::OsString]) -> Result<Value> {
    let usage = || {
        invalid(
            "Use cut PROJECT (--from FILE --clip NAME START COUNT ... | --rev N --move NAME INDEX | --rev N --trim NAME START COUNT) --out FILE.mkv. Indices start at 0.",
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

fn reference(id: &str, file: &Path, root: &Path) -> Result<Project> {
    let path = media::allowed_file(file, root)?;
    let info = media::probe(&path)?;
    let stream = info["streams"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|s| s["codec_type"] == "video")
        .ok_or_else(|| invalid("No video stream. Choose a reference FFV1/PCM MKV"))?;
    let rate = crate::cut_review::rate(stream)
        .ok_or_else(|| invalid("Expected a constant video frame rate"))?;
    let dimension = |key: &str| {
        stream[key]
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(|| invalid("Missing video dimensions"))
    };
    let mut project = Project::new(
        id.to_owned(),
        dimension("width")?,
        dimension("height")?,
        rate,
    )?;
    let source = render::inspect_reference_at(
        &path,
        project.width,
        project.height,
        rate,
        &media::Uncontrolled,
    )?;
    let duration = seconds(source.frames, rate)?;
    let relative = path
        .strip_prefix(root.canonicalize()?)
        .ok()
        .and_then(Path::to_str)
        .ok_or_else(|| invalid("Source needs a relative UTF-8 path inside input_root"))?;
    project.assets.push(Asset {
        id: "footage".into(),
        path: relative.replace('\\', "/"),
        duration,
        identity: Some(registry::Identity {
            sha256: source.sha256,
            bytes: fs::metadata(&path)?.len(),
        }),
        metadata: Default::default(),
        decode: None,
        provenance: None,
        proxy: None,
    });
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
    {
        return Ok(
            json!({"compared":false,"reason":"Requires direct full-resolution sequential clips"}),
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
        if names.is_empty()
            || self
                .edits
                .iter()
                .any(|c| c.to_index.is_none() || c.start_frame.is_some() || c.frames.is_some())
        {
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
        if self.edits.is_empty() || self.edits.len() > 1000 {
            return Err(invalid("Supply 1 to 1000 named edits"));
        }
        let mut result = vec![];
        if self.path.is_some() {
            result.push(Operation::Remove {
                clip_id: "original".into(),
            });
        }
        for cut in &self.edits {
            let clip_id = cut.target.clone();
            match (cut.start_frame, cut.frames) {
                (Some(start), Some(length)) if length > 0 => {
                    let source_in = seconds(start, rate)?;
                    let duration = seconds(length, rate)?;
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
                (None, None) if self.path.is_none() && cut.to_index.is_some() => {}
                _ => {
                    return Err(invalid(
                        "Pair start_frame with a positive frames count, or move a saved clip by to_index",
                    ));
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
        let original = match (&self.path, self.expected_revision, &self.expected_order) {
            (Some(path), None, None) => reference(&self.project_id, path, &self.input_root)?,
            (None, Some(rev), None) => store::get(&self.store_root, &self.project_id, Some(rev))?,
            (None, None, Some(names)) => self.for_reorder(names)?,
            _ => {
                return Err(invalid(
                    "Give exactly one of path for import, expected_revision for saved clips, or expected_order for moves only",
                ));
            }
        };
        let rate = original.frame_rate;
        let ops = self.operations(rate)?;
        let edited = original.apply(original.revision, ops.clone())?;
        let frames = edited.duration()?.units(rate)?;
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
        for (dest, ext) in [(&self.output, "mkv"), (&png, "png")] {
            if dest.extension().and_then(|v| v.to_str()) != Some(ext) {
                return Err(invalid("output must end in .mkv"));
            }
            match render::destination_extension(dest, &self.output_root, ext) {
                Ok(_) => {}
                Err(e) if e.code == "OUTPUT_EXISTS" && replay => {}
                Err(e) => return Err(e),
            }
        }
        let staging =
            scene::Scratch::new(&render::output_folder(&self.output, &self.output_root)?)?;
        let plan = render::plan(
            &edited,
            &self.input_root,
            &self.output_root,
            &staging.0.join("output.mkv"),
        )?;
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
        let ticket = jobs::start(
            &self.job_root,
            &format!("{:x}", Sha256::digest(key)),
            jobs::RenderRequest {
                project: pinned,
                input_root: self.input_root,
                output_root: self.output_root,
                output: self.output.clone(),
                retry: None,
            },
        )
        .map_err(recover)?;
        let id = ticket["job_id"]
            .as_str()
            .ok_or_else(|| recover(invalid("Missing job ticket")))?;
        let state = jobs::wait(&self.job_root, id, 10).map_err(recover)?;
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
            let proof = compare_delivery(&edited, &plan, &self.output, &png, self.preview_frame)
                .map_err(recover)?;
            if proof["compared"] == true {
                matches_file(&self.output, &receipt["sha256"]).map_err(recover)?;
                matches_file(&png, &picture["sha256"]).map_err(recover)?;
            }
            result["decoded_check"] = proof;
            result["size"] = json!([edited.width, edited.height]);
            result["profile"] =
                json!({"video":"FFV1","audio":"PCM s16le","sample_rate":48000,"channels":2});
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
