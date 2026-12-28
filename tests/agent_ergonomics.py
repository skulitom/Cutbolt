"""Agent ergonomics: committed-request lookup, field-named errors, scopes on native tracks, audio-only export
and workspace-relative paths.

Independent checks: stored receipts equal the original responses; unaligned times name the field and value;
scope populations match an exact reference computed from separately decoded source frames; audio-only
exports of 1080p sequential and native-track timelines match integer PCM assembled from the known sources,
finish without rendering pictures and publish no video stream; in a workspace no reported string names the
workspace directory, and the reported relative files exist and are accepted back.
"""
from engine import ENGINE
import argparse
import base64
import budgets
import footage_benchmark as footage
import footage_sources
from fractions import Fraction as F
import hashlib
import json
import math
import os
from pathlib import Path
import shutil
import subprocess
import time as clock

import numpy as np

from agents import Client
from luts_scopes import scope_reference
from scenes import time

ROOT = Path(__file__).resolve().parents[1]
EXE = ENGINE
WIDE, SMALL = (1920, 1080), (160, 90)
SECONDS = 30


def call(command, error=None, workspace=None, **fields):
    process = subprocess.run([str(EXE)] + (["--workspace", str(workspace)] if workspace else []),
                             input=json.dumps({"command": command, **fields}), text=True, encoding="utf-8", capture_output=True, timeout=1800)
    result = json.loads(process.stdout)
    if error:
        assert process.returncode == 1 and not result["ok"] and result["error"]["code"] == error, (error, result)
        return result["error"]
    assert process.returncode == 0 and result["ok"], result
    return result["result"]


def strings(value):
    if isinstance(value, str):
        yield value
    elif isinstance(value, (list, dict)):
        for item in value.values() if isinstance(value, dict) else value:
            yield from strings(item)


def tone(seconds, frequencies, amplitude=6000):
    n = np.arange(seconds * 48000)
    channels = [np.round(amplitude * np.sin(2 * np.pi * f * n / 48000)) for f in frequencies]
    return np.stack(channels, axis=1).astype(np.int16)


def ffmpeg(args, timeout=600):
    return subprocess.run(["ffmpeg", "-v", "error", "-nostdin", "-n"] + args, capture_output=True, check=True, timeout=timeout).stdout


def source(path, video, size, seconds, audio):
    pcm = path.with_suffix(".pcm")
    pcm.write_bytes(audio.tobytes())
    ffmpeg(["-f", "lavfi", "-i", f"{video}{':' if '=' in video else '='}s={size[0]}x{size[1]}:r=25:d={seconds}", "-f", "s16le", "-ar", "48000", "-ac", "2", "-i", str(pcm),
            "-map", "0:v:0", "-map", "1:a:0", "-vf", "setsar=1", "-c:v", "ffv1", "-pix_fmt", "bgr0", "-c:a", "pcm_s16le", str(path)])
    pcm.unlink()
    return {"id": path.stem, "path": str(path), "duration": time(seconds),
            "identity": {"bytes": path.stat().st_size, "sha256": hashlib.sha256(path.read_bytes()).hexdigest()}}


def samples(t):
    value = F(t["num"], t["den"]) * 48000
    assert value.denominator == 1
    return value.numerator


