#!/usr/bin/env python3
"""Prepara un video 360 de la GoPro Max para Reco.
1) mide cuanto gira la imagen durante el partido, 2) la corrige y recorta 150 grados de pista.
Uso:  python3 preparar-gopro.py "video.mp4" [centro]
centro = grados desde el centro de la imagen hasta el centro de la pista (0 si la lente mira al centro; + derecha, - izquierda)."""
import json, os, subprocess, sys, tempfile
if len(sys.argv) < 2: sys.exit(__doc__)
video = os.path.abspath(sys.argv[1]); centro = float(sys.argv[2]) if len(sys.argv) > 2 else 0.0
binr = os.path.expanduser("~/Reco/entorno/bin/")
if not os.path.exists(binr + "ffmpeg"): binr = ""
FF, FP = binr + "ffmpeg", binr + "ffprobe"
if not os.path.exists(video): sys.exit("No encuentro el video: " + video)
info = json.loads(subprocess.check_output([FP, "-v", "error", "-select_streams", "v:0", "-show_entries", "stream=width,height:format=duration", "-of", "json", video]))
W, H = info["streams"][0]["width"], info["streams"][0]["height"]; dur = float(info["format"]["duration"])
if W != 2 * H: sys.exit("Este video mide %dx%d: no es un 360 equirectangular (tiene que ser el doble de ancho que de alto)." % (W, H))
even = lambda v: int(round(v / 2.0)) * 2
w, h, y = even(W * 150 / 360.0), even(H * 60 / 180.0), even(H * 68 / 180.0)

print("1 de 2: midiendo el giro de la imagen...", flush=True)
n, rows, step = 1344, 12, 10
size = n * rows
def muestra(t):
    return subprocess.run([FF, "-v", "error", "-noaccurate_seek", "-ss", "%.2f" % t, "-i", video, "-an", "-frames:v", "1", "-vf",
        "crop=iw:%d:0:%d,scale=%d:%d:flags=area,format=gray" % (even(H * 25 / 180.0), even(H * 60 / 180.0), n, rows),
        "-f", "rawvideo", "-"], stdout=subprocess.PIPE).stdout[:size]
from concurrent.futures import ThreadPoolExecutor
with ThreadPoolExecutor(3) as ex:
    frames = list(ex.map(muestra, range(0, max(int(dur) - 2, 1), step)))
while frames and len(frames[-1]) != size: frames.pop()
if not frames or any(len(f) != size for f in frames): sys.exit("No he podido leer el video entero. Mandale estas lineas a Claude.")
def cost(a, b, s):
    t = 0
    for r in range(rows):
        o = r * n; A = a[o:o + n]; B = b[o:o + n]; k = s % n; B = B[k:] + B[:k]
        t += sum(map(abs, map(int.__sub__, A, B)))
    return t
pos = [0.0]; ref, base = frames[0], 0.0
for f in frames[1:]:
    c = int(round(pos[-1] - base)); d = {s: cost(ref, f, s) for s in range(c - 8, c + 9)}
    m = min(d, key=d.get)
    if m - 1 in d and m + 1 in d:
        den = d[m - 1] - 2 * d[m] + d[m + 1]; sub = 0.5 * (d[m - 1] - d[m + 1]) / den if den else 0.0
    else: sub = 0.0
    pos.append(base + m + sub)
    if abs(pos[-1] - base) > 40: ref, base = f, pos[-1]
gx = [p * W / n for p in pos]
print("   giro total: %.1f grados" % (gx[-1] * 360 / W))
x0 = W / 2.0 + centro * W / 360.0 - w / 2.0
def at(t):
    i = min(int(t / step), len(gx) - 1); j = min(i + 1, len(gx) - 1)
    return x0 + gx[i] + (gx[j] - gx[i]) * min(max(t / step - i, 0), 1)
xs = [at(i * 0.1) for i in range(int(dur * 10) + 1)]
if min(xs) < 0 or max(xs) > W - w: print("   AVISO: la pista llega al borde de la imagen; una parte puede quedar sin corregir.")
last = even(min(max(xs[0], 0), W - w)); first = last; cmds = []
for i, v in enumerate(xs):
    e = even(min(max(v, 0), W - w))
    if abs(v - last) > 1.5 and e != last: cmds.append("%.1f crop x %d;" % (i * 0.1, e)); last = e
if os.environ.get("SOLO_MEDIR"): print(json.dumps([round(g, 1) for g in gx])); sys.exit()
tmp = tempfile.mkdtemp(); open(os.path.join(tmp, "c.txt"), "w").write("\n".join(cmds) + "\n" if cmds else "0.0 crop x %d;\n" % first)
base_name = os.path.splitext(video)[0]; out = base_name + " - campo.mp4"
print("2 de 2: recortando la pista (%dx%d)..." % (w, h), flush=True)
vf = "sendcmd=f=c.txt,crop=%d:%d:%d:%d" % (w, h, first, y)
extra = os.environ.get("LIMITE", "").split()
for hw, enc in ((["-hwaccel", "videotoolbox"], ["-c:v", "hevc_videotoolbox", "-b:v", "30M", "-tag:v", "hvc1", "-pix_fmt", "yuv420p"]), ([], ["-c:v", "libx264", "-preset", "veryfast", "-crf", "19", "-pix_fmt", "yuv420p"])):
    r = subprocess.run([FF, "-v", "error", "-stats", "-y"] + hw + ["-i", video] + extra + ["-map", "0:v:0", "-map", "0:a:0?", "-vf", vf] + enc + ["-c:a", "aac", "-movflags", "+faststart", out], cwd=tmp)
    if r.returncode == 0: break
else: sys.exit("FALLO al recortar: copia estas lineas y mandaselas a Claude.")
import math
q = math.pi / 180; la = lambda py: 90 - py * 180.0 / H
cal = {"lenses": [{"width": w, "height": h, "fx": float(w), "fy": float(h), "cx": w / 2.0, "cy": h / 2.0, "distortion": [0.0] * 4, "correction": 0.0}],
       "projection": {"type": "equirectangular", "lon_min": -w * 180.0 / W * q, "lon_max": w * 180.0 / W * q, "lat_min": la(y + h) * q, "lat_max": la(y) * q}, "framing": {}}
cj = os.path.join(os.path.dirname(video), "gopro.json")
if not os.path.exists(cj): json.dump(cal, open(cj, "w"))
print("\nLISTO\n  Video para Reco: %s\n  Calibracion:     %s" % (out, cj))
