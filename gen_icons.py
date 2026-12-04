"""生成应用图标（纯标准库，无 Pillow 依赖）"""
import math
import os
import struct
import zlib

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "src-tauri", "icons")
os.makedirs(OUT, exist_ok=True)

TEAL = (52, 211, 153)
WHITE = (240, 253, 248)
BG_TOP = (24, 30, 38)
BG_BOT = (11, 14, 18)


def lerp(a, b, t):
    return tuple(int(round(a[i] + (b[i] - a[i]) * t)) for i in range(3))


def over(dst, src, a):
    """src 以 alpha a 覆盖 dst（都是 (r,g,b,a) 0..255）"""
    sa = a
    da = dst[3] / 255.0
    oa = sa + da * (1 - sa)
    if oa <= 0:
        return (0, 0, 0, 0)
    out = []
    for i in range(3):
        c = (src[i] * sa + dst[i] * da * (1 - sa)) / oa
        out.append(int(round(c)))
    out.append(int(round(oa * 255)))
    return tuple(out)


def in_round_rect(x, y, x0, y0, x1, y1, r):
    if x < x0 or x > x1 or y < y0 or y > y1:
        return False
    cx = min(max(x, x0 + r), x1 - r)
    cy = min(max(y, y0 + r), y1 - r)
    return (x - cx) ** 2 + (y - cy) ** 2 <= r * r


def in_ellipse(x, y, cx, cy, rx, ry):
    return ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2 <= 1.0


def dist_seg(x, y, x1, y1, x2, y2):
    dx, dy = x2 - x1, y2 - y1
    ln = dx * dx + dy * dy
    if ln == 0:
        return math.hypot(x - x1, y - y1)
    t = max(0.0, min(1.0, ((x - x1) * dx + (y - y1) * dy) / ln))
    return math.hypot(x - (x1 + t * dx), y - (y1 + t * dy))


def sample(x, y, S):
    """返回该采样点的 (r,g,b,a)；x/y 为像素坐标，S 为画布边长"""
    px = x
    py = y
    c = (0, 0, 0, 0)

    pad = 0.045 * S
    rad = 0.235 * S
    if not in_round_rect(px, py, pad, pad, S - pad, S - pad, rad):
        return c

    # 背景渐变
    t = max(0.0, min(1.0, (px + py) / (2 * S)))
    c = over(c, lerp(BG_TOP, BG_BOT, t), 1.0)

    # 青色光晕
    if in_ellipse(px, py, S / 2, S / 2, 0.40 * S, 0.40 * S):
        c = over(c, TEAL, 0.14)

    # 表盘圆环
    cx = cy = S / 2
    cr = 0.285 * S
    rw = max(1.6, 0.042 * S)
    d = math.hypot(px - cx, py - cy)
    if abs(d - cr) <= rw / 2:
        c = over(c, TEAL, 1.0)

    # 指针
    hw = max(1.4, 0.048 * S)
    if dist_seg(px, py, cx, cy, cx - cr * 0.44, cy - cr * 0.30) <= hw / 2:
        c = over(c, WHITE, 1.0)
    if dist_seg(px, py, cx, cy, cx + cr * 0.10, cy - cr * 0.74) <= hw / 2:
        c = over(c, WHITE, 1.0)

    # 中心点
    dr = max(1.5, 0.05 * S)
    if d <= dr / 2:
        c = over(c, TEAL, 1.0)

    return c


def render(size, ss=4):
    rows = []
    for py in range(size):
        row = bytearray()
        for px in range(size):
            acc = [0, 0, 0, 0]
            for sy in range(ss):
                for sx in range(ss):
                    x = px + (sx + 0.5) / ss
                    y = py + (sy + 0.5) / ss
                    r, g, b, a = sample(x, y, size)
                    acc[0] += r * a
                    acc[1] += g * a
                    acc[2] += b * a
                    acc[3] += a
            n = ss * ss
            a_sum = acc[3]
            if a_sum > 0:
                row += bytes((int(acc[0] / a_sum), int(acc[1] / a_sum), int(acc[2] / a_sum), int(acc[3] / n)))
            else:
                row += b"\x00\x00\x00\x00"
        rows.append(bytes(row))
    return rows


def write_png(path, size, rows):
    def chunk(tag, data):
        return (
            struct.pack(">I", len(data))
            + tag
            + data
            + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
        )

    raw = b"".join(b"\x00" + r for r in rows)
    png = b"\x89PNG\r\n\x1a\n"
    png += chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0))
    png += chunk(b"IDAT", zlib.compress(raw, 9))
    png += chunk(b"IEND", b"")
    with open(path, "wb") as f:
        f.write(png)
    return png


sizes = {32: "32x32.png", 128: "128x128.png", 256: "128x128@2x.png", 512: "512x512.png"}
png_cache = {}
for size, name in sizes.items():
    # 大尺寸降采样倍数，避免纯 Python 渲染过慢
    ss = 4 if size <= 256 else 2
    rows = render(size, ss=ss)
    data = write_png(os.path.join(OUT, name), size, rows)
    png_cache[size] = data
    print("saved", name, len(data), "bytes")

# 多尺寸 ICO（内嵌 PNG）
ico_sizes = [256, 128, 64, 48, 32, 16]
blobs = []
for s in ico_sizes:
    if s in png_cache:
        blobs.append(png_cache[s])
    else:
        data = write_png(os.path.join(OUT, f"tmp{s}.png"), s, render(s, ss=6))
        os.remove(os.path.join(OUT, f"tmp{s}.png"))
        png_cache[s] = data
        blobs.append(data)

out = bytearray()
out += struct.pack("<HHH", 0, 1, len(ico_sizes))
offset = 6 + 16 * len(ico_sizes)
for s, blob in zip(ico_sizes, blobs):
    dim = 0 if s >= 256 else s
    out += struct.pack("<BBBBHHII", dim, dim, 0, 0, 1, 32, len(blob), offset)
    offset += len(blob)
for blob in blobs:
    out += blob

with open(os.path.join(OUT, "icon.ico"), "wb") as f:
    f.write(out)
print("saved icon.ico", len(out), "bytes")


# macOS 图标包 .icns（容器格式：'icns' + 总长 + [类型 + 长度 + PNG]）
# 类型对应：ic07=128 ic08=256 ic09=512 ic11=32 ic12=64 ic13=256@2x ic14=512@2x
icns_entries = [
    (b"ic11", 32),
    (b"ic12", 64),
    (b"ic07", 128),
    (b"ic08", 256),
    (b"ic13", 256),
    (b"ic09", 512),
    (b"ic14", 512),
]

body = bytearray()
for tag, size in icns_entries:
    blob = png_cache[size]
    body += tag + struct.pack(">I", 8 + len(blob)) + blob

icns = b"icns" + struct.pack(">I", 8 + len(body)) + bytes(body)
with open(os.path.join(OUT, "icon.icns"), "wb") as f:
    f.write(icns)
print("saved icon.icns", len(icns), "bytes")