def named_cuts(space, rgb, pcm):
    """Check the same named cuts through CLI, compact MCP and full MCP."""
    first = dict(project_id="recut", request_id="select", path="small.mkv",
                 edits=[dict(target="late", start_frame=25, frames=15),
                        dict(target="early", start_frame=5, frames=10)],
                 output="first.mkv", expect_frames=25)
    second = dict(project_id="recut", request_id="reorder", expected_revision=1,
                  edits=[dict(target="early", to_index=0)], output="second.mkv", expect_frames=25)
    def invoke(request, code=None):
        return call("footage.edit", workspace=space, error=code, **request)

    def check(reply, order, folder=space):
        assert reply["frames"] == len(order) and reply["samples"] == len(order) * 1920
        assert reply["status"] == "completed", reply
        assert reply["decoded_check"] == dict(compared=True, rgb_frames=len(order),
                                              pcm_stereo_pairs=len(order)*1920, preview_matches_frame=0)
        assert reply["reopened_revisions"] == [reply["revision"]-1, reply["revision"]]
        assert str(space) not in json.dumps(reply), reply
        path = folder / reply["output"]
        assert hashlib.sha256(path.read_bytes()).hexdigest() == reply["sha256"]
        for file, frames in [(path, order), (folder / reply["preview"], order[:1])]:
            video = ffmpeg(["-i", str(file), "-map", "0:v:0", "-pix_fmt", "rgb24", "-f", "rawvideo", "-"])
            assert video == rgb[frames].tobytes()
        sound = ffmpeg(["-i", str(path), "-map", "0:a:0", "-f", "s16le", "-"])
        assert sound == pcm.reshape(-1, 1920, 2)[order].tobytes()

    # Execute the published CLI examples as a new user would, in order.
    guide = json.loads(subprocess.check_output([EXE, "--help"], timeout=15))["result"]
    trial = space / "help"
    trial.mkdir()
    shutil.copyfile(space / "small.mkv", trial / "source.mkv")
    intro, detail = list(range(10)), list(range(15, 25))
    # The shell examples are self-contained, including the current-directory
    # default. Require both successful replay and a rejected stale mutation.
    shell = space / "shell"
    shell.mkdir()
    shutil.copyfile(space / "small.mkv", shell / "video.mkv")
    def short(argv, failure=None):
        proc = subprocess.run([EXE, *argv], cwd=shell, capture_output=True, timeout=30)
        reply = json.loads(proc.stdout)
        assert proc.returncode == int(failure is not None), reply
        if failure:
            assert reply["error"]["code"] == failure, reply
        else:
            return reply["result"]
    cmds = [line.split()[1:] for line in guide["cli"]]
    for n, expected in enumerate([intro + detail, detail + intro, detail + intro[1:]]):
        result = short(cmds[n])
        assert result["revision"] == n+1 and result["order"] == [c["target"] for c in result["ranges"]]
        assert [i for c in result["ranges"] for i in range(c["start_frame"], c["start_frame"]+c["frames"])] == expected
        check(result, expected, shell)
    retry = short([*cmds[1][:-1],"another.mkv"])
    assert retry["revision"] == 2 and retry["current_revision"] == 3 and retry["warning"]
    check(retry, detail + intro, shell)
    short(["cut","demo","--rev","1","--trim","detail","15","9","--out","stale.mkv"],"REVISION_CONFLICT")
    short(["cut","demo","--from","video.mkv","--move","intro","0","--out","bad.mkv"],"INVALID_ARGUMENT")
    short(["cut","demo","--rev","-1","--move","detail","0","--out","bad.mkv"],"INVALID_ARGUMENT")
    assert not (shell/"stale.mkv").exists() and not (shell/"bad.png").exists()
    assert (shell/"video.mkv").read_bytes() == (space/"small.mkv").read_bytes()
    for rev, (key, order) in enumerate([("example", intro + detail), ("revise", detail + intro),
                                        ("trim", detail + intro[1:])], 1):
        request = guide[key]
        assert request["command"] == "footage.edit"
        reply = call(workspace=trial, **request)
        assert reply["revision"] == rev
        check(reply, order, trial)

    invoke(dict(first, expect_frames=26), "FRAME_COUNT_MISMATCH")
    assert not (space / "first.png").exists()
    late, early = list(range(25, 40)), list(range(5, 15))
    a = invoke(first)
    assert a["revision"] == 1
    check(a, late + early)
    by_order = {k:v for k,v in second.items() if k != "expected_revision"}
    by_order["expected_order"] = ["late", "early"]
    bad = invoke(dict(by_order, expected_order=["early", "late"]), "INVALID_ARGUMENT")
    assert bad["detail"]["first_names"] == ["late", "early"]
    invoke(dict(by_order, expected_revision=1), "INVALID_ARGUMENT")
    invoke(dict(by_order, expected_order=[]), "INVALID_ARGUMENT")
    invoke(dict(by_order, edits=[dict(target="early", to_index=0, start_frame=3, frames=10)]),
           "INVALID_ARGUMENT")
    assert not (space / "second.png").exists()
    assert call("session.get", workspace=space, project_id="recut")["revision"] == 1
    for mode in ("edit", "core", "full"):
        client = Client(EXE, args=("--workspace", str(space), "mcp", "--tools", mode))
        try:
            client.initialize()
            tool, args = ("cutbolt_run", dict(command="footage.edit", arguments=second)) if mode == "core" else ("cutbolt_footage_edit", second)
            listing = {t["name"]: t["description"] for t in client.rpc("tools/list")["result"]["tools"]}
            assert all(word in listing[tool].lower() for word in ("reorder", "to_index", "expected_revision"))
            if mode == "edit":
                args = by_order
                assert "expected_order" in listing[tool]
                assert "cutbolt_session_get" in listing and "cutbolt_session_undo" in listing
                assert "cutbolt_run" not in listing and len(listing) <= 7
            packet = client.rpc("tools/call", {"name": tool, "arguments": args})["result"]
            assert not packet["isError"], packet
            b = packet["structuredContent"]["result"]
            assert b["revision"] == 2 and b["current_revision"] == 2
            assert b["previous_order"] == ["late", "early"] and b["order"] == ["early", "late"]
            check(b, early + late)
            image, = [v for v in packet["content"] if v["type"] == "image"]
            assert base64.b64decode(image["data"]).startswith(b"\x89PNG")
        finally:
            client.close()
    old = invoke(first)
    assert old["job_id"] == a["job_id"] and old["current_revision"] == 2 and old["warning"]
    invoke(dict(second, request_id="stale", output="old.mkv"), "REVISION_CONFLICT")
    invoke(dict(by_order, request_id="stale-move", output="old.mkv"), "INVALID_ARGUMENT")
    invoke(dict(by_order, expected_order=["early", "late"]), "INVALID_ARGUMENT")
    assert not (space / "old.png").exists()
    (space / "second.mkv").write_bytes(b"externally changed")
    assert invoke(second, "OUTPUT_CHANGED")["detail"]["edit_committed"]
    repaired = invoke(dict(second, output="fresh.mkv"))
    assert repaired["current_revision"] == 2 and repaired["job_id"] != b["job_id"]
    assert (space / "second.mkv").read_bytes() == b"externally changed"
    check(repaired, early + late)
    call("session.undo", workspace=space, project_id="recut", expected_revision=2, request_id="undo")
    restored = call("session.get", workspace=space, project_id="recut")
    assert restored["revision"] == 3 and [c["id"] for c in restored["clips"]] == ["late", "early"]
    replay = invoke(dict(by_order, output="fresh.mkv"))
    assert replay["revision"] == 2 and replay["current_revision"] == 3 and replay["warning"]
    assert replay["job_id"] == repaired["job_id"]
    check(replay, early + late)


