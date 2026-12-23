"""The crew and their ship: a skull, the hanging bosun, the captain who peeps over the edge, and a ghost ship.

Each function builds its model from the shapes in kit.py and attaches it to the group `p`.
"""

import math

from kit import *
from mathutils import Vector


def skull(p, mood='calm', teeth=True):
    """About one unit tall, facing the camera, and lopsided on purpose."""
    B = lambda *a, **k: lambda g: ball(*a, 'bone', par=g, **k)
    ball(0, -0.16, 0.0, 0.40, 'ink', (1, 0.8, 0.85), par=p)
    ball(0, -0.2, -0.42, 0.24, 'ink', (1.1, 1, 0.9), par=p)
    sculpt(
        [
            B(0, 0.1, 0.26, 0.60, s=(0.93, 1.08, 0.88)),
            B(0, -0.22, 0.30, 0.42, s=(1.12, 0.75, 0.62)),
            B(-0.40, -0.30, -0.06, 0.17, s=(1.15, 1, 0.72)),
            B(0.40, -0.30, -0.06, 0.17, s=(1.15, 1, 0.72)),
            B(0, -0.40, -0.10, 0.24, s=(0.95, 0.75, 1)),
            B(0, -0.42, -0.25, 0.26, s=(1.05, 0.62, 0.55)),
            B(-0.25, -0.44, 0.24, 0.16, s=(1.5, 0.7, 0.5)),
            B(0.25, -0.44, 0.26, 0.16, s=(1.5, 0.7, 0.5)),
            B(0, -0.50, 0.04, 0.09, s=(0.7, 0.9, 1.5)),
        ],
        [
            B(-0.235, -0.56, 0.07, 0.185, s=(1.0, 1.5, 1.12)),
            B(0.235, -0.56, 0.08, 0.20, s=(1.02, 1.5, 1.05)),
            (lambda g: ball(-0.055, -0.66, -0.13, 0.075, 'bone', (0.62, 2, 1.25), par=g)),
            (lambda g: ball(0.055, -0.66, -0.13, 0.075, 'bone', (0.62, 2, 1.25), par=g)),
            B(-0.60, -0.12, 0.12, 0.16, s=(0.5, 1.3, 1.2)),
            B(0.60, -0.12, 0.12, 0.16, s=(0.5, 1.3, 1.2)),
        ],
        p,
        voxel=0.03,
        smooth=7,
    )
    drop = {'calm': 0, 'busy': 0.03, 'storm': 0.13}[mood]
    j = group(0, 0, -drop, 1, (math.radians(drop * 50), 0, 0), p)
    tube(
        [
            (-0.44, -0.02, -0.12),
            (-0.43, -0.12, -0.40),
            (-0.30, -0.40, -0.62),
            (0, -0.52, -0.68),
            (0.30, -0.40, -0.62),
            (0.43, -0.12, -0.40),
            (0.44, -0.02, -0.12),
        ],
        0.095,
        'bone',
        [0.75, 0.95, 1.15, 1.35, 1.15, 0.95, 0.75],
        par=j,
    )
    if teeth:
        for i, (l, gone) in enumerate(
            ((0.10, 0), (0.15, 0), (0.13, 0), (0.17, 0), (0, 1), (0.15, 0), (0.09, 0))
        ):
            a = (i - 3) * 0.30
            gone or ball(
                0.27 * math.sin(a),
                -0.30 - 0.27 * math.cos(a),
                -0.335 - l * 0.25,
                0.052,
                'bone',
                (0.85, 0.7, 1 + l * 4.5),
                par=p,
            )
        for i, (l, gone) in enumerate(
            ((0.09, 0), (0, 1), (0.12, 0), (0.10, 0), (0.12, 0), (0.08, 0), (0, 1))
        ):
            a = (i - 3) * 0.29
            gone or ball(
                0.27 * math.sin(a),
                -0.24 - 0.27 * math.cos(a),
                -0.56,
                0.046,
                'bone',
                (0.85, 0.7, 1 + l * 5),
                par=j,
            )
    if mood != 'calm':
        r = 0.055 if mood == 'busy' else 0.105
        for s in (-1, 1):
            ball(s * 0.235, -0.50, 0.08, r, 'white', emit=1, par=p)


