"""Opt-in Mac hardware QA. Only touch the named default device, never volume or rate.

Run from the checkout after building both probes. See docs/QUALITY.md. The
parent owns the temporary HAL change even if the benchmark fails or times out.
"""
import argparse
import ctypes as c
import json
from pathlib import Path
import signal
import subprocess
import sys
import time
from contextlib import contextmanager, ExitStack

MODEL = "Komplete Audio 6 MK2"
PROBE = "target/release/examples/render_probe"
GPU = "target/curado-visual-tests"
U32 = c.c_uint32


def fourcc(name):
    return int.from_bytes(name.encode("ascii"), "big")


class Address(c.Structure):
    _fields_ = [("selector", U32), ("scope", U32), ("element", U32)]

    def __init__(self, selector):
        super().__init__(fourcc(selector), fourcc("glob"), 0)


class Komplete:
    def __init__(self):
        self.hal = c.CDLL("/System/Library/Frameworks/CoreAudio.framework/CoreAudio")
        self.cf = c.CDLL("/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation")
        self.id = self.read(1, "dOut", U32).value
        self.uid = self.string("uid ")
        self.check()

    def read(self, obj, selector, kind):
        result = kind()
        size = U32(c.sizeof(result))
        status = self.hal.AudioObjectGetPropertyData(
            obj, c.byref(Address(selector)), 0, None, c.byref(size), c.byref(result)
        )
        if status or size.value != c.sizeof(result):
            raise RuntimeError(f"HAL read {selector} failed ({status})")
        return result

    def string(self, selector):
        ref = self.read(self.id, selector, c.c_void_p)
        if not ref.value:
            raise RuntimeError("Missing device identity")
        try:
            buf = c.create_string_buffer(1024)
            if not self.cf.CFStringGetCString(ref, buf, c.c_long(len(buf)), 0x08000100):
                raise RuntimeError("Invalid device identity")
            return buf.value.decode()
        finally:
            self.cf.CFRelease(ref)

    def check(self):
        if self.id != self.read(1, "dOut", U32).value or self.string("uid ") != self.uid:
            raise RuntimeError("Default device changed")
        if self.string("lnam") != MODEL or self.read(self.id, "nsrt", c.c_double).value != 48000:
            raise RuntimeError(f"Expected {MODEL} as default output at 48 kHz")

    def busy(self):
        return bool(self.read(self.id, "gone", U32).value)

    def frames(self):
        return self.read(self.id, "fsiz", U32).value

    def set_frames(self, frames):
        # Restore the original device even if it stopped being the default.
        if self.string("uid ") != self.uid:
            raise RuntimeError("Device identity changed, refusing to write")
        value = U32(frames)
        status = self.hal.AudioObjectSetPropertyData(
            self.id, c.byref(Address("fsiz")), 0, None, c.sizeof(value), c.byref(value)
        )
        if status:
            raise RuntimeError(f"HAL refused {frames} frames ({status})")
        for _ in range(100):
            time.sleep(0.02)
            if self.frames() == frames:
                return
        raise RuntimeError(f"HAL did not settle at {frames} frames")


@contextmanager
def period(device, requested, shared):
    device.check()
    original = device.frames()
    target = requested or original
    if target == original:
        yield original, target
        return
    if target not in (128, 256):
        raise RuntimeError("Only 128 and 256 are supported for fixed tests")
    if device.busy() and not shared:
        raise RuntimeError("Audio I/O active. Wait for an idle interface before changing its buffer.")
    print(f"Temporary buffer {original} -> {target} frames", file=sys.stderr, flush=True)
    try:
        device.set_frames(target)
        device.check()
        yield original, target
    finally:
        current = device.frames()
        if current == target:
            device.set_frames(original)
        elif current != original:
            raise RuntimeError(f"Unexpected external buffer change to {current}, originally {original}")
        if device.frames() != original:
            raise RuntimeError(f"Could not restore {original} frames")
        print(f"Verified original {original} frames", file=sys.stderr, flush=True)