def reject_oversized_mp4(workspace):
    """A canvas outside the delivery preset must not trigger source conversion."""
    workspace.mkdir(parents=True)
    source = footage_sources.encode(workspace, "wide", codec="hevc", pix_fmt="yuv420p10le",
                                    size=(1922, 64), count=10, rate=F(25), container="mov",
                                    audio_codec="pcm_s16le")
    cache = workspace / "conversion"
    # A normalization attempt would fail with LIMIT_EXCEEDED before the
    # export plan could explain that the canvas does not fit.
    process = subprocess.run([EXE, "cut", "wide", "--from", source["path"], "--clip", "first",
                              "0", "5", "--out", "wide.mp4"], cwd=workspace,
                             env=dict(os.environ, CUTBOLT_CONFORM_CACHE=str(cache),
                                      CUTBOLT_CONFORM_CACHE_BYTES="1"),
                             capture_output=True, timeout=60)
    reply = json.loads(process.stdout)
    assert process.returncode == 1 and reply["error"]["code"] == "INVALID_EXPORT", reply
    assert "1920x1080" in reply["error"]["message"] and "1922x64" in reply["error"]["message"]
    assert not cache.exists() and not (workspace / "wide.mp4").exists()
    assert not (workspace / "wide.png").exists()
    assert footage.identity(workspace / source["path"])["sha256"] == source["sha256"]
    call("session.get", workspace=workspace, project_id="wide", error="STORE_NOT_FOUND")