def hand(p, k='bone'):
    """A closed bony hand reaching up, with its wrist at the origin."""
    ball(0, 0, 0.10, 0.10, k, (1.15, 0.65, 1), par=p)
    for i in range(4):
        x = -0.115 + 0.077 * i
        h = 0.30 + 0.035 * (1.5 - abs(i - 1.5))
        pts = [
            (x * 0.7, 0, 0.12),
            (x, -0.01, h),
            (x * 1.05, -0.13, h + 0.09),
            (x * 1.05, -0.24, h - 0.02),
            (x, -0.22, h - 0.13),
        ]
        tube(pts, 0.036, k, [1, 1.15, 0.9, 1, 0.6], par=p)
        ball(*pts[1], 0.046, k, par=p)
        ball(*pts[2], 0.042, k, par=p)
    tube([(0.09, -0.02, 0.08), (0.19, -0.09, 0.17), (0.13, -0.20, 0.27)], 0.04, k, [1, 1, 0.6], par=p)


def lantern(p):
    lathe([(0.55, -0.95), (0.55, -0.75), (0.4, -0.68)], 'brass', par=p)
    lathe([(0.36, -0.68), (0.44, -0.1), (0.36, 0.42)], 'glow', emit=1.1, par=p)
    lathe([(0.5, 0.42), (0.42, 0.55), (0.14, 0.82), (0.1, 0.95)], 'brass', par=p)
    for a in range(4):
        t = a * math.pi / 2 + 0.6
        x, y = math.cos(t), math.sin(t)
        tube(
            [(0.42 * x, 0.42 * y, -0.7), (0.54 * x, 0.54 * y, -0.1), (0.42 * x, 0.42 * y, 0.45)],
            0.045,
            'dark',
            par=p,
        )
    ring(0, 0, 1.08, 0.2, 0.05, 'brass', par=p)
    ball(0, -0.38, -0.2, 0.14, 'coral', (1, 0.4, 1.7), emit=1, par=p)