def validate(output, target, rate, viewer, seconds=15):
    rows = [json.loads(line) for line in output.splitlines()]
    if len(rows) != (2 if viewer else 1):
        raise RuntimeError(f"Missing or mixed block sizes: {rows}")
    audio = rows[-1]
    expected = dict(kind="silent CoreAudio render", channels=6, sampleRate=48000,
                    sourceRate=48000, stemRate=rate, frames=target, isSlice=False,
                    sliceFrames=0, keyLock=True, restarts=True, visualAnalysis=viewer)
    if any(audio.get(k) != v for k, v in expected.items()) or audio["confirmedStarts"] < 2:
        raise RuntimeError(f"Unexpected stream: {audio}")
    if abs(audio["blocks"] * target / 48000 - seconds) > 0.5:
        raise RuntimeError(f"Unexpected measured duration: {audio}")
    if viewer and (rows[0]["kind"] != "offscreen Metal" or rows[0]["active"] < seconds * 10):
        raise RuntimeError("Insufficient live viewer updates")
    return rows


def stop(child):
    if child.poll() is None:
        child.terminate()
        child.wait(timeout=5)


def measure(device, fixed, target, rate, jobs, viewer, seconds):
    args = [PROBE, "--key-lock", "--restarts", "--stems", "--stem-rate", str(rate)]
    with ExitStack() as stack:
        def launch(command, stdout):
            child = subprocess.Popen(command, stdout=stdout)
            stack.callback(stop, child)
            return child

        load = [launch([PROBE, "--seconds", str(seconds * 30), "--frames", "128", "--stems",
                        "--stem-rate", "44100", "--visuals", "--key-lock", "--restarts"],
                       subprocess.DEVNULL) for _ in range(jobs)]
        args.append("--silent-device")
        if fixed:
            args.extend(["--komplete-frames", str(target), "--device-seconds", str(seconds)])
        if viewer:
            args.extend(["--visual-analysis", "--metal-load"])
        run = launch(args, subprocess.PIPE)
        deadline = time.monotonic() + seconds + 15
        while True:
            device.check()
            if device.frames() != target or any(job.poll() is not None for job in load):
                raise RuntimeError("Device period or background load changed")
            try:
                output, _ = run.communicate(timeout=0.25)
                break
            except subprocess.TimeoutExpired:
                if time.monotonic() > deadline:
                    raise RuntimeError("Probe timed out")
        if run.returncode:
            raise RuntimeError(f"Render failed ({run.returncode})")
        device.check()
        if device.frames() != target:
            raise RuntimeError("Period changed at shutdown")
        return validate(output, target, rate, viewer, seconds)


def interrupted(*_):
    raise KeyboardInterrupt


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--frames", type=int, choices=(128, 256), help="temporary hardware period")
    parser.add_argument("--stem-rate", type=int, choices=(44100, 48000), default=48000)
    parser.add_argument("--jobs", type=int, choices=(0, 1, 2), default=0)
    parser.add_argument("--seconds", type=int, default=15, help="15 to 120 with --frames")
    parser.add_argument("--no-viewer", action="store_true")
    parser.add_argument("--shared", action="store_true",
                        help="only with explicit consent to change a busy interface")
    args = parser.parse_args()
    if not 15 <= args.seconds <= 120 or (not args.frames and args.seconds != 15):
        parser.error("Extended timing needs --frames and 15 to 120 seconds")
    if sys.platform != "darwin" or not Path(PROBE).is_file() or not (args.no_viewer or Path(GPU).is_file()):
        parser.error("Build the Mac probes first")
    for sig in (signal.SIGTERM, signal.SIGHUP):
        signal.signal(sig, interrupted)
    device = Komplete()
    with period(device, args.frames, args.shared) as (original, target):
        rows = measure(device, args.frames, target, args.stem_rate, args.jobs,
                       not args.no_viewer, args.seconds)
    print(json.dumps(dict(device=MODEL, seconds=args.seconds, original=original, observed=target,
                          restored=device.frames(), jobs=args.jobs, runs=rows)))


if __name__ == "__main__":
    try:
        main()
    except RuntimeError as exc:
        sys.exit(str(exc))