def mp4_cuts(root):
    """Exercise the shell and compact MCP routes against the independent footage pilot."""
    inputs, reorder, trim = root / "inputs", root / "reorder", root / "trim"
    manifest = footage.prepare(inputs)
    reject_oversized_mp4(root / "oversized")
    for workspace in (reorder, trim):
        workspace.mkdir()
        for name in manifest["sources"]:
            shutil.copyfile(inputs / name, workspace / name)

    def complete(workspace, invoke):
        result = invoke()
        if result["status"] != "completed":
            waited = call("job.wait", workspace=workspace, job_id=result["job_id"], timeout_seconds=120)
            assert waited["status"] == "completed", waited
            result = invoke()  # Replay the same edit for the completed delivery receipt.
        assert result["status"] == "completed" and result["revision"] == 1, result
        return result

    def check(workspace, task, result, order, seconds, preview_source_frame):
        assert result["order"] == order
        assert result["frames"] == seconds * footage.FPS and result["samples"] == seconds * footage.RATE
        assert result["output"] == "delivery.mp4" and result["preview"] == "delivery.png"
        # The MP4 is lossy. Check every frame's source counter and similarity,
        # audio clock, correlation, RMS error, stream profile and both source hashes.
        audit = footage.audit(inputs, workspace, task)
        assert audit["passed"], audit
        assert result["profile"]["chroma_filter"] == "block_2x2"
        assert result["checked"] == f"H.264 High, BT.709, AAC LC, {seconds}s"
        png = footage.decode(workspace / result["preview"])
        assert footage.counters(png) == [(0, preview_source_frame)]

    def shell():
        command = [EXE, "cut", "recut", "--from", "a.mov", "--keep", "late", "8", "10",
                   "--keep", "early", "1", "3", "--keep", "middle", "5", "6", "--out", "delivery.mp4"]
        raw = subprocess.check_output(command, cwd=reorder, timeout=240)
        reply = json.loads(raw)["result"]
        if reply["status"] == "completed":
            assert len(raw) <= 512, raw
        return reply

    help_text = subprocess.check_output([EXE, "cut", "--help"], cwd=reorder, timeout=15)
    assert len(help_text) <= 320 and b"--keep" in help_text and b"CRF" in help_text
    assert not (reorder / ".cutbolt").exists()
    cut = complete(reorder, shell)
    check(reorder, "reorder", cut, ["late", "early", "middle"], 5, 200)
    assert shell()["revision"] == 1

    # Compare the same snapshot at the same CRF, varying only chroma reduction.
    # Check the worst frame and the mean error without fixing a codec-specific PSNR.
    baseline = call("export.run", workspace=reorder, project=dict(project_id="recut", revision=1),
                    profile="h264_aac", streams="audio_video", output="bilinear.mp4")
    assert baseline["video"]["chroma_filter"] == "bilinear"
    expected = footage.assembly(inputs, "reorder")[0].astype(np.float32)

    def errors(name):
        frames = footage.decode(reorder / name)
        assert frames.shape == expected.shape
        return ((frames - expected)**2).mean(axis=(1, 2, 3))

    default, blocks = errors("bilinear.mp4"), errors("delivery.mp4")
    assert blocks.max() < default.max() and blocks.mean() < default.mean()
    assert footage.decode(reorder / "delivery.mp4", True).tobytes() == footage.decode(reorder / "bilinear.mp4", True).tobytes()

    request = dict(project_id="trim", request_id="select", path="a.mov", output="delivery.mp4",
                   edits=[dict(target="intro", start=1, end=4)], preview_frame=74, expect_frames=75)

    def edit(error=None, **overrides):
        return call("footage.edit", workspace=trim, error=error, **dict(request, **overrides))

    edit("UNALIGNED_TIME", edits=[dict(target="intro", start=1, end="4.01")])
    edit("INVALID_ARGUMENT", preview_frame=75)
    edit("INVALID_ARGUMENT", wait_seconds=121)
    (trim / "taken.png").write_bytes(b"occupied")
    edit("OUTPUT_EXISTS", output="taken.mp4")
    assert (trim / "taken.png").read_bytes() == b"occupied" and not (trim / "taken.mp4").exists()
    assert not (trim / "delivery.png").exists() and not (trim / "delivery.mp4").exists()
    call("session.get", workspace=trim, project_id="trim", error="STORE_NOT_FOUND")

    client = Client(EXE, args=("--workspace", str(trim), "mcp", "--tools", "core"))
    try:
        client.initialize()

        def routed():
            args = dict(command="footage.edit", arguments=request)
            packet = client.rpc("tools/call", {"name": "cutbolt_run", "arguments": args})["result"]
            assert not packet["isError"], packet
            image, = [item for item in packet["content"] if item["type"] == "image"]
            assert base64.b64decode(image["data"]).startswith(b"\x89PNG")
            return packet["structuredContent"]["result"]

        result = complete(trim, routed)
    finally:
        client.close()
    check(trim, "trim", result, ["intro"], 3, 99)
    assert result["preview_frame"] == 74 and result["decoded_check"]["compared"] is False
    profile = result["profile"]
    assert profile["video"] == "H.264" and profile["crf"] == 18 and profile["aac_bitrate"] == 320000
    original = footage.identity(trim / "delivery.mp4")
    assert result["sha256"] == original["sha256"] and edit()["job_id"] == result["job_id"]
    copy = complete(trim, lambda: edit(output="copy.mp4"))
    assert copy["current_revision"] == 1 and copy["job_id"] != result["job_id"]
    assert copy["sha256"] == footage.identity(trim / "copy.mp4")["sha256"]
    assert footage.counters(footage.decode(trim / "copy.png")) == [(0, 99)]
    (trim / "copy.mp4").write_bytes(b"changed")
    assert edit("OUTPUT_CHANGED", output="copy.mp4")["detail"]["edit_committed"]
    assert (trim / "copy.mp4").read_bytes() == b"changed" and footage.identity(trim / "delivery.mp4") == original


