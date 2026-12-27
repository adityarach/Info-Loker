"""Original painted boards for the shops in the playable district."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

OUT = Path(__file__).resolve().parents[2] / "apps/info_loker/assets/textures"
BOARDS = [
    ("sembako", "TOKO SUMBER REZEKI", "SEMBAKO    •    GAS LPG    •    AIR GALON", "#164839", "#ffe196"),
    ("apotek", "APOTEK SEHATI", "OBAT   •   VITAMIN   •   ALAT KESEHATAN", "#006c67", "#ddf5d8"),
    ("bengkel", "JAYA MOTOR", "SERVIS    /    GANTI OLI    /    TAMBAL BAN", "#9f2f1f", "#ffe06c"),
    ("padang", "RM  MINANG RAYA", "MASAKAN PADANG    •    BUNGKUS & MAKAN DI SINI", "#8a231e", "#fcd378"),
    ("laundry", "BERSIH LAUNDRY", "CUCI KILOAN    •    SETRIKA    •    EKSPRES", "#144662", "#a1e3e3"),
    ("bakso", "BAKSO URAT", "PAK NARTO", "#164d51", "#ffd588"),
    ("gorengan", "GORENGAN", "PISANG   •   BAKWAN   •   TAHU", "#982a1f", "#ffde97"),
    ("parkir", "PARKIR KOPDUS", "MOTOR   Rp2.000     |     MOBIL   Rp5.000", "#153657", "#f5deb0"),
    ("pecel", "PECEL LELE LAMONGAN", "AYAM GORENG   •   LELE   •   SAMBAL TERASI", "#c4241a", "#ffe638"),
    ("tambal", "TAMBAL BAN & ANGIN", "TUBELESS   •   GANTI BAN   •   BUKA 24 JAM", "#124285", "#ffd93b"),
    ("pulsa", "KONTER PULSA & HP", "KUOTA   •   TOKEN LISTRIK   •   SERVIS HP", "#0c6e7a", "#e8fbfc"),
    ("warkop", "WARKOP MANG UJANG", "KOPI HITAM   •   MIE REBUS   •   ROTI BAKAR", "#1b5932", "#f7e7b4"),
    ("pangkas", "PANGKAS RAMBUT RAPI", "POTONG DEWASA   •   ANAK   •   CUKUR", "#1c2b4a", "#f25749"),
]

def paint(name, title, desc, bg, accent):
    canvas=Image.new("RGB",(1024,256),bg)
    draw=ImageDraw.Draw(canvas)
    draw.rounded_rectangle((10,10,1013,245),radius=14,outline=accent,width=5)
    draw.rectangle((25,166,998,232),fill=accent)
    for line,y,color,px in [(title,92,"#fff9ea",133),(desc,198,bg,47)]:
        while True:
            font=ImageFont.truetype(str(OUT.parent / "fonts/Poppins-Bold.ttf"),px)
            if font.getlength(line)<930:
                break
            px-=1
        draw.text((512,y),line,fill=color,font=font,anchor="mm")
    canvas.save(OUT/f"lokal_{name}.png")

if __name__=="__main__":
    for board in BOARDS:
        paint(*board)
