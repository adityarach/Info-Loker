"""Build the Info Loker desktop atlas from OSM relation 304751 + Mapzen terrain.
Run in repo root with numpy, requests, Pillow, shapely and mapbox-vector-tile.
"""
import concurrent.futures
import io
import math
from pathlib import Path
import time
import xml.etree.ElementTree as ET

import requests

OUT = Path("apps/info_loker/assets/indonesia")
RAW = Path("data/atlas")
RAW.mkdir(exist_ok=True, parents=True)
OUT.mkdir(exist_ok=True, parents=True)
API = "https://api.openstreetmap.org/api/0.6/"
PLANET = "https://tiles.openfreemap.org/planet"
UA = "InfoLoker-Atlas/1.0 (+https://github.com/adityarach/Info-Loker)"


def get(url, path):
    if path.is_file() and path.stat().st_size:
        return path.read_bytes()
    for attempt in range(4):
        try:
            r = requests.get(url, headers={"User-Agent": UA}, timeout=32)
            r.raise_for_status()
            data = r.content
            path.write_bytes(data)
            return data
        except requests.RequestException:
            if attempt == 3:
                raise
            time.sleep(2**attempt)


def xy(lon, lat, zoom):
    return ((lon + 180) / 360 * 2**zoom,
            (1 - math.asinh(math.tan(math.radians(lat))) / math.pi) * 2**(zoom-1))


def location(node):
    return float(node.get("lon")), float(node.get("lat"))


def tags(elem):
    return {t.get("k"): t.get("v") for t in elem.findall("tag")}


