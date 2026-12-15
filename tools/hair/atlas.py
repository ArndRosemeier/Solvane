"""Generate dye-neutral hair clumps. V runs along a lock, U across it."""
from io import BytesIO

import numpy as np
from PIL import Image


def smooth(t):
    x = np.clip(t, 0, 1)
    return x * x * (3 - 2 * x)


def png(*channels):
    data = np.stack(np.broadcast_arrays(*channels), axis=-1)
    stream = BytesIO()
    Image.fromarray(np.clip(data.round(), 0, 255).astype('uint8')).save(stream, 'PNG')
    return stream.getvalue()


def atlas():
    # Four neighbouring locks. Both ends taper as some exports flip root and tip.
    y, x = (np.indices((512, 512)) + .5) / 512
    a = 2 * np.pi * y
    u = (4 * x) % 1
    phase = np.floor(4 * x)
    sweep = np.sin(a + phase) + .42 * np.sin(2 * a - phase)
    t = u + .018 * sweep + .009 * np.cos(3 * a + 8 * u)
    strand = t * 2 * np.pi
    clusters = np.sin(3 * strand + phase) + .55 * np.sin(7 * strand - a)
    grain = np.sin(23 * strand + clusters) + .6 * np.sin(41 * strand + a)
    fibres = np.sin(12 * strand + .7 * clusters + a)
    height = .7 * clusters + .28 * fibres + .20 * grain
    side = smooth((np.minimum(t, 1 - t) - .014 + .010 * grain) / .072)
    tips = smooth((np.minimum(y, 1 - y) - .029 + .021 * clusters + .015 * grain) / .052)
    alpha = np.rint(255 * side * tips)
    # The last half-chart is for the outermost flyaways. Break up both
    # ends of a lock into shorter bundles, leaving the central tuft intact.
    f = (x - .875) * 8 + .024 * sweep
    split = np.sin(f * 38 + 1.3 * np.sin(f * 19) + a) + .38 * grain
    side_fade = smooth((np.minimum(f, 1 - f) + .027 * split) / .16)
    tip_fade = smooth((np.minimum(y, 1 - y) - .107 + .085 * split) / .092)
    alpha = np.where(x < .875, alpha, np.rint(255 * side_fade * tip_fade))
    assert np.mean(alpha == 255) >= .65
    light = 210 + 21 * height + 10 * grain + 10 * np.cos(a + phase) + 6 * fibres
    # Channel-correlated values keep the dye hue stable even on pale hair.
    colour = png(light, light, light, alpha)
    core = png(light * .83, light * .83, light * .83)
    dy, dx = np.gradient(height)
    nx, ny = -.57 * dx, -1.6 * dy
    unit = 127 / np.sqrt(1 + nx * nx + ny * ny)
    normal = png(128 + unit * nx, 128 + unit * ny, 128 + unit)
    def half(channel):
        return channel.reshape(256, 2, 256, 2).mean((1, 3))
    orm = png(half(230 + 13 * height), half(160 - 14 * height - 6 * fibres), 0)
    return colour, normal, orm, core