def bosun(p, mood='busy', kick=(0, 0, 0)):
    """Long dead, in bandana and stripes, a lantern in one hand and holding on with the other.

    `kick` moves his left leg, his right leg and the lantern.
    """
    s_ = group(0, -0.03, 0.80, 0.98, (math.radians(4), math.radians(-7), math.radians(-4)), p)
    skull(s_, mood)
    lathe(
        [(0.60, -0.02), (0.62, 0.10), (0.55, 0.30), (0.36, 0.47), (0.08, 0.54)],
        'teal',
        (0, 0.06, 0.36),
        (math.radians(-9), 0, 0),
        par=s_,
    )
    tube(
        [
            (0.62 * math.sin(a), 0.06 - 0.64 * math.cos(a), 0.36 + 0.10 * math.cos(a) * -1 + 0.04)
            for a in [(-1.7 + 3.4 * i / 12) for i in range(13)]
        ],
        0.062,
        'dark',
        par=s_,
    )
    for i, (dx, dz, l) in enumerate(((0.25, 0.02, 0.55), (0.30, -0.28, 0.62))):
        poly(
            [
                (0.55, 0.36),
                (0.60, 0.24),
                (0.60 + l * 0.55 + dx * 0.3, 0.20 + dz),
                (0.62 + l + dx * 0.3, 0.10 + dz * 1.7),
                (0.60 + l * 0.75, 0.26 + dz * 0.7),
                (0.58 + l * 0.5, 0.33 + dz * 0.4),
            ],
            0.10 + 0.05 * i,
            0.05,
            'teal',
            0.015,
            par=s_,
        )
    for i in range(5):
        ball(
            0.02 * (-1) ** i,
            -0.52 + 0.03 * i,
            -0.02 - 0.17 * i,
            0.125 - 0.016 * i,
            'white',
            (1, 0.8, 0.85),
            par=p,
        )
    # beard ring, spine and ribs
    ring(0, -0.42, -0.80, 0.05, 0.03, 'brass', (0, 0, 0), par=p)
    poly(
        [(-0.05, -0.82), (0.05, -0.82), (0.03, -1.02), (0, -0.94), (-0.03, -1.04)],
        -0.42,
        0.04,
        'white',
        0.01,
        par=p,
    )
    tube([(0, 0.05, 0.45), (0.02, 0.12, 0.1), (0, 0.10, -0.35), (0, 0.04, -0.72)], 0.075, 'bone', par=p)
    ball(0, 0.02, -0.18, 0.30, 'ink', (1.1, 0.55, 1.35), par=p)  # spine, dark inside
    for i in range(5):
        z = 0.22 - 0.155 * i
        w = 0.40 - 0.03 * abs(i - 1.4)
        for s in (-1, 1):
            tube(
                [
                    (s * 0.04, 0.12, z + 0.05),
                    (s * w * 0.85, 0.05, z + 0.03),
                    (s * w, -0.14, z - 0.04),
                    (s * w * 0.55, -0.32, z - 0.09),
                    (s * 0.05, -0.33, z - 0.06),
                ],
                0.042,
                'bone',
                [0.8, 1.1, 1.1, 1, 0.7],
                par=p,
            )
    tube([(0, -0.34, 0.24), (0, -0.36, -0.38)], 0.05, 'bone', [1.1, 0.7], par=p)
    tube([(-0.62, 0, 0.30), (0, -0.12, 0.37), (0.62, 0, 0.30)], 0.055, 'bone', par=p)
    # ragged striped shirt hanging open
    for s in (-1, 1):
        edge = [
            (0.16, 0.36),
            (0.52, 0.40),
            (0.62, 0.05),
            (0.58, -0.35),
            (0.60, -0.74),
            (0.50, -0.64),
            (0.43, -0.80),
            (0.35, -0.62),
            (0.28, -0.72),
            (0.33, -0.35),
            (0.24, -0.05),
        ]
        poly([(s * x, z) for x, z in edge], -0.30, 0.12, 'sail', 0.03, par=p)
        for z, a, b in (
            (0.24, 0.22, 0.57),
            (0.04, 0.27, 0.60),
            (-0.16, 0.31, 0.59),
            (-0.36, 0.35, 0.57),
            (-0.55, 0.34, 0.57),
        ):
            poly(
                [(s * a, z + 0.045), (s * b, z + 0.055), (s * b, z - 0.045), (s * a, z - 0.05)],
                -0.375,
                0.03,
                'stripe',
                0.005,
                par=p,
            )
    lathe([(0.42, -0.07), (0.44, 0.07)], 'dark', (0, 0, -0.78), par=p)
    box(0, -0.45, -0.78, 0.22, 0.06, 0.20, 'brass', 0.03, par=p)
    # raised arm and lantern arm: torn sleeve, two forearm bones
    tube([(-0.50, 0, 0.28), (-0.72, 0, 0.56), (-0.86, 0, 0.80)], 0.135, 'sail', [1.1, 1, 1.05], par=p)
    [
        ring(-0.50 - 0.13 * i, 0, 0.30 + 0.17 * i, 0.135, 0.032, 'stripe', (0, math.radians(-36), 0), par=p)
        for i in range(3)
    ]
    for d in (-0.045, 0.045):
        tube(
            [(-0.84 + d, 0, 0.76), (-0.96 + d * 1.3, 0, 1.10), (-1.06 + d * 0.8, 0, 1.42)],
            0.042,
            'bone',
            [1.2, 0.8, 1.1],
            par=p,
        )
    hand(group(-1.07, 0, 1.42, 1.05, (0, math.radians(-14), 0), p))
    tube([(0.50, 0, 0.28), (0.76, -0.02, 0.10), (0.92, -0.06, -0.02)], 0.135, 'sail', [1.1, 1, 1.05], par=p)
    [
        ring(
            0.54 + 0.13 * i, -0.02, 0.25 - 0.09 * i, 0.135, 0.032, 'stripe', (0, math.radians(124), 0), par=p
        )
        for i in range(3)
    ]
    for d in (-0.04, 0.04):
        tube(
            [(0.90, -0.05, -0.02 + d), (1.12, -0.14, 0.06 + d), (1.26, -0.2, 0.20 + d * 0.8)],
            0.04,
            'bone',
            [1.2, 0.8, 1.1],
            par=p,
        )
    hand(group(1.28, -0.2, 0.20, 0.9, (math.radians(8), math.radians(20), 0), p))
    tube([(1.32, -0.36, 0.46), (1.33, -0.38, 0.30)], 0.02, 'steel', par=p)
    lantern(group(1.33 + 0.4 * kick[2], -0.38, -0.12 + 0.2 * abs(kick[2]), 0.36, (0, -kick[2], 0), par=p))
    # legs: one boot, one bare foot
    for s, k, b in ((-1, 0.10 + kick[0], 1), (1, -0.06 + kick[1], 0)):
        tube(
            [(s * 0.20, 0, -0.80), (s * 0.27 + k * 0.3, -0.06, -1.12), (s * 0.26 + k, 0, -1.36)],
            0.19,
            'cloth',
            [1.05, 0.95, 1],
            par=p,
        )
        poly(
            [
                (s * 0.26 + k + a, z)
                for a, z in (
                    (-0.2, -1.30),
                    (0.2, -1.30),
                    (0.19, -1.50),
                    (0.11, -1.40),
                    (0.05, -1.56),
                    (-0.04, -1.42),
                    (-0.12, -1.54),
                    (-0.18, -1.40),
                )
            ],
            -0.08,
            0.2,
            'cloth',
            0.02,
            par=p,
        )
        for d in (-0.04, 0.04):
            tube(
                [(s * 0.26 + k + d, 0, -1.40), (s * 0.24 + k + d, 0.02, -1.78)], 0.04, 'bone', [1, 1.1], par=p
            )
        if b:
            tube([(s * 0.24 + k, 0.02, -1.66), (s * 0.24 + k, 0, -1.92)], 0.13, 'dark', [1.15, 1], par=p)
            ball(s * 0.24 + k, -0.15, -1.95, 0.15, 'dark', (1, 1.6, 0.6), par=p)
            ring(s * 0.24 + k, 0.02, -1.64, 0.14, 0.035, 'wood', (0, 0, 0), par=p)
        else:
            ball(s * 0.24 + k, -0.08, -1.86, 0.10, 'bone', (1, 1.5, 0.7), par=p)
            [
                tube(
                    [(s * 0.24 + k + a * 0.6, -0.16, -1.86), (s * 0.24 + k + a, -0.34, -1.93)],
                    0.03,
                    'bone',
                    par=p,
                )
                for a in (-0.09, -0.03, 0.03, 0.09)
            ]