def run(root):
    root = root.resolve()
    assert root != ROOT and ROOT not in root.parents
    root.mkdir(parents=True, exist_ok=False)
    sources, output, store = root / "sources", root / "output", root / "store"
    for p in (sources, output, store):
        p.mkdir()
    audio = {"wide-0": tone(SECONDS, (437, 691)), "wide-1": tone(SECONDS, (563, 997), 5000), "small": tone(4, (311, 523))}
    assets = {"wide-0": source(sources / "wide-0.mkv", "color=c=0x335577", WIDE, SECONDS, audio["wide-0"]),
              "wide-1": source(sources / "wide-1.mkv", "color=c=0x775533", WIDE, SECONDS, audio["wide-1"]),
              "small": source(sources / "small.mkv", "testsrc2", SMALL, 4, audio["small"])}
    originals = {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in sources.iterdir()}
    small_rgb = np.frombuffer(ffmpeg(["-i", str(sources / "small.mkv"), "-map", "0:v:0", "-pix_fmt", "rgb24", "-f", "rawvideo", "-"]), np.uint8).reshape(-1, SMALL[1], SMALL[0], 3)
    passed, timings = [], {}

    demo = root / "recut"
    demo.mkdir()
    shutil.copyfile(sources / "small.mkv", demo / "small.mkv")
    named_cuts(demo, small_rgb, audio["small"])
    assert hashlib.sha256((demo / "small.mkv").read_bytes()).hexdigest() == originals["small.mkv"]
    passed.append("ergonomics.named_cuts")

    mp4_cuts(root / "mp4")
    passed.append("ergonomics.mp4_cuts")

    # Committed requests can be looked up after a lost response, without replaying them.
    project = call("project.create", id="ergonomics", width=SMALL[0], height=SMALL[1], frame_rate=time(25))
    created = call("session.create", store_root=str(store), project=project, request_id="create")
    edits = [{"op": "media.add", "asset": assets["small"]},
             {"op": "tracks.edit", "edit": {"op": "create", "duration": time(3)}},
             {"op": "tracks.edit", "edit": {"op": "add", "track": {"id": "picture", "kind": "video", "locked": False, "enabled": True, "clips": []}}},
             {"op": "tracks.edit", "edit": {"op": "add", "track": {"id": "sound", "kind": "audio", "locked": False, "enabled": True, "clips": []}}},
             {"op": "tracks.edit", "edit": {"op": "place", "track_id": "picture", "clip": {"id": "shot", "asset_id": "small", "start": time(12, 25), "source_in": time(2, 5), "duration": time(2)}, "collision": "reject"}},
             {"op": "tracks.edit", "edit": {"op": "place", "track_id": "sound", "clip": {"id": "voice", "asset_id": "small", "start": time(12, 25), "source_in": time(2, 5), "duration": time(2)}, "collision": "reject"}}]
    applied = call("session.apply", store_root=str(store), project_id="ergonomics", request_id="tracks", expected_revision=0, operations=edits)
    assert call("session.receipt", store_root=str(store), project_id="ergonomics", request_id="tracks") == applied
    assert call("session.receipt", store_root=str(store), project_id="ergonomics", request_id="create") == created
    retried = call("session.apply", store_root=str(store), project_id="ergonomics", request_id="tracks", expected_revision=0, operations=edits)
    assert retried["revision"] == applied["revision"] == 1
    missing = call("session.receipt", "REQUEST_NOT_FOUND", store_root=str(store), project_id="ergonomics", request_id="never-sent")
    assert "never-sent" in missing["message"]
    call("session.receipt", "PROJECT_NOT_FOUND", store_root=str(store), project_id="absent", request_id="tracks")
    client = Client(EXE)
    try:
        client.initialize()
        tools = {tool["name"]: tool for tool in client.rpc("tools/list")["result"]["tools"]}
        assert tools["cutbolt_session_receipt"]["annotations"]["readOnlyHint"] is True
        assert client.call("session.receipt", store_root=str(store), project_id="ergonomics", request_id="tracks") == applied
        client.call("session.receipt", "REQUEST_NOT_FOUND", store_root=str(store), project_id="ergonomics", request_id="never-sent")
    finally:
        client.close()
    assert call("session.history", store_root=str(store), project_id="ergonomics")["entries"][0]["revision"] == 1
    passed.append("ergonomics.committed_request_lookup")

    # Rejected times name the field, the exact value and the clock.
    saved = call("session.get", store_root=str(store), project_id="ergonomics")
    late = call("session.apply", "UNALIGNED_TIME", store_root=str(store), project_id="ergonomics", request_id="late", expected_revision=1,
                operations=[{"op": "tracks.edit", "edit": {"op": "place", "track_id": "picture", "clip": {"id": "late", "asset_id": "small", "start": time(0), "source_in": time(1, 3), "duration": time(1, 5)}, "collision": "reject"}}])
    assert 'clip "late"' in late["message"] and "source_in" in late["message"] and "1/3 s" in late["message"] and "25/1 per second" in late["message"], late
    frame = call("preview.frame", "UNALIGNED_TIME", project=saved, input_root=str(sources), output_root=str(output), output=str(output / "bad.png"), time=time(1, 50))
    assert frame["message"].startswith("time:") and "1/50 s" in frame["message"], frame
    call("session.receipt", "REQUEST_NOT_FOUND", store_root=str(store), project_id="ergonomics", request_id="late")
    passed.append("ergonomics.errors_name_fields_and_values")

    # Scopes measure native-track frames, including gaps, and agree with the equivalent sequential timeline.
    sequential = call("project.create", id="sequential", width=SMALL[0], height=SMALL[1], frame_rate=time(25))
    sequential = call("timeline.apply", project=sequential, expected_revision=0, operations=[
        {"op": "media.add", "asset": assets["small"]},
        {"op": "clip.append", "clip": {"id": "pause", "gap": True, "source_in": time(0), "duration": time(12, 25)}},
        {"op": "clip.append", "clip": {"id": "shot", "asset_id": "small", "source_in": time(2, 5), "duration": time(2)}}])
    scope_checks = 0
    for n, columns in [(0, 1), (12, 7), (13, 160), (40, 9), (62, 32)]:
        fields = {"input_root": str(sources), "time": time(n, 25), "input_transfer": "srgb", "missing_tags": "use_declared", "columns": columns}
        report = call("scopes.inspect", project=saved, **fields)
        rgb = bytes(SMALL[0] * SMALL[1] * 3) if n < 12 or n >= 62 else small_rgb[n - 12 + 10].tobytes()
        assert report["values"] == scope_reference(rgb, SMALL[0], columns), n
        assert report["rgb_sha256"] == hashlib.sha256(rgb).hexdigest() and report["pixels"] == SMALL[0] * SMALL[1]
        if n < 62:
            assert call("scopes.inspect", project=sequential, **fields)["values"] == report["values"]
        scope_checks += 1
    passed.append("ergonomics.scopes_on_native_tracks_exact")

    # Audio-only exports of long 1080p timelines read PCM only and never render pictures.
    wide = call("project.create", id="wide-sequential", width=WIDE[0], height=WIDE[1], frame_rate=time(25))
    wide = call("timeline.apply", project=wide, expected_revision=0, operations=[
        {"op": "media.add", "asset": assets["wide-0"]}, {"op": "media.add", "asset": assets["wide-1"]},
        {"op": "clip.append", "clip": {"id": "a", "asset_id": "wide-0", "source_in": time(2), "duration": time(20)}},
        {"op": "clip.append", "clip": {"id": "pause", "gap": True, "source_in": time(0), "duration": time(1)}},
        {"op": "clip.append", "clip": {"id": "b", "asset_id": "wide-1", "source_in": time(5), "duration": time(20)}},
        {"op": "clip.append", "clip": {"id": "a2", "asset_id": "wide-0", "source_in": time(12, 25), "duration": time(10)}}])
    sequence_pcm = np.concatenate([audio["wide-0"][2 * 48000:22 * 48000], np.zeros((48000, 2), np.int16),
                                   audio["wide-1"][5 * 48000:25 * 48000], audio["wide-0"][23040:23040 + 10 * 48000]])
    tracks = call("project.create", id="wide-tracks", width=WIDE[0], height=WIDE[1], frame_rate=time(25))
    music_start = F(10) + F(7, 48000)
    voice, music = {"start": time(0), "source_in": time(1), "duration": time(29)}, {"start": {"num": music_start.numerator, "den": music_start.denominator}, "source_in": time(0), "duration": time(29)}
    tracks = call("timeline.apply", project=tracks, expected_revision=0, operations=[
        {"op": "media.add", "asset": assets["wide-0"]}, {"op": "media.add", "asset": assets["wide-1"]},
        {"op": "tracks.edit", "edit": {"op": "create", "duration": time(40)}},
        {"op": "tracks.edit", "edit": {"op": "add", "track": {"id": "picture", "kind": "video", "locked": False, "enabled": True, "clips": []}}},
        {"op": "tracks.edit", "edit": {"op": "add", "track": {"id": "voice", "kind": "audio", "locked": False, "enabled": True, "clips": []}}},
        {"op": "tracks.edit", "edit": {"op": "add", "track": {"id": "music", "kind": "audio", "locked": False, "enabled": True, "clips": []}}},
        {"op": "tracks.edit", "edit": {"op": "place", "track_id": "picture", "clip": {"id": "shot", "asset_id": "wide-0", "start": time(0), "source_in": time(0), "duration": time(30)}, "collision": "reject"}},
        {"op": "tracks.edit", "edit": {"op": "place", "track_id": "voice", "clip": {"id": "voice-clip", "asset_id": "wide-0", **voice}, "collision": "reject"}},
        {"op": "tracks.edit", "edit": {"op": "place", "track_id": "music", "clip": {"id": "music-clip", "asset_id": "wide-1", **music}, "collision": "reject"}}])
    mix = np.zeros((40 * 48000, 2), np.int64)
    for clip, name in ((voice, "wide-0"), (music, "wide-1")):
        start, offset, count = samples(clip["start"]), samples(clip["source_in"]), samples(clip["duration"])
        mix[start:start + count] += audio[name][offset:offset + count]
    track_pcm = np.clip(mix, -32768, 32767).astype(np.int16)

    def export(name, project, profile, expected, frames, range_=None):
        extension = "wav" if profile == "reference" else "m4a"
        fields = {"project": project, "input_root": str(sources), "output_root": str(output), "output": str(output / f"{name}.{extension}"),
                  "profile": profile, "streams": "audio"}
        if range_:
            fields["range"] = range_
        plan = call("export.inspect", **fields)
        assert plan["video_frames"] == 0 and plan["audio_samples"] == len(expected) and plan["video"] is None
        started = clock.perf_counter()
        receipt = call("export.run", **fields)
        timings[name] = round(clock.perf_counter() - started, 3)
        path = output / f"{name}.{extension}"
        streams = json.loads(subprocess.run(["ffprobe", "-v", "error", "-show_streams", "-of", "json", str(path)], capture_output=True, check=True).stdout)["streams"]
        assert [s["codec_type"] for s in streams] == ["audio"], streams
        decoded = np.frombuffer(ffmpeg(["-i", str(path), "-map", "0:a:0", "-f", "s16le", "-"]), np.int16).reshape(-1, 2)
        if profile == "reference":
            assert streams[0]["codec_name"] == "pcm_s16le" and np.array_equal(decoded, expected), name
        else:
            assert streams[0]["codec_name"] == "aac" and receipt["verification"]["aac_priming_samples"] == 1024
            assert len(decoded) == (len(expected) + 1023) // 1024 * 1024
            actual = decoded[:len(expected)].astype(np.float64)
            error = np.sum((actual - expected) ** 2)
            snr = 10 * math.log10(np.sum(expected.astype(np.float64) ** 2) / error)
            assert snr >= 28, (name, snr)
            lags = {lag: np.mean((actual[16 + lag:len(actual) - 16 + lag] - expected[16:-16]) ** 2) for lag in range(-4, 5)}
            assert min(lags, key=lags.get) == 0, lags
        # Pictures are never decoded or composited: the whole export costs less than a quarter of
        # rendering the same timeline's 1080p reference video, extrapolated from a measured range.
        budgets.check(timings[name] < 0.25 * frames * video_seconds_per_frame, (name, timings[name], video_seconds_per_frame))
        return receipt

    started = clock.perf_counter()
    call("export.run", project=wide, input_root=str(sources), output_root=str(output), output=str(output / "video-sample.mkv"),
         profile="reference", streams="video", range={"start": time(0), "duration": time(2)})
    video_seconds_per_frame = (clock.perf_counter() - started) / 50
    timings["video_reference_seconds_per_frame"] = round(video_seconds_per_frame, 4)

    export("sequence-audio", wide, "reference", sequence_pcm, 1275)
    start, length = F(18), F(5)
    export("sequence-range-audio", wide, "reference", sequence_pcm[int(start * 48000):int((start + length) * 48000)], 125,
           {"start": time(18), "duration": time(5)})
    passed.append("ergonomics.audio_only_sequential_exact_without_video")
    export("tracks-audio", tracks, "reference", track_pcm, 1000)
    export("tracks-aac", tracks, "h264_aac", track_pcm, 1000)
    passed.append("ergonomics.audio_only_tracks_exact_and_aac")

    # In a workspace, prepared and exported files, probed sources and job receipts are reported
    # relative to it, and the relative assets go straight back in; without one they stay absolute.
    space = root / "space"
    space.mkdir()
    for name in ("clip.mp4", "take.mp4"):
        ffmpeg(["-f", "lavfi", "-i", f"testsrc2=s={SMALL[0]}x{SMALL[1]}:r=25:d=1", "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000:d=1",
                "-c:v", "libx264", "-pix_fmt", "yuv420p", "-c:a", "aac", "-ac", "2", str(space / name)])
    inspected = call("media.inspect", workspace=space, path="clip.mp4")
    single = call("media.prepare", workspace=space, path="clip.mp4")
    batch = call("media.prepare", workspace=space, paths=["take.mp4"])
    assert inspected["path"] == "clip.mp4", inspected["path"]
    assert single["converted"] and single["output"] == single["asset"]["path"] == "clip-prepared.mkv", single
    prepared = batch["prepared"][0]
    assert prepared["path"] == "take.mp4" and prepared["result"]["output"] == prepared["result"]["asset"]["path"] == "take-prepared.mkv", batch
    assert batch["operations"] == [{"op": "media.add", "asset": prepared["result"]["asset"]}], batch
    call("session.create", workspace=space, request_id="create", id="space", width=SMALL[0], height=SMALL[1], frame_rate=time(25))
    call("session.apply", workspace=space, project_id="space", request_id="add", expected_revision=0, operations=batch["operations"] + [
        {"op": "media.add", "asset": single["asset"]},
        {"op": "clip.append", "clip": {"id": "a", "asset_id": "clip", "source_in": time(0), "duration": time(1)}},
        {"op": "clip.append", "clip": {"id": "b", "asset_id": "take", "source_in": time(0), "duration": time(1)}}])
    exported = call("export.run", workspace=space, project={"project_id": "space"}, output="cut.wav", profile="reference", streams="audio")
    assert exported["output"] == "cut.wav" and (space / "cut.wav").is_file(), exported
    reports = [inspected, single, batch, exported]
    if call("capabilities", section="jobs")["jobs"]["available"]:
        ticket = call("job.start", workspace=space, request_id="prepare", run="media.prepare", arguments={"path": "clip.mp4", "output": "queued.mkv"})
        waited = {"finished": False}
        while not waited["finished"]:
            waited = call("job.wait", workspace=space, job_id=ticket["job_id"], timeout_seconds=120)
        assert waited["status"] == "completed" and waited["result"]["output"] == waited["result"]["asset"]["path"] == "queued.mkv", waited
        reports += [ticket, waited]
    leaked = [s for s in strings(reports) if str(space).lower() in s.lower()]
    assert not leaked, leaked
    direct = call("media.prepare", path=str(space / "clip.mp4"), input_root=str(space), output_root=str(space), output=str(space / "direct.mkv"))
    assert Path(direct["output"]).is_absolute() and Path(direct["asset"]["path"]).is_absolute(), direct
    shutil.rmtree(space)
    passed.append("ergonomics.workspace_paths_relative")

    assert {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in sources.iterdir()} == originals
    passed.append("ergonomics.sources_preserved")
    report = {"passed": passed, "scope_frames": scope_checks, "audio_only_seconds": timings,
              "sample_frames_compared": len(sequence_pcm) + 5 * 48000 + 2 * len(track_pcm),
              "oracle": "stored responses; luts_scopes exact reference on separately decoded frames; integer PCM sums with final saturation"}
    shutil.rmtree(output)
    (root / "verification.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", type=Path, required=True)
    run(parser.parse_args().output)
