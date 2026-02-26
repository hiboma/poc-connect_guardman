#!/usr/bin/env python3
"""connect_guardman logo generator - NES Mega Man enemy robot style pixel art (cute ver.)."""

from PIL import Image, ImageDraw

# --- Palette (NES-inspired) ---
TRANSPARENT = (0, 0, 0, 0)
BLACK = (0, 0, 0, 255)
DARK_BLUE = (0, 56, 128, 255)
BLUE = (0, 112, 224, 255)
LIGHT_BLUE = (80, 168, 248, 255)
WHITE = (248, 248, 248, 255)
YELLOW = (248, 216, 0, 255)
RED = (200, 48, 48, 255)
DARK_GRAY = (88, 88, 88, 255)
GRAY = (168, 168, 168, 255)
LIGHT_GRAY = (208, 208, 208, 255)

_ = TRANSPARENT
K = BLACK
D = DARK_BLUE
B = BLUE
L = LIGHT_BLUE
W = WHITE
Y = YELLOW
R = RED
G = DARK_GRAY
A = GRAY
C = LIGHT_GRAY

# 32x32 pixel art - cute 2.5 head-tall chibi enemy robot
# Big round head, small body, big round eyes, stubby limbs
SPRITE = [
    # Row 0: antenna tips (connect motif)
    [_,_,_,_,_,_,_,Y,Y,_,_,_,_,_,_,_,_,_,_,_,_,_,Y,Y,_,_,_,_,_,_,_,_],
    # Row 1: antenna
    [_,_,_,_,_,_,_,Y,Y,_,_,_,_,_,_,_,_,_,_,_,_,_,Y,Y,_,_,_,_,_,_,_,_],
    # Row 2: antenna shafts
    [_,_,_,_,_,_,_,K,B,K,_,_,_,_,_,_,_,_,_,_,_,K,B,K,_,_,_,_,_,_,_,_],
    # Row 3: small horns + helmet top
    [_,_,_,_,_,K,K,K,B,K,K,K,K,K,K,K,K,K,K,K,K,K,B,K,K,K,_,_,_,_,_,_],
    # Row 4: helmet
    [_,_,_,_,K,D,B,B,B,B,B,L,L,L,L,L,L,L,L,L,L,B,B,B,B,B,D,K,_,_,_,_],
    # Row 5: helmet
    [_,_,_,K,D,B,B,L,L,L,L,L,W,W,W,W,W,W,W,W,L,L,L,L,L,B,B,D,K,_,_,_],
    # Row 6: helmet lower + forehead
    [_,_,_,K,D,B,L,L,W,W,W,W,W,W,W,W,W,W,W,W,W,W,W,W,L,L,B,D,K,_,_,_],
    # Row 7: visor frame top
    [_,_,_,K,D,B,L,K,K,K,K,K,K,K,K,K,K,K,K,K,K,K,K,K,L,B,D,K,_,_,_,_],
    # Row 8: big round eyes (cute!)
    [_,_,_,K,D,B,K,K,W,W,W,K,K,C,C,C,C,K,K,W,W,W,K,K,K,B,D,K,_,_,_,_],
    # Row 9: eyes with pupils
    [_,_,_,K,D,B,K,W,W,W,K,K,K,C,C,C,C,K,K,K,W,W,W,K,K,B,D,K,_,_,_,_],
    # Row 10: eyes lower + highlight
    [_,_,_,K,D,B,K,W,W,K,K,R,K,C,C,C,C,K,R,K,K,W,W,K,K,B,D,K,_,_,_,_],
    # Row 11: eyes bottom
    [_,_,_,K,D,B,K,K,K,K,R,R,K,C,C,C,C,K,R,R,K,K,K,K,K,B,D,K,_,_,_,_],
    # Row 12: cheeks + nose area (cute blush implied by shape)
    [_,_,_,K,D,B,B,K,K,K,K,K,K,C,C,C,C,K,K,K,K,K,K,B,B,B,D,K,_,_,_,_],
    # Row 13: mouth area - small smile
    [_,_,_,_,K,D,B,B,B,C,C,C,C,C,C,C,C,C,C,C,C,C,B,B,B,D,K,_,_,_,_,_],
    # Row 14: mouth
    [_,_,_,_,K,D,B,B,C,C,C,K,K,K,K,K,K,K,K,C,C,C,C,B,B,D,K,_,_,_,_,_],
    # Row 15: chin
    [_,_,_,_,_,K,D,B,B,C,C,C,C,C,C,C,C,C,C,C,C,B,B,B,D,K,_,_,_,_,_,_],
    # Row 16: chin bottom
    [_,_,_,_,_,_,K,K,D,B,B,B,B,B,B,B,B,B,B,B,B,B,D,K,K,_,_,_,_,_,_,_],
    # Row 17: neck
    [_,_,_,_,_,_,_,_,K,K,D,B,B,B,B,B,B,B,B,D,K,K,_,_,_,_,_,_,_,_,_,_],
    # Row 18: shoulder + shield body top
    [_,_,_,K,K,K,K,K,K,K,D,B,B,K,K,K,K,K,K,B,B,D,K,K,K,K,K,K,K,_,_,_],
    # Row 19: arms + shield 🛡️ row 1
    [_,_,K,D,B,L,L,B,D,K,D,B,K,L,L,L,L,L,L,K,B,D,K,D,B,L,L,B,D,K,_,_],
    # Row 20: arms + shield 🛡️ row 2 (Y emblem)
    [_,_,K,D,B,L,W,B,D,K,D,B,K,L,Y,Y,Y,Y,L,K,B,D,K,D,B,W,L,B,D,K,_,_],
    # Row 21: arms + shield 🛡️ row 3
    [_,_,K,D,B,L,L,B,D,K,D,B,K,L,Y,L,L,Y,L,K,B,D,K,D,B,L,L,B,D,K,_,_],
    # Row 22: arms + shield 🛡️ row 4
    [_,_,K,D,B,B,B,D,K,_,D,B,K,L,L,Y,Y,L,L,K,B,D,_,K,D,B,B,B,D,K,_,_],
    # Row 23: hands + shield bottom
    [_,_,_,K,G,A,G,K,_,_,K,D,K,K,L,L,L,L,K,K,D,K,_,_,K,G,A,G,K,_,_,_],
    # Row 24: waist
    [_,_,_,_,K,K,K,_,_,_,_,K,D,B,B,K,K,B,B,D,K,_,_,_,_,K,K,K,_,_,_,_],
    # Row 25: legs top
    [_,_,_,_,_,_,_,_,_,_,K,D,B,L,K,_,_,K,L,B,D,K,_,_,_,_,_,_,_,_,_,_],
    # Row 26: legs (stubby)
    [_,_,_,_,_,_,_,_,_,K,D,B,B,L,K,_,_,K,L,B,B,D,K,_,_,_,_,_,_,_,_,_],
    # Row 27: legs lower
    [_,_,_,_,_,_,_,_,_,K,D,D,B,B,K,_,_,K,B,B,D,D,K,_,_,_,_,_,_,_,_,_],
    # Row 28: boots top
    [_,_,_,_,_,_,_,_,K,D,D,D,B,B,K,_,_,K,B,B,D,D,D,K,_,_,_,_,_,_,_,_],
    # Row 29: boots
    [_,_,_,_,_,_,_,K,D,B,B,B,B,B,K,_,_,K,B,B,B,B,B,D,K,_,_,_,_,_,_,_],
    # Row 30: boots bottom
    [_,_,_,_,_,_,K,D,B,B,L,L,L,B,K,_,_,K,B,L,L,L,B,B,D,K,_,_,_,_,_,_],
    # Row 31: soles
    [_,_,_,_,_,_,K,K,K,K,K,K,K,K,K,_,_,K,K,K,K,K,K,K,K,K,_,_,_,_,_,_],
]

PIXEL_SCALE = 8


def generate_logo():
    sprite_w = len(SPRITE[0])
    sprite_h = len(SPRITE)

    img_w = sprite_w * PIXEL_SCALE
    img_h = sprite_h * PIXEL_SCALE

    img = Image.new("RGBA", (img_w, img_h), TRANSPARENT)
    draw = ImageDraw.Draw(img)

    for y, row in enumerate(SPRITE):
        for x, color in enumerate(row):
            if color == TRANSPARENT:
                continue
            x0 = x * PIXEL_SCALE
            y0 = y * PIXEL_SCALE
            x1 = x0 + PIXEL_SCALE - 1
            y1 = y0 + PIXEL_SCALE - 1
            draw.rectangle([x0, y0, x1, y1], fill=color)

    img.save("logo.png")
    print(f"Generated logo.png ({img_w}x{img_h})")

    small = img.resize((64, 64), Image.NEAREST)
    small.save("logo_small.png")
    print("Generated logo_small.png (64x64)")


if __name__ == "__main__":
    generate_logo()