def captain(p, mood, turn=0, shut=False):
    """Only his big face; the program hides what is below the panel's edge. `turn` is in degrees."""
    lift = {'calm': 0.02, 'busy': 0.05, 'storm': 0.17}[mood]
    nod = {'calm': 4, 'busy': 0, 'storm': -4}[mood]
    h = group(
        0,
        0,
        0.16,
        1.28,
        (math.radians(nod), math.radians({'calm': -5, 'busy': 3, 'storm': 6}[mood]), math.radians(6 + turn)),
        p,
    )
    skull(h, 'busy' if mood == 'calm' else mood)
    if mood == 'calm':  # heavy eyelids, drooping outwards: sleepy, not cross
        for s in (-1, 1):
            g = group(s * 0.235, -0.49, 0.19, 1, (0, s * 0.30, 0), h)
            ball(0, 0, 0, 0.215, 'bone', (1.05, 0.60, 0.50), par=g)
            tube([(-0.19, -0.10, -0.06), (0, -0.15, -0.085), (0.19, -0.10, -0.06)], 0.022, 'mid', par=g)
    if shut:
        for s in (-1, 1):
            ball(s * 0.235, -0.49, 0.08, 0.215, 'bone', (1.05, 0.62, 0.98), par=h)
            tube(
                [(s * 0.235 - 0.18, -0.60, 0.03), (s * 0.235, -0.66, -0.03), (s * 0.235 + 0.18, -0.60, 0.03)],
                0.026,
                'ink',
                par=h,
            )
    for s in (-1, 1):
        tube(
            [
                (s * 0.02, -0.74, -0.235),
                (s * 0.17, -0.79, -0.30),
                (s * 0.36, -0.72, -0.29),
                (s * 0.54, -0.58, -0.18),
                (s * 0.60, -0.54, -0.03),
                (s * 0.52, -0.56, 0.02),
            ],
            0.062,
            'white',
            [1.1, 1.3, 1.1, 0.8, 0.5, 0.1],
            par=h,
        )  # curled moustache
    ball(-0.135, -0.62, -0.40, 0.050, 'glow', (0.9, 0.6, 1.7), emit=1, par=h)  # one shining tooth
    # the hat: crown, three-cornered brim with trim, badge and feather
    t = group(
        0,
        0.06,
        0.44 + lift,
        0.96,
        (
            math.radians({'calm': -8, 'busy': -11, 'storm': -18}[mood]),
            math.radians({'calm': -7, 'busy': -6, 'storm': 11}[mood]),
            0,
        ),
        h,
    )
    lathe([(0.68, -0.02), (0.62, 0.26), (0.44, 0.50), (0.0, 0.58)], 'dark', par=t)
    v = []
    n = 72
    R = lambda a: (lambda c: (0.84 + 0.40 * c, 0.44 * (1 - c)))(
        (0.5 + 0.5 * math.cos(3 * (a + math.pi / 2))) ** 1.5
    )
    for i in range(n):
        a = 2 * math.pi * i / n
        r, z = R(a)
        nick = 0.05 * max(0, math.sin(a * 7 + 1)) * max(0, math.sin(a * 2))
        v += [
            (0.62 * math.cos(a), 0.62 * math.sin(a), 0),
            ((r * 0.6 + 0.25) * math.cos(a), (r * 0.6 + 0.25) * math.sin(a), z * 0.35),
            ((r - nick) * math.cos(a), (r - nick) * math.sin(a), z - nick),
        ]
    mesh(
        v,
        [
            (3 * i + j, 3 * ((i + 1) % n) + j, 3 * ((i + 1) % n) + j + 1, 3 * i + j + 1)
            for i in range(n)
            for j in (0, 1)
        ],
        'dark',
        par=t,
    )
    tube([v[3 * (i % n) + 2] for i in range(n + 1)], 0.036, 'bone', par=t)
    skull(group(0, -0.74, 0.30, 0.25, (math.radians(-14), 0, 0), t), 'calm', teeth=False)
    tube(
        [(0.52, -0.05, 0.28), (0.74, 0.05, 0.70), (0.98, 0.10, 0.84), (1.20, 0.10, 0.66), (1.24, 0.08, 0.46)],
        0.13,
        'white',
        [0.3, 0.9, 1.05, 0.7, 0.1],
        par=t,
    )


