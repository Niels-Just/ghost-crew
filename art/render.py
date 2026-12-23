"""Render the grey pictures into art/raw/. Then run colour.py.

blender -b --factory-startup -P art/render.py [-- <start of a picture's name>]
"""

import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

from kit import *
from models import *

only = sys.argv[sys.argv.index('--') + 1] if '--' in sys.argv else ''


def picture(name, build, width, height, scale, camera, aim, crack_strength=0.8, lit=True):
    if not name.startswith(only):
        return
    reset(crack_strength)
    if lit:
        light()
    build()
    shot(f'{HERE}/raw/{name}.png', width, height, scale, camera, aim)


def tilted(x, z):
    return group(rot=(math.radians(x), 0, math.radians(z)))


# the bosun, hanging quietly and kicking
KICKS = ((0.42, -0.10, 0.5), (0.10, 0.38, 0.1), (-0.30, 0.10, -0.5), (0.12, -0.42, -0.1))
BOSUN = dict(width=800, height=1000, scale=4.6, camera=(0.1, -12, -0.1), aim=(0.1, 0, -0.1))
picture('hang', lambda: bosun(tilted(3, -9)), **BOSUN)
for i, kick in enumerate(KICKS):
    picture(f'kick_{i}', lambda: bosun(tilted(3, -9), 'storm', kick), **BOSUN)

# the captain's faces, and his fingers: resting, and two ways of drumming
CAPTAIN = dict(width=800, height=700, scale=3.8, camera=(0, -12, 0.5), aim=(0, 0, 0.5), crack_strength=0)
FACES = dict(
    calm=('calm', 0, False),
    busy=('busy', 0, False),
    storm=('storm', 0, False),
    closed=('calm', 0, True),
    left=('busy', -30, False),
    right=('busy', 24, False),
)
for name, face in FACES.items():
    picture(f'head_{name}', lambda: captain(group(), *face), **CAPTAIN)
for i, up in enumerate(((), (0, 2), (1, 3))):
    picture(f'hands_{i}', lambda: grips(group(), up), **CAPTAIN)

picture('ship', lambda: ship(tilted(3, -16)), 1600, 1600, 13.2, (1.1, -30, 3.1), (1.1, 0, 3.1), lit=False)
