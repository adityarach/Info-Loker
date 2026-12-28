"""Validate F10 replay logs and report frame intervals without third-party packages."""
import argparse
import csv
from math import ceil
from pathlib import Path
from statistics import median

ROOT = Path(__file__).resolve().parents[1]
PROFILES = ("standar", "hemat", "tinggi")


def summarize(folder):
    peak = int((folder / "peak.txt").read_text().split("=")[1]) / 2**30
    runs = {i: [] for i in (1, 2, 3)}
    cameras = []
    with (folder / "run.csv").open(encoding="utf-8-sig") as source:
        for row in csv.reader(source):
            if not row:
                continue
            if row[0] == "READY":
                cameras.append(row[2:])
            elif row[0] == "FRAME":
                _, run, sec, ms, x, y, count, settled = row
                runs[int(run)].append((float(sec), float(ms), int(x), int(y),
                                        int(count), int(settled)))
    if len(cameras) != 3 or any(c != cameras[0] for c in cameras):
        raise ValueError(f"{folder}: missing run or inconsistent camera")
    for n, frames in runs.items():
        if not frames or frames[0][0] != 0:
            raise ValueError(f"{folder}: run {n} has no starting frame")
        for prev, curr in zip(frames, frames[1:]):
            if abs((curr[0] - prev[0]) * 1000 - prev[1]) > 0.002:
                raise ValueError(f"{folder}: missing frame in run {n}")
        duration = frames[-1][0] + frames[-1][1] / 1000
        if frames[-1][0] >= 60 or duration < 59.99999:
            raise ValueError(f"{folder}: incomplete run {n}")
        edges = [b[0] for a, b in zip(frames, frames[1:]) if a[2:4] != b[2:4]]
        if len(edges) != 1:
            raise ValueError(f"{folder}: expected one crossing in run {n}")
        edge = edges[0]
        times = sorted(f[1] for f in frames)
        near_edge = max(f[1] for f in frames if abs(f[0] - edge) <= 1)
        worst = max(frames, key=lambda f: f[1])
        yield (n, len(times), round(duration, 3), round(median(1000 / t for t in times), 2),
               round(len(times) / duration, 2), round(times[ceil(len(times) * .95) - 1], 2),
               round(edge, 3), round(near_edge, 2), round(worst[1], 2), round(worst[0], 3),
               sum(t > 50 for t in times), min(f[4] for f in frames), round(peak, 3))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=ROOT / "dist/benchmark")
    parser.add_argument("--label", default="tb")
    parser.add_argument("--profiles", nargs="+", choices=PROFILES, default=PROFILES)
    args = parser.parse_args()
    print("profile,run,frames,seconds,median_fps,mean_fps,p95_ms,edge_s,edge_max_ms,"
          "max_ms,max_at_s,over_50ms,min_cells,process_peak_gib")
    for name in args.profiles:
        for sample in summarize(args.root / f"{args.label}-{name}-timing"):
            print(name, *sample, sep=",")


if __name__ == "__main__":
    main()
