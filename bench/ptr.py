#!/usr/bin/python3
# ptr.py W H "tap X Y" "hold X Y MS" "down X Y" "move X Y" "up" "way MS X Y X Y ..." "wait MS" ...: a virtual pointer, for a test compositor
# only: refuses the desktop's own socket. Prints CLOCK_REALTIME at each press.
import os, socket, struct, sys, time
d, n = os.environ['XDG_RUNTIME_DIR'], os.environ['WAYLAND_DISPLAY']
if d.rstrip('/') == f'/run/user/{os.getuid()}': sys.exit('not on the desktop itself')
s = socket.socket(socket.AF_UNIX); s.connect(f'{d}/{n}')
def m(o, op, *a): p = b''.join(struct.pack('<I', x) if isinstance(x, int) else x for x in a); s.sendall(struct.pack('<II', o, (8 + len(p)) << 16 | op) + p)
def st(t): t = t.encode() + b'\0'; return struct.pack('<I', len(t)) + t + b'\0' * (-len(t) % 4)
m(1, 1, 2); m(1, 0, 3); b = b''; g = None
while True:
    b += s.recv(65536); end = False
    while len(b) >= 8:
        i, h = struct.unpack_from('<II', b); l = h >> 16
        if len(b) < l: break
        if i == 2 and h & 0xffff == 0:
            name, k = struct.unpack_from('<II', b, 8)
            if b[16:16 + k - 1] == b'zwlr_virtual_pointer_manager_v1': g = name
        end |= i == 3; b = b[l:]
    if end: break
I = 'zwlr_virtual_pointer_manager_v1'
m(2, 0, g, st(I), 1, 4); m(4, 0, 0, 5)
W, H = int(sys.argv[1]), int(sys.argv[2])
now = lambda: int(time.monotonic() * 1000) & 0xffffffff
def at(x, y): m(5, 1, now(), round(float(x) * 10), round(float(y) * 10), W * 10, H * 10); m(5, 4)
def button(v):
    if v: print('press %.6f' % time.time())
    m(5, 2, now(), 0x110, v); m(5, 4)
def way(ms, *p):  # from key to key as a finger goes: slower at each, and rounding the corners
    p = [(float(x), float(y)) for x, y in zip(p[::2], p[1::2])]; n = max(int(float(ms) / 16), 4); s = []
    for i in range(n * 4 + 1):
        t = i / (n * 4) * (len(p) - 1); j = min(int(t), len(p) - 2); t -= j; t = t * t * (3 - 2 * t)
        s.append(tuple(a + (b - a) * t for a, b in zip(p[j], p[j + 1])))
    at(*s[0]); time.sleep(.02); button(1)
    for i in range(1, n + 1):
        k = s[max(0, i * 4 - 3):i * 4 + 3] if i < n else [s[-1]]
        time.sleep(.016); at(*(sum(v) / len(k) for v in zip(*k)))
    time.sleep(.016); button(0); time.sleep(.04)
for c in sys.argv[3:]:
    w, *a = c.split()
    if w == 'run': __import__('subprocess').run(a)
    if w == 'way': way(*a)
    if w == 'wait': time.sleep(float(a[0]) / 1000)
    if w in ('tap', 'hold', 'down', 'move'): at(*a[:2])
    if w in ('tap', 'hold', 'down'): time.sleep(.02); button(1)
    if w in ('tap', 'hold'): time.sleep(float((a + ['60'])[2]) / 1000)
    if w in ('tap', 'hold', 'up'): button(0); time.sleep(.04)
time.sleep(.05)
