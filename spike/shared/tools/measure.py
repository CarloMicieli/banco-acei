#!/usr/bin/env python3
"""Run an application's benchmark and sample CPU, memory and GPU from outside.

usage: measure.py OUT.json -- command [args...]
The command must accept --bench FILE and exit by itself. Linux; GPU figures need nvidia-smi.
CPU is summed over the process tree: 100 % = one core. Memory is PSS, which shares common pages fairly.
GPU utilisation is for the whole card, so close other GPU users first; 'gpu_baseline' is sampled before the start.
"""
import json, os, statistics as st, subprocess, sys, tempfile, threading, time
out = sys.argv[1]; cmd = sys.argv[sys.argv.index("--") + 1:]
HZ = os.sysconf("SC_CLK_TCK")
def tree(root):
    kids = {}
    for p in filter(str.isdigit, os.listdir("/proc")):
        try: kids.setdefault(int(open(f"/proc/{p}/stat").read().rsplit(")", 1)[1].split()[1]), []).append(int(p))
        except OSError: pass
    r, q = [], [root]
    while q: p = q.pop(); r.append(p); q += kids.get(p, [])
    return r
def cpu(p):
    try: f = open(f"/proc/{p}/stat").read().rsplit(")", 1)[1].split(); return (int(f[11]) + int(f[12])) / HZ
    except OSError: return None
def pss(p):
    try: return next(int(l.split()[1]) for l in open(f"/proc/{p}/smaps_rollup") if l.startswith("Pss:")) / 1024
    except (OSError, StopIteration): return 0
gpu = []
def gpu_loop(stop):
    q = subprocess.Popen(["nvidia-smi", "--query-gpu=utilization.gpu,power.draw,clocks.gr", "--format=csv,noheader,nounits", "-lms", "200"], stdout=subprocess.PIPE, text=True)
    for l in q.stdout:
        gpu.append((time.time() * 1000, *[float(v) for v in l.split(",")]))
        if stop.is_set(): break
    q.terminate()
def vram(pids):
    t = subprocess.run(["nvidia-smi"], capture_output=True, text=True).stdout
    tot = 0
    for l in t.splitlines():
        f = l.split()
        if len(f) > 6 and f[-2].endswith("MiB") and any(x.isdigit() and int(x) in pids for x in f[2:6]): tot += int(f[-2][:-3])
    return tot
stop = threading.Event(); threading.Thread(target=gpu_loop, args=(stop,), daemon=True).start()
time.sleep(4); base = list(gpu)
fd, res = tempfile.mkstemp(suffix=".json"); os.close(fd)
t0 = time.time(); proc = subprocess.Popen(cmd + ["--bench", res])
smp, last, peak_vram, names, n = [], {}, 0, set(), 0
while proc.poll() is None:
    now = time.time() * 1000; pids = tree(proc.pid); d = 0
    for p in pids:
        c = cpu(p)
        if c is not None: d += max(0, c - last.get(p, 0)); last[p] = c
        try: names.add(open(f"/proc/{p}/comm").read().strip())
        except OSError: pass
    smp.append((now, d, sum(map(pss, pids))))
    n += 1
    if n % 10 == 0: peak_vram = max(peak_vram, vram(set(pids)))
    if time.time() - t0 > 180: proc.kill(); sys.exit("timeout")
    time.sleep(.2)
stop.set()
if proc.returncode: sys.exit(f"application failed: {proc.returncode}")
r = json.load(open(res)); os.unlink(res)
pct = lambda v, q: sorted(v)[min(len(v) - 1, int(len(v) * q))] if v else None
R = lambda v: None if v is None else round(v, 3)
rep = {k: r.get(k) for k in ("app", "width", "height", "startup_ms")} | {"command": cmd, "processes": sorted(names), "peak_vram_mib": peak_vram,
       "gpu_baseline": {"util_pct": R(st.mean(g[1] for g in base)), "power_w": R(st.mean(g[2] for g in base))}, "phases": {}}
for p in r["phases"]:
    a, b = p["start_unix_ms"], p["end_unix_ms"]
    s = [x for x in smp if a <= x[0] <= b]; g = [x for x in gpu if a + 300 <= x[0] <= b]
    iv, w = p.get("intervals_ms", []), p.get("work_ms", [])
    rep["phases"][p["name"]] = {
        "frames": p["frames"], "fps": R(p["frames"] / ((b - a) / 1000)),
        "interval_avg": R(st.mean(iv)) if iv else None, "interval_p99": R(pct(iv, .99)), "interval_max": R(max(iv)) if iv else None,
        "work_avg": R(st.mean(w)) if w else None, "work_p99": R(pct(w, .99)), "work_max": R(max(w)) if w else None,
        "cpu_pct": R(100 * sum(x[1] for x in s[1:]) / ((s[-1][0] - s[0][0]) / 1000)) if len(s) > 2 else None,
        "pss_mib": R(st.mean(x[2] for x in s)) if s else None,
        "gpu_util_pct": R(st.mean(x[1] for x in g)) if g else None, "gpu_power_w": R(st.mean(x[2] for x in g)) if g else None, "gpu_clock_mhz": R(st.mean(x[3] for x in g)) if g else None}
t = r.get("transitions", [])
if t:
    for k in ("update_ms", "latency_ms"):
        v = [x[k] for x in t]; rep[k] = {"n": len(v), "avg": R(st.mean(v)), "median": R(st.median(v)), "max": R(max(v))}
json.dump(rep, open(out, "w"), indent=1); print(json.dumps(rep, indent=1))