def source():
    import json
    root = ET.fromstring(get(API+"relation/304751/full", Path("data/304751.osm")))
    country = root.find("relation[@id='304751']")
    relation_ids = {m.get("ref") for m in country.findall("member[@role='subarea']")}
    provinces = [r for r in root.findall("relation") if r.get("id") in relation_ids]
    assert len(provinces) == len(relation_ids) == 38
    centres = [m.get("ref") for r in provinces for m in r.findall("member[@role='admin_centre']")]
    nodes = ET.fromstring(get(API + "nodes?nodes=" + ",".join(centres), RAW/"centres.osm"))
    towns = {n.get("id"): n for n in nodes.findall("node")}
    lines = []
    for r in provinces:
        options = [towns[m.get("ref")] for m in r.findall("member[@role='admin_centre']")]
        n = next((n for n in options if tags(n).get("name") == "Mamuju"), options[0])
        row = [tags(r)["ISO3166-2"], tags(r)["name"], tags(n)["name"], *location(n)]
        lines.append("\t".join(map(str, row)))
    lines.sort()
    (OUT/"places.tsv").write_text("\n".join(lines)+"\n", encoding="utf8")
    url = json.loads(get(PLANET, RAW/"planet.json"))["tiles"][0]
    print("Relation", country.get("version"), url, flush=True)
    tasks = set()
    def include(z,x,y,folder):
        tasks.add((url.format(z=z,x=x,y=y),folder/f"{z}-{x}-{y}.mvt"))
        dz = min(z,12)
        dx,dy = x >> (z-dz), y >> (z-dz)
        tasks.add((f"https://s3.amazonaws.com/elevation-tiles-prod/terrarium/{dz}/{dx}/{dy}.png",
                   folder/f"{dz}-{dx}-{dy}.png"))
    # Two offline checks outside the packaged z14 vector tiles.
    for lon, lat in [(106.7953, -6.29194), (108.38, 3.94)]:
        dx, dy = map(int, xy(lon, lat, 12))
        tasks.add((f"https://s3.amazonaws.com/elevation-tiles-prod/terrarium/12/{dx}/{dy}.png",
                   OUT/f"12-{dx}-{dy}.png"))
    for x in range(97,115):
        for y in range(61,69):
            include(7,x,y,RAW)
    for row in lines:
        code,_,_,lon,lat = row.split("\t")
        u,v = xy(float(lon),float(lat),14)
        # Cover the full 7 x 7 cell window for each entry location.
        x,y = int(u*8),int(v*8)
        for i in range((x-3)//8,(x+3)//8+1):
            for j in range((y-3)//8,(y+3)//8+1):
                include(14,i,j,OUT)
        if code == "ID-JK":
            for i in range(int(u)-1,int(u)+2):
                for j in range(int(v)-1,int(v)+2):
                    include(14,i,j,OUT)
    with concurrent.futures.ThreadPoolExecutor(5) as pool:
        results = [pool.submit(get,*t) for t in sorted(tasks)]
        for idx,res in enumerate(results):
            res.result()
            if idx % 50 == 0:
                print(idx, "/", len(tasks), flush=True)
    return root, country



def rings(root,country):
    from shapely.geometry import LineString
    from shapely.ops import linemerge
    coords = {n.get("id"):location(n) for n in root.findall("node")}
    ways = {w.get("id"):[coords[n.get("ref")] for n in w.findall("nd")] for w in root.findall("way")}
    for role in ("outer","inner"):
        chains = linemerge([LineString(ways[m.get("ref")])
                            for m in country.findall(f"member[@role='{role}']")])
        for chain in getattr(chains,"geoms",[chains]):
            assert chain.is_closed
            yield list(chain.coords)


def atlas(root,country):
    import mapbox_vector_tile
    import numpy as np
    from PIL import Image, ImageDraw
    lines = list(rings(root,country))
    (OUT/"border.tsv").write_text("".join(
        " ".join(f"{x},{y}" for x,y in ring)+"\n" for ring in lines), encoding="utf8")
    size=(4608,2048)
    result = Image.new("RGB",size)
    dem = Image.new("I;16",size)
    for x in range(97,115):
        for y in range(61,69):
            tile = RAW/f"7-{x}-{y}"
            data = mapbox_vector_tile.decode(tile.with_suffix(".mvt").read_bytes(),
                                            default_options={"y_coord_down":True})
            rgb=np.asarray(Image.open(tile.with_suffix(".png")),dtype=np.float32)
            height=rgb[:,:,0]*256+rgb[:,:,1]-32768+rgb[:,:,2]/256
            offset=((x-97)*256,(y-61)*256)
            dem.paste(Image.fromarray((height.clip(-12000,8500)+12000).astype("uint16")),offset)
            dy,dx=np.gradient(height)
            h=height.clip(0,4000)/4000
            shade=np.clip((dx+dy)/270,-.35,.30)
            low=np.array([68,155,121])
            high=np.array([252,227,165])
            color=(low+(high-low)*np.sqrt(h[:,:,None]))*(1+shade[:,:,None])
            sea=np.array([17,64,85])+np.array([11,42,50])*(1+height.clip(-2200,0)/2200)[:,:,None]
            mask=Image.new("1",(256,256))
            draw=ImageDraw.Draw(mask)
            layer=data.get("water",{})
            for f in layer.get("features",[]):
                g=f["geometry"]
                if g["type"] not in ("Polygon","MultiPolygon"):
                    continue
                polygons=g["coordinates"]
                if g["type"]=="Polygon":
                    polygons=[polygons]
                for polygon in polygons:
                    for idx,ring in enumerate(polygon):
                        draw.polygon([(round(a*256/layer["extent"]),round(b*256/layer["extent"]))
                                      for a,b in ring],fill=int(idx==0))
            pixels=np.where(np.asarray(mask)[:,:,None],sea,color)
            result.paste(Image.fromarray(pixels.clip(0,255).astype("uint8")),offset)
    from PIL import ImageChops
    inside=Image.new("1",size)
    for ring in lines:
        pts=[((x-97)*256,(y-61)*256) for x,y in (xy(a,b,7) for a,b in ring)]
        sub=Image.new("1",size)
        ImageDraw.Draw(sub).polygon(pts,fill=1)
        inside=ImageChops.logical_xor(inside,sub)
        ImageDraw.Draw(result).line(pts,fill=(102,186,193),width=2)
    muted=Image.blend(result,Image.new("RGB",size,(9,28,42)),.65)
    Image.composite(result,muted,inside).save(OUT/"atlas.png")
    dem.save(OUT/"relief.png")
    print("Atlas selesai",len(lines),"rings",sum(map(len,lines)),"points")


if __name__ == "__main__":
    atlas(*source())
