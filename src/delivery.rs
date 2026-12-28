//! Explicit range/stream export with verified reference and bounded delivery profiles.
use crate::{Result, color::Transfer, error, media, model::Project, render, time::Time};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const FPS: Time = Time { num: 25, den: 1 };
mod gif;
mod sequence;
mod settings;
mod stream;
pub use gif::{Gif, GifTiming};
pub use settings::{ChromaFilter, Compatibility, H264, RateControl};
/// Export profile: `reference` (FFV1/bgr0 and PCM16 `.mkv`, audio-only `.wav`), `h264_aac` (`.mp4` at the timeline's native rate, audio-only `.m4a`), `png_mov` (PNG RGB and optional PCM16 `.mov`), `png_sequence` (new `.frames` directory of numbered PNGs, manifest and optional WAV; Windows only), `gif` (animated `.gif`, video only, each frame's exact colors; a frame over 256 colors is refused).
#[derive(Clone, Copy, Debug, Serialize, Deserialize, schemars::JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Profile {
    Reference,
    H264Aac,
    PngMov,
    PngSequence,
    Gif,
}
/// Streams to write: `audio_video`, `video` or `audio` (48 kHz stereo); PNG profiles need video, and GIF takes `video` only.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, schemars::JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Streams {
    AudioVideo,
    Video,
    Audio,
}
impl Streams {
    fn video(self) -> bool {
        self != Self::Audio
    }
    fn audio(self) -> bool {
        self != Self::Video
    }
}
/// x264 slice threads (each frame is coded as up to this many slices) and scaler threads for
/// H.264 video. The count is fixed rather than taken from the host, so the encoded stream is the
/// stable with CPU-independent rate-control arithmetic; the scaler splits rows unchanged. x264's
/// frame threads would be faster, but with the VBV cap their rate control depends on when frames
/// arrive, and repeated exports of one timeline then differ.
const ENCODER_THREADS: u32 = 8;
/// AAC band cutoff at 320 kb/s, where the native encoder would otherwise code up to 22 kHz. On
/// heavily limited, treble-strong mixes those top two kilohertz moved decoded peaks (0.57 dB over
/// the mix on average over 31 such mixes, 0.25 dB with the cutoff), and their bits now code the
/// band below. At 192 and 256 kb/s the encoder narrows its band per frame from the bits it has,
/// and fixed cutoffs measured mixed, so those rates keep its choice.
const AAC_CUTOFF_HZ: u32 = 20000;
fn aac_cutoff(bitrate: u32) -> Option<u32> {
    (bitrate == 320000).then_some(AAC_CUTOFF_HZ)
}
impl Transfer {
    /// Convert packed RGB24 to limited-range BT.709 YUV 4:2:0.
    fn conversion(self, filter: ChromaFilter) -> String {
        // The indexed and conform decoders replicate one chroma pair across a
        // 2x2 block. Center the area kernel over those same four pixels so it
        // does not mix in adjacent blocks. The recovered samples keep their
        // original left chroma location in the bitstream.
        let (kernel, horizontal) = match filter {
            ChromaFilter::Bilinear => ("bilinear", 0),
            ChromaFilter::Block2x2 => ("area", 128),
        };
        let matrix = format!(
            "scale=in_range=pc:out_range=tv:out_color_matrix=bt709:out_h_chr_pos={horizontal}:out_v_chr_pos=128:flags={kernel}+accurate_rnd:threads={ENCODER_THREADS},format=yuv420p,setparams=range=limited:colorspace=bt709:color_primaries=bt709:color_trc=bt709"
        );
        match self {
            Self::Bt709 => matrix,
            Self::Srgb => {
                // Explicit public transfer equations; quantize the converted encoded RGB to 8 bits.
                let linear =
                    "if(lte(val/255,0.04045),val/255/12.92,pow((val/255+0.055)/1.055,2.4))";
                let transfer = format!(
                    "floor(255*if(lt({linear},0.018),4.5*{linear},1.099*pow({linear},0.45)-0.099)+0.5)"
                );
                format!("lutrgb=r='{transfer}':g='{transfer}':b='{transfer}',{matrix}")
            }
        }
    }
}
/// Half-open timeline interval to export; both values on project frame boundaries.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Range {
    /// Interval start in rational timeline seconds.
    pub start: Time,
    /// Interval length in rational seconds; 1 to 180000 frames, ending inside the timeline.
    pub duration: Time,
}
/// Export request for export.inspect and export.run: a timeline range in a declared profile, never overwriting.
#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Export {
    /// Project to export; original media is always used.
    #[schemars(with = "crate::reference::ProjectInput")]
    pub project: Project,
    /// Existing absolute directory that project media paths resolve against.
    pub input_root: PathBuf,
    /// Existing absolute directory that must contain `output`.
    pub output_root: PathBuf,
    /// Unused absolute output path inside `output_root`; extension must match the profile and streams.
    pub output: PathBuf,
    /// Output format profile.
    pub profile: Profile,
    /// Streams to include.
    pub streams: Streams,
    /// Timeline interval to export; omit or null for the whole timeline.
    #[serde(default)]
    pub range: Option<Range>,
    /// Transfer of the timeline's encoded RGB values for H.264 and PNG video: for H.264, `srgb` converts to BT.709 transfer first and `bt709` passes values unchanged; PNG keeps values and tags the choice. Omit to use the project's declared `transfer`; reference, GIF and audio-only exports take none.
    #[serde(default)]
    pub input_transfer: Option<Transfer>,
    /// H.264 encoder settings, only for `h264_aac` with video; omit for High profile CRF 18.
    #[serde(default)]
    pub h264: Option<H264>,
    /// AAC bitrate in bits/s, 192000, 256000 or 320000 (default); only for `h264_aac` with audio.
    #[serde(default)]
    pub aac_bitrate: Option<u32>,
    /// First image number for `png_sequence` only (default 0); all numbers must fit six digits.
    #[serde(default)]
    pub sequence_first: Option<u32>,
    /// GIF settings, only for the `gif` profile: `plays` (omit to loop endlessly) and `timing` (omit for exact 25 or 50 fps delays).
    #[serde(default)]
    pub gif: Option<Gif>,
}
struct Checked {
    project: Project,
    range: Range,
    output: PathBuf,
    reference: render::Plan,
}
/// MP4 video timescale with a whole number of ticks per frame: 512 per frame at integer rates
/// (12800 at 25 fps), and the rate's numerator at 1000/1001 rates.
fn timescale(rate: Time) -> u64 {
    if rate.den == 1 {
        rate.num * 512
    } else {
        rate.num
    }
}
fn invalid(message: &str) -> crate::Error {
    error("INVALID_EXPORT", message)
}
fn verification(message: &str) -> crate::Error {
    error("RENDER_VALIDATION_FAILED", message)
}
fn nonce() -> Result<String> {
    Ok(format!(
        "{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| error("CLOCK_ERROR", "Clock before epoch"))?
            .as_nanos()
    ))
}
impl Export {
    /// H.264 and PNG video convert or tag encoded values, so they need a transfer. GIF has no
    /// transfer tag and keeps the values, which viewers read as sRGB.
    fn color_needed(&self) -> bool {
        !matches!(self.profile, Profile::Reference | Profile::Gif) && self.streams.video()
    }
    /// Transfer applied to video: `input_transfer`, else the project's declaration; none for
    /// reference and audio-only exports. Validated by `selected`.
    fn transfer(&self) -> Option<Transfer> {
        self.input_transfer
            .or(self.project.transfer)
            .or(self.project.working_context().map(|c| c.transfer))
            .filter(|_| self.color_needed())
    }
    /// Working H.264 frames are encoded directly to BT.709 at their one final byte store.
    /// Legacy frames keep the existing byte transfer conversion in the encoder filter.
    fn working_delivery_transfer(&self) -> Option<Transfer> {
        self.project.working_context().map(|context| {
            if self.profile == Profile::H264Aac {
                Transfer::Bt709
            } else {
                context.transfer
            }
        })
    }
    fn encoder_transfer(&self) -> Option<Transfer> {
        self.working_delivery_transfer().or_else(|| self.transfer())
    }
    fn h264_conversion(&self) -> String {
        self.encoder_transfer()
            .expect("validated transfer")
            .conversion(self.h264.unwrap_or_default().chroma_filter)
    }
    fn extension(&self) -> &'static str {
        match (self.profile, self.streams) {
            (Profile::Reference, Streams::Audio) => "wav",
            (Profile::Reference, _) => "mkv",
            (Profile::H264Aac, Streams::Audio) => "m4a",
            (Profile::H264Aac, _) => "mp4",
            (Profile::PngMov, _) => "mov",
            (Profile::PngSequence, _) => "frames",
            (Profile::Gif, _) => "gif",
        }
    }
    fn selected(&self) -> Result<(Project, Range)> {
        self.project.validate()?;
        let rate = render::clock::rate(self.project.frame_rate)?;
        let total = self.project.duration()?.units(rate)?;
        let range = self.range.unwrap_or(Range {
            start: Time::ZERO,
            duration: self.project.duration()?,
        });
        let begin = range.start.units(rate)?;
        let count = range.duration.units(rate)?;
        if count == 0 || count > 180000 || begin as u128 + count as u128 > total as u128 {
            return Err(invalid(
                "Export range must contain 1..180000 whole frames inside the timeline",
            ));
        }
        if self.profile == Profile::Gif && self.streams != Streams::Video {
            return Err(invalid("GIF holds pictures only; pass streams: \"video\""));
        }
        if matches!(
            self.profile,
            Profile::PngMov | Profile::PngSequence | Profile::Gif
        ) && (!self.streams.video()
            || self.project.width > 4096
            || self.project.height > 4096
            || self.project.width as u64 * self.project.height as u64 > 8_847_360)
        {
            return Err(invalid(
                "PNG and GIF exports require video with dimensions at most 4096 and at most 8847360 pixels",
            ));
        }
        if self.profile == Profile::Gif {
            self.gif.unwrap_or_default().validate(rate)?;
        } else if self.gif.is_some() {
            return Err(invalid("gif settings require the gif profile"));
        }
        if self.profile == Profile::PngSequence {
            if !cfg!(any(windows, target_os = "linux")) {
                return Err(error(
                    "UNSUPPORTED_PLATFORM",
                    "Atomic image directory publication currently requires Windows or Linux",
                ));
            }
            let first = self.sequence_first.unwrap_or(0) as u64;
            if first + count > 1_000_000 {
                return Err(invalid("Sequence numbers must fit six decimal digits"));
            }
        } else if self.sequence_first.is_some() {
            return Err(invalid("sequence_first requires png_sequence output"));
        }
        if !self.color_needed() && self.input_transfer.is_some() {
            return Err(invalid(
                "Reference, GIF and audio-only exports keep encoded values; omit input_transfer",
            ));
        }
        if self.color_needed()
            && Transfer::declared(
                "INVALID_EXPORT",
                self.input_transfer,
                self.project
                    .transfer
                    .or(self.project.working_context().map(|c| c.transfer)),
            )?
            .is_none()
        {
            return Err(invalid(
                "H.264 and PNG video need the timeline's transfer: declare it once with the project.transfer operation, or pass input_transfer. bt709 keeps encoded values and suits most material; srgb converts from the sRGB curve first, darkening shadows in typical players",
            ));
        }
        if self.h264.is_some() && !(self.profile == Profile::H264Aac && self.streams.video()) {
            return Err(invalid("h264 settings require H.264 video output"));
        }
        if self.profile == Profile::H264Aac && self.streams.video() {
            self.h264.unwrap_or_default().validate(
                self.project.width,
                self.project.height,
                self.project.frame_rate,
            )?;
        }
        if let Some(bitrate) = self.aac_bitrate
            && (self.profile != Profile::H264Aac
                || !self.streams.audio()
                || ![192000, 256000, 320000].contains(&bitrate))
        {
            return Err(invalid(
                "aac_bitrate requires AAC output and must be 192000, 256000 or 320000",
            ));
        }
        let mut selected = self.project.clone();
        selected.frame_rate = rate;
        selected.preview_scale = None;
        Ok((selected, range))
    }
    /// Validate profile, range and sources before a saved edit is committed.
    pub(crate) fn plan(&self) -> Result<render::Plan> {
        Ok(self.check()?.reference)
    }
    fn check(&self) -> Result<Checked> {
        let (project, range) = self.selected()?;
        let output =
            render::destination_extension(&self.output, &self.output_root, self.extension())?;
        let parent = output.parent().expect("validated output parent");
        // Plan the lossless intermediate without creating it or exposing a random path in the report.
        // Audio-only exports never composite or encode video: their intermediate is a PCM WAV.
        let audio_only = self.streams == Streams::Audio;
        let virtual_output = parent.join(format!(
            ".cutbolt-export-plan-{}.{}",
            nonce()?,
            if audio_only { "wav" } else { "mkv" }
        ));
        let plan = if audio_only {
            render::plan_audio_range
        } else {
            render::plan_range
        };
        let mut reference = plan(
            &project,
            &self.input_root,
            parent,
            &virtual_output,
            range.start,
            range.duration,
        )?;
        reference.delivery_transfer(self.working_delivery_transfer());
        Ok(Checked {
            project,
            range,
            output,
            reference,
        })
    }
}
fn report(request: &Export, c: &Checked) -> Value {
    let mut report = json!({"profile":request.profile,"profile_version":if request.profile==Profile::H264Aac && request.streams.video(){4}else if request.profile==Profile::Gif{1}else if matches!(request.profile,Profile::PngMov|Profile::PngSequence) || c.project.frame_rate != FPS{3}else if request.h264.is_some() || request.aac_bitrate.is_some(){2}else{1},"streams":request.streams,"output":c.output,"range":c.range,"project_revision":c.project.revision,"source_quality":"original",
        "timeline_frames":c.reference.frames,"video_frames":if request.streams.video(){c.reference.frames}else{0},"audio_samples":if request.streams.audio(){c.reference.samples}else{0},
        "width":c.project.width,"height":c.project.height,"frame_rate":c.project.frame_rate,"input_transfer":request.transfer(),"sources":c.reference.sources,
        "video":if !request.streams.video(){Value::Null}else if request.profile==Profile::Gif{request.gif.unwrap_or_default().report(c.project.frame_rate,c.reference.frames)}else if request.profile==Profile::Reference{json!({"codec":"ffv1","pixel_format":"bgr0","color":"encoded_values_preserved"})}else if matches!(request.profile,Profile::PngMov|Profile::PngSequence){json!({"codec":"png","pixel_format":"rgb24","alpha":"opaque","color":"encoded_values_preserved","transfer":request.input_transfer})}else{request.h264.unwrap_or_default().video_report(c.project.width,c.project.height,c.project.frame_rate)},
        "audio":if !request.streams.audio(){Value::Null}else if request.profile!=Profile::H264Aac{json!({"codec":"pcm_s16le","sample_rate":48000,"channels":2,"decoded_tail_padding":0})}else{json!({"codec":"aac","profile":"LC","bitrate":request.aac_bitrate.unwrap_or(320000),"coder":"twoloop","noise_substitution":false,"cutoff_hz":aac_cutoff(request.aac_bitrate.unwrap_or(320000)),"sample_rate":48000,"channels":2,"presentation_samples":c.reference.samples,"decoder_tail_padding":"reported_separately_0_to_1023_samples"})},
        "encoder_passes":if request.profile==Profile::Reference{0}else if request.streams.video() && request.h264.unwrap_or_default().rate_control.two_pass(){2}else{1},
        "container":match request.profile { Profile::H264Aac=>"mp4",Profile::PngMov=>"mov",Profile::PngSequence=>"numbered_png_and_manifest",Profile::Gif=>"gif",Profile::Reference=>if request.streams==Streams::Audio{"wav"}else{"matroska"}},"sequence_first":if request.profile==Profile::PngSequence{Some(request.sequence_first.unwrap_or(0))}else{None}});
    if let Some(context) = c
        .project
        .working_context()
        .filter(|_| request.streams.video())
    {
        report["working_context"] = json!(context);
        report["delivery_transfer"] = json!(request.working_delivery_transfer());
        report["delivery_dither"] = json!("ordered_8x8");
    }
    report
}
pub fn inspect(request: &Export) -> Result<Value> {
    let c = request.check()?;
    Ok(report(request, &c))
}
struct Scratch(PathBuf);
impl Scratch {
    fn new(parent: &Path) -> Result<Self> {
        let path = parent.join(format!(".cutbolt-export-{}", nonce()?));
        fs::create_dir(&path)?;
        Ok(Self(path))
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        for name in [
            "reference.mkv",
            "reference.wav",
            "encoded.mkv",
            "encoded.mp4",
            "encoded.m4a",
            "encoded.wav",
            "encoded.mov",
            "encoded.gif",
            "decoded.pcm",
            "reference.pcm",
            "timeline.pcm",
            "rate-control-0.log",
            "rate-control-0.log.mbtree",
            "rate-control-0.log.temp",
            "rate-control-0.log.mbtree.temp",
        ] {
            let _ = fs::remove_file(self.0.join(name));
        }
        let _ = fs::remove_dir(&self.0);
    }
}
fn arguments(
    request: &Export,
    input: &Path,
    output: &Path,
    pass: Option<u8>,
    scratch: &Path,
) -> Vec<String> {
    let mut args: Vec<String> = [
        "-hide_banner",
        "-v",
        "error",
        "-xerror",
        "-nostdin",
        "-n",
        "-protocol_whitelist",
        "file,pipe",
        "-i",
    ]
    .map(str::to_owned)
    .to_vec();
    args.push(input.to_string_lossy().into_owned());
    args.extend(
        [
            "-map_metadata",
            "-1",
            "-map_chapters",
            "-1",
            "-filter_threads",
            "1",
        ]
        .map(str::to_owned),
    );
    if request.streams.video() {
        args.extend(["-map", "0:v:0"].map(str::to_owned));
    } else {
        args.push("-vn".into());
    }
    if request.streams.audio() && pass != Some(1) {
        args.extend(["-map", "0:a:0"].map(str::to_owned));
    } else {
        args.push("-an".into());
    }
    if request.profile == Profile::Reference {
        args.extend(
            [
                "-c",
                "copy",
                "-f",
                if request.streams == Streams::Audio {
                    "wav"
                } else {
                    "matroska"
                },
            ]
            .map(str::to_owned),
        );
    } else if request.profile == Profile::PngMov {
        let rate = render::clock::rate(request.project.frame_rate).expect("validated native rate");
        args.extend([
            "-vf".into(),
            format!("settb={}/{},setpts=N", rate.den, rate.num),
            "-r".into(),
            format!("{}/{}", rate.num, rate.den),
            "-enc_time_base:v".into(),
            format!("{}/{}", rate.den, rate.num),
            "-fps_mode".into(),
            "cfr".into(),
            "-c:v".into(),
            "png".into(),
            "-pix_fmt".into(),
            "rgb24".into(),
            "-threads".into(),
            "1".into(),
            "-c:a".into(),
            "pcm_s16le".into(),
            "-color_range".into(),
            "pc".into(),
            "-colorspace".into(),
            "rgb".into(),
            "-color_primaries".into(),
            "bt709".into(),
            "-color_trc".into(),
            request.transfer().expect("validated transfer").tag().into(),
            "-movflags".into(),
            "+faststart+write_colr".into(),
            "-movie_timescale".into(),
            "48000".into(),
            "-video_track_timescale".into(),
            rate.num.to_string(),
            "-f".into(),
            "mov".into(),
        ]);
    } else {
        if request.streams.video() {
            args.extend([
                "-vf".into(),
                format!("format=rgb24,{}", request.h264_conversion()),
            ]);
        }
        args.extend(h264_options(request, pass, scratch, output));
        return args;
    }
    args.push(output.to_string_lossy().into_owned());
    args
}
/// Encoder and container options of an H.264/AAC output after its stream maps, ending with the
/// output: MP4, or nothing for a two-pass encode's first pass.
fn h264_options(request: &Export, pass: Option<u8>, scratch: &Path, output: &Path) -> Vec<String> {
    let mut args = Vec::new();
    if request.streams.video() {
        args.extend(
            [
                "-c:v",
                "libx264",
                "-preset",
                "medium",
                "-g",
                &settings::gop(request.project.frame_rate).to_string(),
                "-keyint_min",
                &(settings::gop(request.project.frame_rate) / 2).to_string(),
                "-sc_threshold",
                "0",
                "-pix_fmt",
                "yuv420p",
                "-color_range",
                "tv",
                "-colorspace",
                "bt709",
                "-color_primaries",
                "bt709",
                "-color_trc",
                "bt709",
                "-chroma_sample_location",
                "left",
                "-threads",
                &ENCODER_THREADS.to_string(),
                "-thread_type",
                "slice",
                "-x264-params",
                "cpu-independent=1",
            ]
            .map(str::to_owned),
        );
        let h264 = request.h264.unwrap_or_default();
        let level = h264
            .compatibility
            .level(
                request.project.width,
                request.project.height,
                request.project.frame_rate,
            )
            .expect("validated level");
        h264.arguments(&mut args, pass, scratch, level.0);
    }
    if request.streams.audio() && pass != Some(1) {
        // Noise substitution stays off: on percussive onsets and strong high bands it decodes as
        // bursts several dB above the input (measured up to +8 dB, with clipping), which no
        // limiter ceiling can absorb. Real mixes also decode closer to the input without it.
        args.extend(
            [
                "-c:a",
                "aac",
                "-profile:a",
                "aac_low",
                "-aac_coder",
                "twoloop",
                "-aac_pns",
                "0",
                "-ar",
                "48000",
                "-ac",
                "2",
            ]
            .map(str::to_owned),
        );
        let bitrate = request.aac_bitrate.unwrap_or(320000);
        args.extend(["-b:a".into(), bitrate.to_string()]);
        if let Some(cutoff) = aac_cutoff(bitrate) {
            args.extend(["-cutoff".into(), cutoff.to_string()]);
        }
    }
    if pass == Some(1) {
        args.extend(["-f", "null", "-"].map(str::to_owned));
    } else {
        args.extend(
            [
                "-movflags",
                "+faststart",
                "-use_editlist",
                "1",
                "-movie_timescale",
                "48000",
                "-video_track_timescale",
                &timescale(request.project.frame_rate).to_string(),
                "-f",
                "mp4",
            ]
            .map(str::to_owned),
        );
        args.push(output.to_string_lossy().into_owned());
    }
    args
}
pub(crate) fn exact_time(value: &Value, ticks: &str) -> Result<Time> {
    let raw = value["time_base"]
        .as_str()
        .ok_or_else(|| verification("Missing stream time base"))?;
    let (n, d) = raw
        .split_once('/')
        .ok_or_else(|| verification("Malformed stream time base"))?;
    let tb = Time::new(
        n.parse().map_err(|_| verification("Invalid time base"))?,
        d.parse().map_err(|_| verification("Invalid time base"))?,
    )?;
    Time::new(
        value[ticks]
            .as_u64()
            .ok_or_else(|| verification("Missing or negative stream time"))?,
        1,
    )?
    .times(tb)
}
/// SHA-256 of a file's decoded video as packed RGB, `frames` pictures of the project's size.
fn video_hash(path: &Path, c: &Checked) -> Result<String> {
    let mut args: Vec<String> = [
        "-v",
        "error",
        "-xerror",
        "-nostdin",
        "-protocol_whitelist",
        "file,pipe",
        "-i",
    ]
    .map(str::to_owned)
    .to_vec();
    args.push(path.to_string_lossy().into_owned());
    args.extend(
        [
            "-map",
            "0:v:0",
            "-an",
            "-fps_mode",
            "passthrough",
            "-c:v",
            "rawvideo",
            "-pix_fmt",
            "rgb24",
            "-f",
            "rawvideo",
            "-",
        ]
        .map(str::to_owned),
    );
    // Hashed by the engine as it streams in: FFmpeg's hash muxer is several times slower. A
    // decode with fewer or more pictures than the timeline fails here.
    let bytes = c.reference.frames * u64::from(c.project.width) * u64::from(c.project.height) * 3;
    crate::digest::raw_sha256(&args, bytes, Duration::from_secs(600))
}
fn decode_pcm(input: &Path, output: &Path) -> Result<u64> {
    let mut args: Vec<String> = [
        "-v",
        "error",
        "-xerror",
        "-nostdin",
        "-n",
        "-protocol_whitelist",
        "file,pipe",
        "-i",
    ]
    .map(str::to_owned)
    .to_vec();
    args.push(input.to_string_lossy().into_owned());
    args.extend(["-map", "0:a:0", "-vn", "-c:a", "pcm_s16le", "-f", "s16le"].map(str::to_owned));
    args.push(output.to_string_lossy().into_owned());
    media::capture(&media::tool("ffmpeg"), &args, Duration::from_secs(600))?;
    let bytes = fs::metadata(output)?.len();
    if !bytes.is_multiple_of(4) {
        return Err(verification("Incomplete stereo PCM sample"));
    }
    Ok(bytes / 4)
}
fn prefix_hash(path: &Path, bytes: u64) -> Result<String> {
    let mut input = File::open(path)?.take(bytes);
    let mut hash = Sha256::new();
    let mut buffer = [0; 65536];
    let mut read = 0;
    loop {
        let count = input.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        hash.update(&buffer[..count]);
        read += count as u64;
    }
    if read != bytes {
        return Err(verification("Decoded PCM is shorter than the presentation"));
    }
    Ok(format!("{:x}", hash.finalize()))
}
/// Check a staged output against the plan. `reference` is the lossless intermediate the output
/// was copied or converted from (not H.264), whose decoded samples it must equal. The complete
/// decodes are independent reads, so they run at the same time; a failure is reported in the
/// order the checks are listed.
fn validate_output(
    request: &Export,
    c: &Checked,
    path: &Path,
    reference: Option<&Path>,
    scratch: &Path,
) -> Result<Value> {
    let metadata = media::probe(path)?;
    let streams = metadata["streams"]
        .as_array()
        .ok_or_else(|| verification("Missing output streams"))?;
    let wanted = request.streams.video() as usize + request.streams.audio() as usize;
    if streams.len() != wanted {
        return Err(verification("Unexpected output stream count"));
    }
    let container = metadata["format"]["format_name"].as_str().unwrap_or("");
    if !(if request.profile == Profile::H264Aac {
        container.split(',').any(|s| s == "mp4")
    } else if request.profile == Profile::PngMov {
        container.split(',').any(|s| s == "mov")
    } else if request.profile == Profile::Gif {
        container == "gif"
    } else if request.streams == Streams::Audio {
        container == "wav"
    } else {
        container.split(',').any(|s| s == "matroska")
    }) {
        return Err(verification("Unexpected output container"));
    }
    let mut result = json!({"decoded_video_sha256":null,"decoded_audio_prefix_sha256":null,"decoded_audio_samples":0,"audio_tail_padding_samples":0});
    let video = if request.streams.video() {
        let v = streams
            .iter()
            .find(|s| s["codec_type"] == "video")
            .ok_or_else(|| verification("Missing video"))?;
        check_video_stream(request, c, v, &metadata)?;
        Some(v)
    } else {
        None
    };
    if request.streams.audio() {
        let a = streams
            .iter()
            .find(|s| s["codec_type"] == "audio")
            .ok_or_else(|| verification("Missing audio"))?;
        if a["sample_rate"] != "48000" || a["channels"] != 2 {
            return Err(verification("Unexpected audio rate/layout"));
        }
        if request.profile != Profile::H264Aac {
            if a["codec_name"] != "pcm_s16le" {
                return Err(verification("Unexpected reference audio codec"));
            }
        } else if a["codec_name"] != "aac"
            || a["profile"] != "LC"
            || a["start_pts"] != 0
            || exact_time(a, "duration_ts")?.compare(c.range.duration)? != std::cmp::Ordering::Equal
        {
            return Err(verification(
                "Delivery audio profile or exact presentation duration mismatch",
            ));
        }
    }
    std::thread::scope(|scope| {
        let timestamps =
            video.map(|v| scope.spawn(move || decoded_timestamps(request, c, path, v)));
        let hash = video.map(|_| scope.spawn(|| video_hash(path, c)));
        let original = video
            .and(reference)
            .map(|reference| scope.spawn(move || video_hash(reference, c)));
        let audio = request
            .streams
            .audio()
            .then(|| scope.spawn(|| decoded_audio(request, c, path, reference, scratch)));
        if let Some(timestamps) = timestamps {
            joined(timestamps)?;
        }
        if let Some(hash) = hash {
            let hash = joined(hash)?;
            if let Some(original) = original
                && joined(original)? != hash
            {
                return Err(verification(
                    "Reference video samples changed during export",
                ));
            }
            result["decoded_video_sha256"] = json!(hash);
        }
        if let Some(audio) = audio {
            for (key, value) in joined(audio)? {
                result[key] = value;
            }
        }
        Ok(result)
    })
}
fn joined<T>(handle: std::thread::ScopedJoinHandle<'_, Result<T>>) -> Result<T> {
    handle
        .join()
        .map_err(|_| verification("Verification thread failed"))?
}
/// The output video stream's codec, color tags and exact duration for the profile.
fn check_video_stream(request: &Export, c: &Checked, v: &Value, metadata: &Value) -> Result<()> {
    // A GIF's frames carry their own delays, checked frame by frame instead of a stream rate.
    if v["width"] != c.project.width
        || v["height"] != c.project.height
        || request.profile != Profile::Gif
            && !render::clock::rate_hint(v, metadata, c.project.frame_rate)
    {
        return Err(verification("Output video geometry/rate mismatch"));
    }
    if request.profile == Profile::Gif {
        if v["codec_name"] != "gif"
            || v["start_pts"] != 0
            || exact_time(v, "duration_ts")?
                .compare(gif::length(c.project.frame_rate, c.reference.frames)?)?
                .is_ne()
        {
            return Err(verification("Unexpected GIF codec or animation length"));
        }
    } else if request.profile == Profile::Reference {
        if v["codec_name"] != "ffv1" || v["pix_fmt"] != "bgr0" {
            return Err(verification("Unexpected reference video codec"));
        }
    } else if request.profile == Profile::PngMov {
        if v["codec_name"] != "png"
            || v["pix_fmt"] != "rgb24"
            || v["color_range"] != "pc"
            || v["color_space"] != "gbr"
            || v["color_primaries"] != "bt709"
            || v["color_transfer"] != request.transfer().expect("validated transfer").tag()
            || v["start_pts"] != 0
            || exact_time(v, "duration_ts")?
                .compare(c.range.duration)?
                .is_ne()
        {
            return Err(verification(
                "Unexpected lossless MOV codec or exact duration",
            ));
        }
    } else if v["codec_name"] != "h264"
        || v["profile"]
            != request
                .h264
                .unwrap_or_default()
                .compatibility
                .decoded_profile()
        || v["level"]
            != request
                .h264
                .unwrap_or_default()
                .compatibility
                .level(c.project.width, c.project.height, c.project.frame_rate)?
                .1
        || v["pix_fmt"] != "yuv420p"
        || v["color_range"] != "tv"
        || v["color_space"] != "bt709"
        || v["color_primaries"] != "bt709"
        || v["color_transfer"] != "bt709"
        || v["chroma_location"] != "left"
        || v["start_pts"] != 0
        || exact_time(v, "duration_ts")?.compare(c.range.duration)? != std::cmp::Ordering::Equal
    {
        return Err(verification(
            "Delivery video profile, color tags or exact duration mismatch",
        ));
    }
    Ok(())
}
/// Decode every picture of `path` and require one per timeline frame at its exact time.
fn decoded_timestamps(request: &Export, c: &Checked, path: &Path, v: &Value) -> Result<()> {
    let mut args: Vec<String> = [
        "-v",
        "error",
        "-protocol_whitelist",
        "file,pipe",
        "-select_streams",
        "v:0",
        "-show_frames",
        "-show_entries",
        "frame=best_effort_timestamp,best_effort_timestamp_time",
        "-of",
        "json",
    ]
    .map(str::to_owned)
    .to_vec();
    args.push(path.to_string_lossy().into_owned());
    let info: Value = serde_json::from_slice(&media::capture(
        &media::tool("ffprobe"),
        &args,
        Duration::from_secs(600),
    )?)?;
    let frames = info["frames"]
        .as_array()
        .ok_or_else(|| verification("Missing decoded frames"))?;
    if frames.len() as u64 != c.reference.frames {
        return Err(verification("Decoded frame count mismatch"));
    }
    for (n, frame) in frames.iter().enumerate() {
        let mut timestamp = frame.clone();
        timestamp["time_base"] = v["time_base"].clone();
        // GIF frames start at whole centiseconds: exactly on time at 25 and 50 fps.
        let expected = if request.profile == Profile::Gif {
            Time::new(gif::start(c.project.frame_rate, n as u64), 100)?
        } else {
            Time::new(
                n as u64 * c.project.frame_rate.den,
                c.project.frame_rate.num,
            )?
        };
        if request.profile == Profile::Reference {
            render::clock::timestamp(frame, n, c.project.frame_rate, v)
                .map_err(|_| verification("Decoded frame timestamp mismatch"))?;
        } else if exact_time(&timestamp, "best_effort_timestamp")?
            .compare(expected)?
            .is_ne()
        {
            return Err(verification("Decoded frame timestamp mismatch"));
        }
    }
    Ok(())
}
/// Decode the output's audio and check its count, padding and priming, or, for lossless
/// profiles, that it equals the reference's samples. Returns the receipt fields.
fn decoded_audio(
    request: &Export,
    c: &Checked,
    path: &Path,
    reference: Option<&Path>,
    scratch: &Path,
) -> Result<Vec<(&'static str, Value)>> {
    let decoded = scratch.join("decoded.pcm");
    let count = decode_pcm(path, &decoded)?;
    let samples = c.reference.samples;
    let expected = if request.profile != Profile::H264Aac {
        samples
    } else {
        samples.div_ceil(1024) * 1024
    };
    if count != expected {
        return Err(verification("Decoded audio count/padding mismatch"));
    }
    let hash = prefix_hash(&decoded, samples * 4)?;
    let mut fields = Vec::new();
    if request.profile != Profile::H264Aac {
        let original = scratch.join("reference.pcm");
        let reference = reference.expect("lossless outputs have a reference");
        if decode_pcm(reference, &original)? != samples
            || hash != prefix_hash(&original, samples * 4)?
        {
            return Err(verification("Reference PCM changed during export"));
        }
    } else {
        let mut args: Vec<String> = [
            "-v",
            "error",
            "-protocol_whitelist",
            "file,pipe",
            "-select_streams",
            "a:0",
            "-read_intervals",
            "%+#1",
            "-show_packets",
            "-show_entries",
            "packet=pts,side_data_list",
            "-of",
            "json",
        ]
        .map(str::to_owned)
        .to_vec();
        args.push(path.to_string_lossy().into_owned());
        let packets: Value = serde_json::from_slice(&media::capture(
            &media::tool("ffprobe"),
            &args,
            Duration::from_secs(30),
        )?)?;
        let first = &packets["packets"][0];
        if first["pts"] != -1024
            || !first["side_data_list"].as_array().is_some_and(|v| {
                v.iter()
                    .any(|d| d["side_data_type"] == "Skip Samples" && d["skip_samples"] == 1024)
            })
        {
            return Err(verification("AAC priming/edit metadata mismatch"));
        }
        fields.push(("aac_priming_samples", json!(1024)));
    }
    fields.push(("decoded_audio_prefix_sha256", json!(hash)));
    fields.push(("decoded_audio_samples", json!(count)));
    fields.push(("audio_tail_padding_samples", json!(count - samples)));
    Ok(fields)
}
pub fn run(request: &Export) -> Result<Value> {
    use media::Control;
    // Encoders report frames as they go (a queued job shows them as progress).
    let control = media::Uncontrolled;
    control.phase("inspecting")?;
    let c = request.check()?;
    let scratch = Scratch::new(c.output.parent().expect("validated output parent"))?;
    let audio_only = request.streams == Streams::Audio;
    let reference = scratch.0.join(if audio_only {
        "reference.wav"
    } else {
        "reference.mkv"
    });
    let encoded = scratch.0.join(format!("encoded.{}", request.extension()));
    // H.264 video is encoded straight from the timeline. Other outputs are made from a verified
    // lossless intermediate, which they must then match exactly.
    let streamed = stream::encode(request, &c, &scratch.0, &encoded, &control)?;
    let mut measured = None;
    if streamed.is_none() {
        if audio_only {
            render::run_audio_range(
                &c.project,
                &request.input_root,
                &scratch.0,
                &reference,
                c.range.start,
                c.range.duration,
            )?;
        } else {
            render::run_intermediate_range(
                &c.project,
                &request.input_root,
                &scratch.0,
                &reference,
                c.range.start,
                c.range.duration,
                request.working_delivery_transfer(),
            )?;
        }
        if request.profile == Profile::PngSequence {
            return sequence::run(request, &c, &reference, &scratch.0);
        }
        if request.profile == Profile::Gif {
            measured = Some(gif::encode(request, &c, &reference, &encoded, &control)?);
        } else {
            let two_pass = request.profile == Profile::H264Aac
                && request.streams.video()
                && request.h264.unwrap_or_default().rate_control.two_pass();
            // Long exports get time in proportion: at least 2 Mpx per second beyond the fixed allowance.
            let pixels = u64::from(c.project.width) * u64::from(c.project.height);
            let timeout = Duration::from_secs(600)
                + Duration::from_millis(c.reference.frames * pixels / 2_000);
            let encode = |pass: Option<u8>, phase: &str| -> Result<()> {
                control.phase(phase)?;
                let mut args = arguments(request, &reference, &encoded, pass, &scratch.0);
                args.splice(
                    0..0,
                    ["-progress".into(), "pipe:1".into(), "-nostats".into()],
                );
                media::capture_controlled(&media::tool("ffmpeg"), &args, timeout, &control)
                    .map(|_| ())
            };
            if two_pass {
                encode(Some(1), "encoding pass 1")?;
            }
            encode(two_pass.then_some(2), "encoding")?;
        }
    }
    control.phase("verifying")?;
    let lossless = (request.profile != Profile::H264Aac).then_some(reference.as_path());
    // Sources are checked again beside the output's decodes; an output failure is reported first.
    let (verified, unchanged) = std::thread::scope(|scope| {
        let unchanged = scope.spawn(|| -> Result<()> {
            for source in &c.reference.sources {
                source.verify(&media::Uncontrolled)?;
            }
            Ok(())
        });
        let verified = validate_output(request, &c, &encoded, lossless, &scratch.0);
        (verified, joined(unchanged))
    });
    let mut verified = verified?;
    unchanged?;
    if let Some(timeline) = streamed {
        verified["encoder_input"] = json!("streamed");
        verified["timeline_video_sha256"] = json!(timeline.video);
        verified["timeline_audio_sha256"] = json!(timeline.audio);
    }
    let mut result = report(request, &c);
    if let Some(Value::Object(measured)) = measured {
        result["video"]
            .as_object_mut()
            .expect("GIF video settings")
            .extend(measured);
    }
    result["verification"] = verified;
    result["sha256"] = json!(media::file_hash(&encoded)?);
    result["ffmpeg"] = json!(media::version("ffmpeg")?);
    result["ffprobe"] = json!(media::version("ffprobe")?);
    media::publish(&encoded, &c.output)?;
    Ok(result)
}
pub fn capabilities() -> Value {
    json!({"profiles":["reference","h264_aac","png_mov","png_sequence","gif"],"streams":["audio_video","video","audio"],"range":"exact_native_frame_and_sample_boundaries; native_rate_for_every_profile_and_placed_tracks","maximum_frames":180000,"source_quality":"original","h264_maximum_dimensions":[1920,1080],"h264_even_dimensions":true,"h264_input_transfer_required":["srgb","bt709"],"input_transfer_default":"project.transfer","h264_compatibility_profiles":["baseline720p","main_hd","high_hd"],"h264_rate_control":["quality","two_pass"],"h264_slice_threads":ENCODER_THREADS,"h264_cpu_independent":true,"h264_video_encoder_input":"streamed_from_the_timeline_with_rgb24_and_pcm_digests","aac_bitrates":[192000,256000,320000],"aac_encoder":"native_lc_twoloop_without_noise_substitution","aac_cutoff_hz":{"192000":null,"256000":null,"320000":AAC_CUTOFF_HZ},"aac_presentation":"exact_track_duration_with_reported_decoder_tail_padding","runtime_dependencies":"external_ffmpeg_libx264_aac_lutrgb_scale_and_ffprobe","png":{"maximum_dimension":4096,"maximum_pixels":8847360,"pixel_format":"rgb24","alpha":"opaque","input_transfer_required":["srgb","bt709"],"sequence":{"platform":"windows","extension":"frames","number_digits":6,"first_number_default":0,"manifest":"complete_ordered_file_identities_and_exact_clock","publication":"complete_directory_without_replacement"}},
        "gif":{"streams":"video","maximum_dimension":4096,"maximum_pixels":8847360,"palette":"exact_local_table_per_frame","maximum_colors_per_frame":256,"more_colors":"refused_never_quantized","input_transfer":"none_values_preserved","plays_default":"endless","plays":[1,65536],"timing":{"exact":["25","50"],"nearest_centisecond":["24","24000/1001","30","30000/1001"],"refused":["60","60000/1001"]}},
        "queued":false})
}
