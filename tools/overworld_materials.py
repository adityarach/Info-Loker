"""Bake original desktop surface swatches. Run with numpy and Pillow."""
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

OUT = Path(__file__).resolve().parents[1] / "apps/info_loker/src/overworld"
N = 224
rng = np.random.default_rng(304751)
y, x = np.indices((N, N))
atlas = np.zeros((1792, 1024, 3), dtype=np.uint8)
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
    # Soft sky, neighbouring eaves and curtains behind individual panes.
    gleam = np.clip(1.08 - y/235 + cloud*.038, .25, 1.16)
    rgb = np.array([114, 151, 161]) * gleam[..., None]
    eaves = y > (114 + noise(15)[0]*6 + 13*np.sin(x/34))
    rgb[eaves] *= [.69, .72, .67]
    if panes == 2:
        curtain = (y>51) & (np.minimum(x,N-x)<(36+13*np.cos(y/34)))
        folds = .81 + .13*np.sin(x*.63 + y*.04) + grain*.02
        rgb[curtain] = (np.array([184, 169, 144])*folds[..., None])[curtain]
        rgb[(x>113) & ~curtain] *= .83
    if shop:
        for level in (154, 202):
            for i in range(18):
                a = 10 + i*8
                h = int(rng.integers(10, 32))
                rgb[level-h:level, a:a+6] = rng.choice([50, 90, 135], size=3)
            rgb[level:level+4, :163] = [69, 65, 54]
    rgb[frame] = [54, 56, 51]
    rgb[(x% (N//panes)==5) & frame] = [107, 107, 101]
    rgb[(y==50) | (y==7)] = [130, 129, 110]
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
# Worn tyre paths, repairs and hairline cracks, shared by colour and relief.
seam = abs(x - (86 + 22*np.sin(y*.056) + 5*noise(22) + noise(81)))
cracks = (seam < 1.6) & (y>19) & (y<204)
repairs = (noise(6) + noise(39)*.1 > 1.36)
wear = 17*repairs + 72*cracks
put(7, 225+tracks+grain*21+cloud*6-42*(grain < -1.8)-wear, 214 + 8*grain-26*repairs)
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

# Architectural surfaces. The nominal width is fitted to each facade bay in Rust.
mortar = (y % 12 < 1) | ((x + 12*(y//12 % 2)) % 24 < 1)
firing = rng.normal(0, 9, (19, 10))[y//12, (x + 12*(y//12 % 2))//24]
brick = (222 + firing + grain*9 + cloud*8)[..., None] * np.array([1., .94, .88])
brick[mortar] = [162, 165, 167]
put(16, brick, 224, ao=np.where(mortar, 185, 255))
boards = 225 + grain*6 + 13*noise(43)[y//8, x] + rng.normal(0, 8, 16)[x//14]
put(17, boards - 89*(x%14 == 0) + 24*(x%14 == 1), 186, ao=np.where(x%14 == 0, 156, 255))


def panel(base):
    im = Image.new("RGB", (N, N), base)
    return im, ImageDraw.Draw(im)


def bake(k, im, rough=169, metal=0):
    rgb = np.asarray(im).astype(float)
    # Contact shadow under the lintel and small variations in paint.
    rgb += (grain*3 + cloud*3 - 32*np.exp(-y/15))[..., None]
    put(k, rgb, rough, metal, ao=245-54*np.exp(-y/9))


def label(draw, text, pos, size, ink):
    font = ImageFont.truetype(str(OUT.parents[1] / "assets/fonts/Poppins-Bold.ttf"), size)
    draw.text(pos, text, font=font, fill=ink, anchor="mm")


# Timber jalousies with transom, sunlit slats and a deep reveal.
im, d = panel("#493228")
for a in [9, 115]:
    d.rectangle((a, 8, a+99, 214), fill="#291f1b", outline="#ad7950", width=4)
    for i in range(4):
        d.rectangle((a+8+i*22, 14, a+25+i*22, 41), fill="#7e9996", outline="#38271f", width=2)
    for j in range(55, 201, 9):
        d.rectangle((a+8, j, a+91, j+6), fill="#866044")
        d.line((a+8, j, a+91, j), fill="#c6966a", width=2)
    d.rectangle((a+4, 45, a+95, 51), fill="#b48361")
bake(18, im)

# Punched ventilation blocks with deep openings.
im, d = panel("#c7b697")
for j in range(0, N, 56):
    for i in range(0, N, 56):
        d.rectangle((i, j, i+55, j+55), outline="#8c7d6a", width=2)
        for u, v in ((14, 14), (42, 14), (14, 42), (42, 42)):
            d.ellipse((i+u-10, j+v-10, i+u+10, j+v+10), fill="#382f28", outline="#e7dac6", width=2)
bake(19, im, 224)
# Garage/loading bay, galvanized slats and a recessed handle.
im, d = panel("#343b40")
for j in range(6, 214, 6):
    d.rectangle((7, j, 216, j+4), fill="#a2adb1")
    d.line((7, j, 216, j), fill="#ccd0d1")
d.rectangle((94, 174, 130, 182), fill="#394448", outline="#cdd1d7")
bake(20, im, 153, 155)

# Paired arch, carved surround and transom.
im, d = panel("#f5ecd4")
for inset, ink in [(1, "#b69b4e"), (6, "#266960"), (12, "#e2cb8e"), (17, "#213d3d")]:
    d.polygon([(inset, 223), (inset, 85), (inset+8, 62), (inset+30, 42),
               (112, inset), (193-inset, 42), (215-inset, 62), (223-inset, 85),
               (223-inset, 223)], fill=ink)
for i in range(25, 205, 22):
    d.line((112, 29, i, 94), fill="#caaf62", width=2)
for a in [20, 114]:
    d.rectangle((a, 94, a+89, 222), fill="#563c2b", outline="#b18a4e", width=3)
    d.rectangle((a+8, 102, a+81, 209), outline="#977045", width=3)
bake(21, im)

# Generic frontage only for a mapped food or retail business.
for k, name, bg in [(22, "WARUNG", "#a33d20"), (23, "TOKO", "#126166")]:
    im, d = panel("#38312b")
    d.rectangle((0, 0, 223, 49), fill=bg, outline="#ffcf67", width=3)
    label(d, name, (111, 24), 35, "#fff4cf")
    for j in range(3):
        top = 82 + j*31
        for i in range(12):
            h = int(rng.integers(9, 23))
            ink = rng.choice(["#a1af95", "#e6c266", "#a3603b", "#e5cdaa", "#618795"])
            d.rectangle((7+10*i, top-h, 14+10*i, top), fill=ink)
        d.rectangle((4, top, 130, top+3), fill="#95714d")
    d.rectangle((4, 150, 132, 222), fill=bg, outline="#c49d68", width=4)
    for a in (0, 63, 130, 214):
        d.rectangle((a, 48, a+5, 220), fill="#d9cdb4")
    for j in range(53, 214, 6):
        d.rectangle((183, j, 213, j+4), fill="#918e7e")
    d.rectangle((1, 216, 222, 223), fill="#a7927e")
    bake(k, im)

# Curtain wall unit for modern offices.
im, d = panel("#2f3b44")
for a in (4, 77, 150):
    for j in range(7, 196):
        v = int(89 - j*.33 + (a==77)*17 + 13*((j//31)%2))
        d.line((a, j, a+68, j), fill=(v, v+42, v+61))
    d.line((a, 8, a, 196), fill="#bccacb", width=2)
d.rectangle((3, 198, 220, 220), fill="#697b80")
bake(24, im, np.where(y<197, 63, 145), 25)

# Modern timber door with narrow glass sidelight.
im, d = panel("#353132")
for j in range(9, 216, 12):
    d.rectangle((9, j, 143, j+10), fill="#916045")
d.rectangle((153, 9, 215, 215), fill="#697d80", outline="#161f23", width=3)
for j in range(15, 215, 38):
    d.line((153, j, 215, j), fill="#33332f", width=3)
d.rectangle((125, 61, 129, 169), fill="#e2dbcb")
bake(25, im, np.where(x>152, 60, 170))

# Slim masonry courses used on plinths, and painted wall with capped base.
courses = 220 + rng.normal(0, 14, (29, 9))[y//8, (x+14*(y//8%2))//28]
put(26, courses + grain*8 - 39*(y%8==0), 225)
base = 240 + grain*6 + cloud*6 - stain*.35 - 25*np.exp(-y/18)
put(27, base - 56*(y>184) - 34*(abs(y-184)<2) + 18*(y==181), 218)
# A tangent-space normal and linear relief are packed into one RGBA map.
# Work per swatch so filtering cannot create a ridge along atlas boundaries.
relief = np.empty((*atlas.shape[:2], 4), dtype=np.uint8)
for k in range(28):
    a, b = k % 4 * 256, k // 4 * 256
    field = atlas[b+16:b+240, a+16:a+240].mean(axis=2) / 255.
    if k == 7:
        field = .55 + grain*.05 + cloud*.03 - .33*cracks - .07*repairs
    elif k == 8:
        field = .8 - joint*.52 + grain*.02
    elif k in (0, 3, 5, 11, 13, 15, 22, 23, 24, 25):
        field = x*0. + .5
    dy, dx = np.gradient(field)
    normal = np.stack((-dx*1.65, -dy*1.65, np.ones_like(dx)), axis=2)
    normal /= np.linalg.norm(normal, axis=2)[..., None]
    packed = np.dstack((normal*.5+.5, field))
    relief[b:b+256, a:a+256] = np.pad((packed.clip(0,1)*255).round().astype(np.uint8),
                                     ((16,16),(16,16),(0,0)), mode='edge')
for name, pixels in (("albedo", atlas), ("orm", orm), ("detail", relief)):
    Image.fromarray(pixels).save(OUT / f"{name}.png")