def grips(p, up=()):
    """His fingers, hooked over the edge; those listed in `up` are raised."""
    for s in (-1, 1):
        for i, (l, d) in enumerate(((0.17, 0.05), (0.25, 0.0), (0.26, -0.01), (0.18, 0.03))):
            x = s * (1.60 - 0.175 * i)
            f = s * (0.07 - 0.045 * i)
            if i in up:
                tube(
                    [
                        (x - f * 0.4, 0.02, -0.62),
                        (x, -0.08, -0.38 - d),
                        (x + f * 0.3, -0.26, -0.28 - d),
                        (x + f * 0.7, -0.44, -0.33 - d),
                        (x + f, -0.50, -0.46 - l * 0.6),
                    ],
                    0.074,
                    'bone',
                    [1, 1.05, 1.05, 0.98, 0.72],
                    par=p,
                )
                ball(x + f * 0.2, -0.20, -0.30 - d, 0.094, 'bone', (1, 1, 0.9), par=p)
                continue
            tube(
                [
                    (x - f * 0.4, 0.02, -0.62),
                    (x, -0.10, -0.44 - d),
                    (x + f * 0.3, -0.27, -0.42 - d),
                    (x + f * 0.7, -0.35, -0.58 - d * 0.5),
                    (x + f, -0.29, -0.60 - l),
                ],
                0.074,
                'bone',
                [1, 1.05, 1.05, 0.98, 0.72],
                par=p,
            )
            ball(x + f * 0.2, -0.22, -0.41 - d, 0.094, 'bone', (1, 1, 0.9), par=p)


