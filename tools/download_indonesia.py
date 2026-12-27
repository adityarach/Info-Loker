"""Resume the full Geofabrik Indonesia extract on Windows, independently of the game.

Run python tools/download_indonesia.py. Use --status to inspect without networking.
An unfinished snapshot remains pinned until it has been verified.
"""
import concurrent.futures
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import sys
import threading
import time
import urllib.request


DATA = Path(__file__).resolve().parents[1] / "data"
BASE = "https://download.geofabrik.de/asia/indonesia/"
DEST = DATA / "indonesia-latest.osm.pbf"
WORK = DATA / "geofabrik"
META = WORK / "snapshot.json"
STATE = WORK / "status.json"
SIZE = 32 * 1024 * 1024
BLOCK = 64 * 1024
LOG = threading.Lock()


def write_json(path, data):
    tmp = path.with_suffix(".tmp")
    tmp.write_text(json.dumps(data, indent=2) + "\n", encoding="utf8")
    tmp.replace(path)


def request(url, method="GET", **headers):
    headers.update({"User-Agent": "InfoLoker/1.0 (desktop map import)", "Accept-Encoding": "identity"})
    return urllib.request.urlopen(urllib.request.Request(url, headers=headers, method=method), timeout=60)


def snapshot():
    if META.exists():
        info = json.loads(META.read_text())
    else:
        with request(BASE + DEST.name, "HEAD") as response:
            name = response.url.split("/")[-1]
        if not re.fullmatch(r"indonesia-\d{6}\.osm\.pbf", name):
            raise ValueError("Redirect Geofabrik tidak menunjukkan versi bertanggal")
        with request(BASE + name, "HEAD") as response:
            length = int(response.headers["Content-Length"])
        with request(BASE + name + ".md5") as response:
            checksum, filename = response.read(256).decode().split()
        if filename != name:
            raise ValueError("Nama berkas checksum berbeda")
        info = dict(name=name, length=length, md5=checksum)
    if not (re.fullmatch(r"indonesia-\d{6}\.osm\.pbf", info["name"])
            and re.fullmatch(r"[0-9a-f]{32}", info["md5"]) and info["length"] > 0):
        raise ValueError("Metadata Geofabrik tidak valid")
    write_json(META, info)
    return info


def log(text):
    with LOG:
        print(time.strftime("%Y-%m-%d %H:%M:%S"), text, flush=True)


def download(name, length, part):
    path, start, end = part
    for attempt in range(15):
        offset = start + (path.stat().st_size if path.exists() else 0)
        if offset == end:
            return
        if offset > end:
            raise ValueError(f"Ukuran berlebih {path}")
        try:
            with request(BASE + name, Range=f"bytes={offset}-{end-1}") as src:
                if src.status != 206 or src.headers.get("Content-Range") != f"bytes {offset}-{end-1}/{length}":
                    raise ValueError("Rentang data dari server berbeda")
                with path.open("ab", buffering=0) as out:
                    while offset < end:
                        buf = src.read(min(BLOCK, end-offset))
                        if not buf:
                            raise ConnectionError("Transfer terputus")
                        if out.write(buf) != len(buf):
                            raise OSError("Gagal menulis potongan peta")
                        offset += len(buf)
                return
        except OSError as exc:
            if attempt == 14:
                raise
            log(f"{path.name} {exc}. Mencoba lagi")
            time.sleep(min(300, 2**attempt))


def check(path, info):
    if path.stat().st_size != info["length"]:
        return False
    with path.open("rb") as f:
        return hashlib.file_digest(f, "md5").hexdigest() == info["md5"]


def run():
    info = snapshot()
    name, total = info["name"], info["length"]
    parts = [(WORK / f"{name}.{start:012}.part", start, min(start + SIZE, total))
             for start in range(0, total, SIZE)]
    # The initial partial file was independently checked against a server range.
    seed = DATA / (DEST.name + ".partial")
    if (not DEST.exists() and not parts[0][0].exists() and name == "indonesia-261226.osm.pbf"
            and seed.exists() and seed.stat().st_size == 5677056
            and hashlib.sha256(seed.read_bytes()).hexdigest() ==
            "157eb879eb88fa7b7fe54991bf5241bc44a466c14ff5a6cf826c518cd85a5906"):
        shutil.copyfile(seed, parts[0][0])
    def received():
        return sum(p.stat().st_size for p, _, _ in parts if p.exists())

    initial = received()
    begin = time.monotonic()

    def status(stage):
        amount = total if stage == "verified" else received()
        speed = int((amount-initial) / max(1, time.monotonic()-begin))
        write_json(STATE, dict(info, stage=stage, downloaded=amount, percent=round(100*amount/total, 2),
                               bytes_per_second=speed, updated=time.strftime("%Y-%m-%d %H:%M:%S"),
                               pid=os.getpid()))

    if DEST.exists():
        if not check(DEST, info):
            raise FileExistsError(f"Berkas yang berbeda sudah ada di {DEST}")
        status("verified")
        return
    if shutil.disk_usage(DATA).free < total*2-initial:
        raise OSError("Ruang penyimpanan tidak cukup untuk menggabungkan data")
    status("downloading")
    with concurrent.futures.ThreadPoolExecutor(max_workers=4) as pool:
        jobs = [pool.submit(download, name, total, p) for p in parts]
        while jobs:
            done, jobs = concurrent.futures.wait(jobs, timeout=10, return_when=concurrent.futures.FIRST_COMPLETED)
            for job in done:
                job.result()
            status("downloading")
    status("checking")
    tmp = WORK / (name + ".assembling")
    with tmp.open("wb") as out:
        for path, start, end in parts:
            if path.stat().st_size != end-start:
                raise ValueError(f"Potongan tidak lengkap {path}")
            with path.open("rb") as src:
                shutil.copyfileobj(src, out, 1024*1024)
        out.flush()
        os.fsync(out.fileno())
    if not check(tmp, info):
        raise ValueError("Checksum tidak cocok. Berkas tidak dipasang.")
    tmp.rename(DEST)
    status("verified")
    log(f"Selesai {DEST} MD5 {info['md5']}")
    for path, _, _ in parts:
        path.unlink()


if __name__ == "__main__":
    if "--status" in sys.argv:
        print(STATE.read_text() if STATE.exists() else "Belum ada status")
        sys.exit()
    import msvcrt
    WORK.mkdir(exist_ok=True, parents=True)
    with (WORK / "lock").open("a+b") as lock:
        lock.seek(0)
        msvcrt.locking(lock.fileno(), msvcrt.LK_NBLCK, 1)
        try:
            run()
        except Exception as exc:
            log(str(exc))
            write_json(STATE, dict(stage="error", message=str(exc)))
            raise
