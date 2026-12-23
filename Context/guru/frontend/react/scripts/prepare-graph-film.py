"""Build the optional Graph film mix with Kokoro v1.0, numpy, scipy, soundfile and ffmpeg.
Run after prepare-graph-score.sh, passing the directory containing the ONNX model and voices.
The mix uses Scott Buckley's Adrift Among Infinite Stars, CC BY 4.0, edited and mixed with speech.
"""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

import kokoro_onnx
import numpy as np
import onnxruntime as ort
from scipy import signal
import soundfile as sf

root = Path(__file__).resolve().parents[1] / "src"
assets = root / "pages/graph"
lines = json.loads((root / "services/graph/filmLines.json").read_text())
models = Path(sys.argv[1])
options = ort.SessionOptions()
options.intra_op_num_threads = 3
options.inter_op_num_threads = 1
# Limit CPU use on shared build hosts.
session = ort.InferenceSession(
    str(models / "kokoro-v1.0.onnx"), sess_options=options, providers=["CPUExecutionProvider"])
voices = models / "voices-v1.0.bin"
engine = kokoro_onnx.Kokoro.from_session(session, str(voices))
with np.load(voices) as bank:
    voice = bank["am_onyx"] * .73 + bank["am_santa"] * .27

rate = 48000
t = np.arange(69 * rate) / rate
speech = np.zeros_like(t)
duck = np.ones_like(t)
for i, (start, text) in enumerate(lines):
    samples, sr = engine.create(text, voice=voice, speed=.93, lang="en-us")
    samples = signal.resample_poly(samples, 2, 1)
    end = lines[i + 1][0] if i + 1 < len(lines) else 68
    duration = min((len(samples) / rate) * 1.035, end - start - .38)
    x = signal.resample(samples, round(rate * duration))
    x = signal.sosfilt(signal.butter(2, 72, "highpass", fs=rate, output="sos"), x)
    x = np.tanh(.23 * x / np.std(x))
    x[:480] *= np.linspace(0, 1, 480)
    x[-1200:] *= np.linspace(1, 0, 1200)
    offset = round(start * rate)
    speech[offset:offset + len(x)] = x
    duck = np.minimum(duck, np.interp(t, [start-.55, start, start+duration, start+duration+.85], [1,.34,.34,1]))
    print(text, round(duration, 2), flush=True)

ffmpeg = os.environ.get("FFMPEG", "ffmpeg")
def run(*args):
    return subprocess.check_output([ffmpeg, "-loglevel", "error", "-y", *args])

raw = run("-i", str(assets/"adrift.mp3"), "-ss", "86", "-t", "69", "-ar", str(rate), "-ac", "2", "-f", "f32le", "-")
score = np.frombuffer(raw, dtype="<f4").reshape(-1, 2)
mix = score * (.36 * duck[:, None])
# Gentle stereo reflections leave the narrator centred.
for side, delay in enumerate([.082, .119]):
    mix[:, side] += speech + .085 * np.roll(speech, round(delay * rate))
# A low, resolving fifth under the word Vault, then a softer reprise at the pullback.
for cue, gain in [(2.25, .105), (15.9, .09), (32.5, .08), (52.6, .09), (61.9, .1)]:
    u = np.maximum(t - cue, 0)
    swell = (1 - np.exp(-u * 5)) * np.exp(-u * .82)
    mix += (gain * swell * (np.sin(2*np.pi*55*u) + .48*np.sin(2*np.pi*82.41*u)))[:, None]
# Synchronized mechanical ticks resolve into a sustained harmonic at the reveal.
for beat in range(20):
    offset = round((32.6 + beat) * rate)
    u = t[:rate//2]
    strike = np.exp(-u*56) * (np.sin(2*np.pi*1270*u) + .47*np.sin(2*np.pi*2561*u))
    mix[offset:offset+len(u)] += strike[:,None] * (.033 + beat*.002) * (1 if beat%2 else .8)
for n, hz in enumerate([110, 164.81, 220, 329.63, 440]):
    u = np.maximum(0, t - 52.6 - n*.24)
    mix += (.047*np.sin(2*np.pi*hz*u)*(1-np.exp(-u*9))*np.exp(-u*.47))[:,None]
mix *= np.interp(t, [0, 1.4, 65, 69], [0, 1, 1, 0])[:, None]
with tempfile.TemporaryDirectory() as directory:
    wav = Path(directory) / "film.wav"
    sf.write(wav, mix, rate, subtype="FLOAT")
    run("-i", str(wav), "-af", "alimiter=limit=0.84:level=false:latency=true", "-b:a", "160k",
        "-metadata", "comment=Music: Adrift Among Infinite Stars by Scott Buckley, https://www.scottbuckley.com.au/library/adrift-among-infinite-stars/ CC BY 4.0, edited. Narration: Kokoro.",
        str(assets/"vault-film.mp3"))