def ship(p, wind=0):
    """A spectral three-master: edges, ribs and rigging made of light. `wind` is the phase of her sails and flags."""
    set_outline(0)
    ln = lambda pts, r=0.018: haunt(tube(pts, r, 'white', par=p), 's_line')

    def w(t):
        return (
            (0.70 + 0.30 * math.sin(math.pi / 2 * t / 0.42))
            if t < 0.42
            else max(0.02, (1 - ((t - 0.42) / 0.58) ** 2.6)) ** 0.7
        )

    def top(t):
        return 0.5 + (1.55 * ((0.45 - t) / 0.45) ** 1.6 if t < 0.45 else 0.72 * ((t - 0.45) / 0.55) ** 2.1)

    def bot(t):
        return -1.1 + 0.75 * max(0, (t - 0.78) / 0.22) ** 2 + 0.3 * max(0, (0.14 - t) / 0.14)

    def pt(t, u, s, out=0):
        z = bot(t) + (top(t) - bot(t)) * u
        f = max(0.03, math.sin(u * math.pi / 2)) ** 0.62 * (1 - 0.18 * max(0, u - 0.6) / 0.4)
        return (
            -4.2 + 8 * t + 1.1 * max(0, (t - 0.72) / 0.28) ** 1.5 * u - 0.45 * max(0, (0.1 - t) / 0.1) * u,
            s * (1.05 * w(t) * f + out),
            z,
        )

    NT, NU = 60, 22
    v = []
    for i in range(NT + 1):
        t = i / NT
        v += [pt(t, 1 - j / NU, -1) for j in range(NU)] + [pt(t, j / NU, 1) for j in range(NU + 1)]
    K = 2 * NU + 1
    haunt(
        mesh(
            v,
            [
                (i * K + j, i * K + j + 1, (i + 1) * K + j + 1, (i + 1) * K + j)
                for i in range(NT)
                for j in range(K - 1)
            ]
            + [tuple(range(K))],
            'white',
            par=p,
        ),
        's_hull',
    )
    for s in (-1, 1):
        for u, r in ((1, 0.05), (0.86, 0.022), (0.72, 0.035), (0.56, 0.03), (0.40, 0.014)):
            ln([pt(i / 40, u, s, 0.015) for i in range(41)], r * (1 if s < 0 else 0.6))
        for i in range(23):
            t = 0.02 + i * 0.0415
            ln([pt(t, u / 8, s, 0.01) for u in range(3, 9)], 0.010 if s < 0 else 0.006)
        for i in range(15):
            t = i / 40
            a, b = pt(t, 1, s), pt(t, 1, s)
            ln([a, (b[0], b[1], b[2] + 0.24)], 0.013)  # quarterdeck rail
        ln([(lambda q: (q[0], q[1], q[2] + 0.24))(pt(i / 40, 1, s)) for i in range(15)], 0.026)
    for i in range(10):
        x, y, z = pt(0.17 + i * 0.068, 0.64, -1, 0.02)
        haunt(box(x, y, z, 0.17, 0.05, 0.15, 'white', 0.02, par=p), 's_line')
    for i in range(5):
        x, y, z = pt(0.015 + i * 0.036, 0.84, -1, 0.02)
        haunt(box(x, y, z, 0.13, 0.05, 0.25, 'white', 0.02, par=p), 's_line')
        ln([(x - 0.10, y - 0.03, z + 0.15), (x, y - 0.03, z + 0.23), (x + 0.10, y - 0.03, z + 0.15)], 0.016)
    for r in range(2):
        for i in range(4):
            haunt(
                box(
                    -4.62 - 0.04 * r,
                    -0.48 + 0.32 * i,
                    1.02 + 0.55 * r,
                    0.05,
                    0.20,
                    0.32,
                    'white',
                    0.02,
                    par=p,
                ),
                's_line',
            )
    for y in (-0.5, 0, 0.5):
        lantern(group(-4.85, y, 2.35, 0.24, par=p))
    ln(
        [
            pt(1, 0.62, 0),
            (4.75, 0, 0.55),
            (5.35, 0, 0.85),
            (5.62, 0, 1.30),
            (5.45, 0, 1.62),
            (5.22, 0, 1.52),
            (5.26, 0, 1.34),
        ],
        0.06,
    )
    ln([pt(0.95, 0.8, 0), (5.1, 0, 1.0), (5.5, 0, 1.25)], 0.03)
    ln([(3.5, 0, 1.0), (7.2, 0, 2.45)], 0.06)
    b = math.radians(58)
    d = Vector((math.sin(b), math.cos(b), 0))
    n = Vector((math.cos(b), -math.sin(b), 0))

    def cloth(vv, f, uv):
        o = mesh(vv, f, 'sail', par=p)
        l = o.data.uv_layers.new(name='u')
        for q in o.data.loops:
            l.data[q.index].uv = uv[q.vertex_index]
        return haunt(o, 's_sail')

    def square(x, z1, z0, h1, h0, belly):
        A, H = 44, 34
        vv = []
        uv = []
        br = 1 + 0.18 * math.sin(wind + x)
        for j in range(H + 1):
            q = j / H
            for i in range(A + 1):
                s = 2 * i / A - 1
                e = 1 - s * s
                z = z1 + (z0 - z1) * q + 0.26 * e * q * q
                o = (
                    0.12
                    + belly * br * (e**0.8) * math.sin(math.pi * min(1, 0.08 + 0.78 * q))
                    + 0.07 * q * math.sin(s * 7 + q * 4 + wind + x)
                    + 0.03 * math.sin(s * 17 + x * 3) * (0.3 + q)
                )
                vv.append(
                    tuple(
                        Vector((x, 0, z))
                        + d * s * (h1 + (h0 - h1) * q - 0.10 * math.sin(q * math.pi))
                        + n * o
                    )
                )
                uv.append((i / A, q))
        cloth(
            vv,
            [
                (j * (A + 1) + i, j * (A + 1) + i + 1, (j + 1) * (A + 1) + i + 1, (j + 1) * (A + 1) + i)
                for j in range(H)
                for i in range(A)
            ],
            uv,
        )
        a = Vector((x, 0, z1 + 0.04)) + n * 0.1
        ln([tuple(a - d * (h1 + 0.2)), tuple(a), tuple(a + d * (h1 + 0.2))], 0.042)
        for s in (-1, 1):
            e_ = a + d * s * (h1 + 0.12)
            ln(
                [
                    tuple(e_),
                    tuple(e_ + Vector((0.05 * math.sin(wind), 0, -0.5))),
                    tuple(Vector((x, 0, z0)) + d * s * h0 * 1.02 + n * 0.25),
                ],
                0.010,
            )
        return a, h1

    masts = [(-2.35, 5.4, 0.84), (0.25, 7.2, 1.04), (2.6, 6.2, 0.95)]
    for x, h, k in masts:
        haunt(
            lathe([(0.12 * k, -0.4), (0.09 * k, h * 0.6), (0.03, h)], 'white', (x, 0, 0.3), n=14, par=p),
            's_line',
        )
        H = h + 0.3
        z = 1.45 if x < -1 else 1.05
        L = H - z
        ys = []
        for a_, b_, c_, d_, e_ in (
            (0.36, 0.10, 1.45, 1.62, 0.60),
            (0.66, 0.385, 1.14, 1.42, 0.52),
            (0.87, 0.69, 0.80, 1.08, 0.38),
        ):
            ys.append(square(x, z + L * a_, z + L * b_, c_ * k, d_ * k, e_ * k))
        for a, h1 in ys:
            [ln([tuple(a + d * s * h1), (x, 0, a.z + L * 0.15)], 0.009) for s in (-1, 1)]
        haunt(
            lathe(
                [(0.18 * k, -0.06), (0.30 * k, 0.02), (0.31 * k, 0.24)],
                'white',
                (x, 0, z + L * 0.375),
                n=18,
                par=p,
            ),
            's_hull',
        )
        ring(x, 0, z + L * 0.375 + 0.24, 0.31 * k, 0.022, 'white', (0, 0, 0), par=p)
        for s in (-1, 1):
            apex = (x, s * 0.10, z + L * 0.37)
            feet = [pt((x + 4.2) / 8 - 0.085 + 0.027 * i, 0.99, s, 0.06) for i in range(6)]
            for f in feet:
                ln([f, apex], 0.013 if s < 0 else 0.008)
            for r in range(1, 12):
                q = r / 13
                ln(
                    [tuple(a + (c - a) * q for a, c in zip(f, apex)) for f in (feet[0], feet[-1])],
                    0.008 if s < 0 else 0.005,
                )
        g = [
            (
                x - 1.25 * k * i / 14,
                0.09 * math.sin(i * 0.7 - wind),
                H - 0.03 + 0.14 * (i / 14) * math.sin(i * 0.6 - wind),
            )
            for i in range(15)
        ]
        vv = []
        uv = []
        for i, (a, y, c) in enumerate(g):
            vv += [(a, y, c - 0.13 * (1 - i / 18)), (a, y, c + 0.13 * (1 - i / 18))]
            uv += [(0.1, 0.55 * i / 14), (0.4, 0.55 * i / 14)]
        cloth(vv, [(2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2) for i in range(14)], uv)
    for A, B in (
        ((7.1, 0, 2.42), (2.6, 0, 6.4)),
        ((6.2, 0, 2.05), (2.6, 0, 5.0)),
        ((5.3, 0, 1.7), (2.6, 0, 3.9)),
        ((2.6, 0, 1.2), (0.25, 0, 6.8)),
        ((0.25, 0, 1.2), (-2.35, 0, 5.2)),
        ((-4.6, 0, 2.3), (-2.35, 0, 5.3)),
        ((2.6, 0, 6.4), (0.25, 0, 7.1)),
        ((-2.35, 0, 5.6), (0.25, 0, 7.1)),
        ((-4.4, 0.4, 2.2), (-2.35, 0, 3.6)),
        ((-4.4, -0.4, 2.2), (-2.35, 0, 3.6)),
    ):
        ln([A, tuple((a + c) / 2 - (0.06 if i == 2 else 0) for i, (a, c) in enumerate(zip(A, B))), B], 0.012)

    def tri(a, b_, c, belly):
        a, b_, c = map(Vector, (a, b_, c))
        E = 22
        vv = []
        uv = []
        ix = {}
        for i in range(E + 1):
            for j in range(E + 1 - i):
                u, q = i / E, j / E
                r = 1 - u - q
                ix[i, j] = len(vv)
                vv.append(
                    tuple(
                        a * u
                        + b_ * q
                        + c * r
                        + Vector((0, -1, 0)) * belly * 27 * u * q * r * (1 + 0.15 * math.sin(wind))
                        + Vector((0, 0.05 * math.sin(9 * u + wind), 0))
                    )
                )
                uv.append((u * 0.9 + 0.05, (1 - q) ** 1.2 * 0.92))
        cloth(
            vv,
            [(ix[i, j], ix[i + 1, j], ix[i, j + 1]) for i in range(E) for j in range(E - i)]
            + [(ix[i + 1, j], ix[i + 1, j + 1], ix[i, j + 1]) for i in range(E) for j in range(E - i - 1)],
            uv,
        )

    tri((6.95, 0, 2.45), (3.4, 0, 5.5), (3.9, -0.1, 1.95), 0.32)
    tri((5.9, 0, 2.05), (3.1, 0, 4.2), (3.4, -0.1, 1.7), 0.25)
    # aft fore-and-aft sail
    tri((-4.75, 0, 2.75), (-2.55, 0, 4.5), (-2.5, 0, 2.2), -0.25)
