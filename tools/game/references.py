"""The local reference frames of sizes.py and scenario.py (#5477, #5770, docs/10 §8): their store, approval,
comparison and report.

Purpose: a change of the look in a scene and size seen without a person comparing by eye.
The store lies outside the repository, by default `references/sizes` (sizes.py's) and `references/scenarios`
(scenario.py's) in the game's data directory (`%LOCALAPPDATA%\\OpenSacred` on Windows, `$XDG_DATA_HOME/OpenSacred`
elsewhere), and holds a frame a file: `<store>/<mark>/<scene>/<width>x<height>/<frame>.png`, a scenario's scene its
case's name.
The mark names the converted assets the frames show: the hash of every archive's entries, their names, CRC-32s and
sizes, read from the archives' central directories, so that it changes exactly when a converted file does and a
conversion that rewrites the same files keeps it.
A reference is approved only by the tools' `--approve`; the references of another mark are set aside, never
compared.
The frames are pictures of the converted assets: the store, the runs and their report stay on the developer's
machine, never in the repository, CI or a publication (docs/08 §3).
"""

import hashlib
import html
import os
import shutil
import struct
import zipfile
import zlib

# The game's directory in the user's data directory, as opensacred-data's `converted::data_dir` names it.
DIRECTORY = 'OpenSacred'
# The mark's hex digits.
MARK_DIGITS = 16
# The report's file in the runs' directory.
REPORT = 'report.html'
# The tables of a channel's value darkened to a third, for the blocks alike, and halved, for those that differ.
DARK = bytes(value // 3 for value in range(256))
HALF = bytes(value // 2 for value in range(256))


def default_store(kind='sizes'):
    """The store's directory of the tool `kind` (`sizes`, `scenarios`) in the game's data directory, or None where the
    environment names none."""
    if os.name == 'nt':
        base = os.environ.get('LOCALAPPDATA')
    else:
        base = os.environ.get('XDG_DATA_HOME') or (
            os.path.join(os.environ['HOME'], '.local', 'share') if os.environ.get('HOME') else None)
    if not base or not os.path.isabs(base):
        return None
    return os.path.join(base, DIRECTORY, 'references', kind)


def assets_mark(assets):
    """The mark of the converted assets in `assets`: the first hex digits of the SHA-256 of each archive's name and
    of its entries' names, CRC-32s and sizes, the archives and the entries sorted by name."""
    digest = hashlib.sha256()
    archives = sorted(name for name in os.listdir(assets) if name.lower().endswith('.zip'))
    if not archives:
        raise RuntimeError(f'no archives in {assets}')
    for name in archives:
        digest.update(f'{name}\n'.encode('utf-8'))
        with zipfile.ZipFile(os.path.join(assets, name)) as archive:
            for entry in sorted(archive.infolist(), key=lambda entry: entry.filename):
                digest.update(f'{entry.filename} {entry.CRC:08x} {entry.file_size}\n'.encode('utf-8'))
    return digest.hexdigest()[:MARK_DIGITS]


def size_name(size):
    """A size's directory's name, `<width>x<height>`."""
    return f'{size[0]}x{size[1]}'


def reference(store, mark, scene, size, name):
    """The path of the reference of the frame `name` of `scene` at `size` under the mark `mark`."""
    return os.path.join(store, mark, scene, size_name(size), f'{name}.png')


def other_marks(store, marks):
    """The marks in the store other than those of `marks`, whose references are set aside."""
    if not os.path.isdir(store):
        return []
    return sorted(name for name in os.listdir(store)
                  if name not in marks and os.path.isdir(os.path.join(store, name)))


def has_mark(store, mark):
    """Whether the store holds any reference under `mark`."""
    return os.path.isdir(os.path.join(store, mark))


def approve(store, mark, scene, frames):
    """Makes the frames, `(size, name, frame)` as read_ppm returns a frame, the scene's references under `mark`, in
    place of all its earlier ones; returns their paths."""
    shutil.rmtree(os.path.join(store, mark, scene), ignore_errors=True)
    paths = []
    for size, name, frame in frames:
        path = reference(store, mark, scene, size, name)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        write_png(path, frame)
        paths.append(path)
    return paths


def _chunk(kind, data):
    """A PNG chunk of `kind` holding `data`."""
    return struct.pack('>I', len(data)) + kind + data + struct.pack('>I', zlib.crc32(kind + data) & 0xFFFFFFFF)


def write_png(path, frame):
    """Writes the frame `(width, height, rgb)` as a PNG of 8-bit RGB, each row of the filter 0."""
    width, height, data = frame
    stride = width * 3
    raw = b''.join(b'\x00' + data[y * stride:(y + 1) * stride] for y in range(height))
    with open(path, 'wb') as file:
        file.write(b'\x89PNG\r\n\x1a\n')
        file.write(_chunk(b'IHDR', struct.pack('>IIBBBBB', width, height, 8, 2, 0, 0, 0)))
        file.write(_chunk(b'IDAT', zlib.compress(raw, 6)))
        file.write(_chunk(b'IEND', b''))


def read_png(path):
    """The frame `(width, height, rgb)` of a PNG that write_png wrote: 8-bit RGB, not interlaced, each row of the
    filter 0."""
    with open(path, 'rb') as file:
        data = file.read()
    if data[:8] != b'\x89PNG\r\n\x1a\n':
        raise ValueError(f'{path} is no PNG')
    at, header, compressed = 8, None, []
    while at < len(data):
        length, kind = struct.unpack('>I4s', data[at:at + 8])
        body = data[at + 8:at + 8 + length]
        at += 12 + length
        if kind == b'IHDR':
            header = struct.unpack('>IIBBBBB', body)
        elif kind == b'IDAT':
            compressed.append(body)
        elif kind == b'IEND':
            break
    if header is None or header[2:] != (8, 2, 0, 0, 0):
        raise ValueError(f'{path} is no PNG of 8-bit RGB as write_png writes')
    width, height = header[:2]
    raw = zlib.decompress(b''.join(compressed))
    stride = width * 3 + 1
    if len(raw) != stride * height or any(raw[y * stride] for y in range(height)):
        raise ValueError(f'{path} holds rows of a filter other than 0')
    return width, height, b''.join(raw[y * stride + 1:(y + 1) * stride] for y in range(height))


def marked(frame, blocks, block):
    """The frame with each of the blocks `(bx, by)` of `block` pixels tinted red, the rest darkened."""
    width, height, data = frame
    pixels = bytearray(data.translate(DARK))
    for bx, by in blocks:
        x0, x1 = bx * block, min(width, (bx + 1) * block)
        for y in range(by * block, min(height, (by + 1) * block)):
            start, end = (y * width + x0) * 3, (y * width + x1) * 3
            tinted = bytearray(data[start:end].translate(HALF))
            tinted[0::3] = b'\xff' * (x1 - x0)
            pixels[start:end] = tinted
    return width, height, bytes(pixels)


def report(out, rows, original, tool='sizes.py'):
    """Writes the runs' report page of the tool `tool` into `out` and returns its path: for each row, `(scene, size,
    name, status, frame, reference, diff)` with the paths of the game's frame, its reference and its differences, a
    gallery of them beside the original's frame of the scene, `<original>/<scene>.png`, where `original` holds
    one."""
    def image(path, caption):
        if not path:
            return f'<figure><div class="none">no {html.escape(caption, quote=False)}</div></figure>'
        uri = 'file:///' + os.path.abspath(path).replace(os.sep, '/').lstrip('/')
        return (f'<figure><a href="{html.escape(uri)}"><img src="{html.escape(uri)}" loading="lazy"></a>'
                f'<figcaption>{html.escape(caption, quote=False)}</figcaption></figure>')

    title = html.escape(tool, quote=False)
    parts = ['<!DOCTYPE html>', f'<html lang="en"><head><meta charset="utf-8"><title>{title}: the frames</title>',
             '<style>body{font-family:sans-serif;margin:1em}section{margin-bottom:2em}'
             '.row{display:flex;gap:8px;align-items:flex-start}figure{margin:0;flex:1}img{width:100%}'
             '.none{padding:2em;background:#eee;text-align:center}.changed{color:#b00}.same{color:#070}'
             '.unknown{color:#777}</style></head><body>', f'<h1>The frames of {title}</h1>']
    scene = None
    for name_of_scene, size, name, status, frame, ref, diff in rows:
        if name_of_scene != scene:
            if scene is not None:
                parts.append('</section>')
            scene = name_of_scene
            parts.append(f'<section><h2>{html.escape(scene)}</h2>')
            theirs = os.path.join(original, f'{scene}.png') if original else None
            if theirs and os.path.exists(theirs):
                parts.append('<div class="row">' + image(theirs, "the original's frame, at 1024 x 768") + '</div>')
        kind = 'changed' if status.startswith('changed') else 'same' if status == 'same' else 'unknown'
        parts.append(f'<h3>{size_name(size)} {html.escape(name)}: <span class="{kind}">{html.escape(status)}</span>'
                     '</h3>')
        parts.append('<div class="row">' + image(frame, 'the frame') + image(ref, 'the reference')
                     + (image(diff, 'the blocks that differ') if diff else '') + '</div>')
    if scene is not None:
        parts.append('</section>')
    parts.append('</body></html>')
    path = os.path.abspath(os.path.join(out, REPORT))
    with open(path, 'w', encoding='utf-8', newline='') as file:
        file.write('\n'.join(parts) + '\n')
    return path
