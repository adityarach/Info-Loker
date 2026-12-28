"""Bake original desktop surface swatches. Run with numpy and Pillow."""
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

OUT = Path(__file__).resolve().parents[1] / "apps/info_loker/src/overworld"
N = 224
rng = np.random.default_rng(304751)
y, x = np.indices((N, N))
atlas = np.zeros((1024, 1024, 3), dtype=np.uint8)
orm = np.zeros_like(atlas)


def noise(n):
    # Wrapped, interpolated noise, deterministic at material boundaries.
    a = rng.standard_normal((n, n))
    u, v = x * n / N, y * n / N
    i, j = u.astype(int), v.astype(int)
    fx, fy = u - i, v - j
    return ((1 - fx) * ((1 - fy) * a[j, i] + fy * a[(j+1) % n, i])
            + fx * ((1 - fy) * a[j, (i+1) % n] + fy * a[(j+1) % n, (i+1) % n]))


def put(k, rgb, rough, metal=0, ao=255):
    # Extrude 16 pixels per edge to isolate neighbouring swatches through mip 4.
    a, b = k % 4 * 256, k // 4 * 256
    for target, value in ((atlas, rgb), (orm, np.stack(np.broadcast_arrays(ao, rough, metal, x)[:3], axis=-1))):
        value = np.asarray(value)
        if value.ndim == 2:
            value = value[:, :, None]
        data = np.broadcast_to(value, (N, N, 3)).clip(0, 255).astype(np.uint8)
        target[b:b+256, a:a+256] = np.pad(data, ((16, 16), (16, 16), (0, 0)), mode="edge")


grain = noise(N)
cloud = noise(7) + noise(19) * .45
put(0, 255, 190)
# Lime plaster with a damp plinth, eave shadow and runoff.
streak = noise(37)[0][None, :]
stain = np.clip((y - 171 + cloud * 8 + streak * 4) * .95, 0, 60)
put(1, 248 + grain * 5 + cloud * 5 - stain - 26*np.exp(-y/16), 226, ao=250-stain)
# Overlapping pantiles with a lip, deep channel and nonuniform firing.
u, v = x % 14, y % 16
tile = 220 + 24*np.sin(u*.45) + grain*6 + cloud*5 + rng.normal(0, 9, (14, 16))[y//16, x//14]
put(2, tile + 22*(v == 14) - 62*(v < 2) - 42*(u == 0), 170+cloud*9, ao=np.where(v < 2, 160, 255))


def glazing(k, panes, shop=False):
    frame = (x < 9) | (x >= N-9) | (y < 9) | (y >= N-9) | (abs(y-48)<4)
    frame |= (x % (N//panes)) < (4 if panes > 4 else 7)
    gleam = np.clip(1.1 - y/200 + cloud*.035 + ((x+y*.54) % 134 < 21) * .17, .2, 1.25)
    rgb = np.array([117, 158, 174]) * gleam[..., None]
    rgb[frame] = [54, 56, 51]
    rgb[(y > 213) & (y < 219)] = [220, 215, 193]
    if panes == 8:
        # Independent bays with recessed mullions, lintels and drawn blinds.
        for i, gain in enumerate((1., .85, 1.18, 1.04, .78, .96, 1.2, .84)):
            bay = (x//28 == i) & ~frame
            rgb[bay] *= gain
            if i in (1, 4, 6):
                blind = bay & (y < (74 if i == 4 else 120))
                rgb[blind] = (159 + 16*(y%9<3) + grain*4)[blind, None]
                frame |= blind
        rgb[x%28 < 4] = [191, 189, 173]
    if shop:
        shutter = (y < 61) | (x > 162)
        rgb[shutter] = (154+grain*6-41*(y%6<2)+24*(y%6==2))[shutter, None]
        frame |= shutter
        rgb[(x > 101) & (x < 106) & (y > 110) & (y < 144)] = [241, 213, 147]
    put(k, rgb, np.where(frame, 151, 52), np.where(frame, 113, 0), np.where(frame, 202, 247))


glazing(3, 2)
wood = 1 + .065*streak + .035*grain + .06*np.sin(x*.7 + cloud)
door = Image.fromarray((wood[..., None]*[131, 83, 50]).clip(0, 255).astype('uint8'))
draw = ImageDraw.Draw(door)
draw.rectangle((2, 1, 221, 223), outline="#352923", width=13)
for a in (26, 117):
    for top, bottom in ((19, 55), (65, 141), (151, 208)):
        draw.rectangle((a, top, a+80, bottom), outline="#472b1f", width=4)
        draw.rectangle((a+5, top+4, a+75, bottom-4), outline="#b18052", width=2)
for i in range(5):
    draw.rectangle((30+i*34, 23, 55+i*34, 51), fill="#303b38", outline="#a3785e", width=2)
draw.rectangle((176, 113, 191, 138), fill="#483833")
draw.rectangle((147, 119, 185, 123), fill="#efba6e")
put(4, np.asarray(door), 164)
glazing(5, 3, True)
put(6, (238 + grain*5 - (x%28 < 2)*54)[..., None] * np.where((x//28%2)[..., None], [1, .96, .79], [.83, .27, .16]), 195)
# Road surfaces, with continuous wear along the travel axis.
tracks = 8*np.cos(8*np.pi*x/N) + 6*noise(11)
put(7, 225+tracks+grain*21+cloud*6-42*(grain < -1.8), 214 + 8*grain)
joint = (y%14 < 1) | ((x+(y//14%2)*14)%28 < 1)
put(8, 236+grain*10+cloud*6-joint*55, 215, ao=np.where(joint, 188, 255))
put(9, 218+grain*22+noise(92)*24+cloud*11, 236)
put(10, (226+grain*12+noise(65)*12+cloud*8)[..., None] * [1, 1, .94], 230)
leaves = noise(31)
put(11, 203+leaves*28+noise(81)*18+grain*10, 183, ao=227+leaves*23)
put(12, 213+grain*11+streak*17+cloud*10-44*(np.sin(x*.68+cloud)>.86), 224)
ripples = noise(24)[(y*3)%N, x//3]
put(13, 226+14*ripples+cloud*6, 65+ripples*14)
put(14, 225+grain*4+24*np.sin(2*np.pi*x/8)+cloud*6, 147, 149)
glazing(15, 8)
for name, pixels in (("albedo", atlas), ("orm", orm)):
    Image.fromarray(pixels).save(OUT / f"{name}.png")
