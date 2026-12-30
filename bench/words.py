# Part of inside.py: swipes and takes offers, and looks at what the app got.
def swipe(w, ms=None):
    ptr('way %d ' % (ms or 130 * len(w)) + ' '.join('%f %f' % place(c) for c in w)); time.sleep(.05)
def offer(i): ptr(f'tap {4 + (i + .5) * 406 / 3} {H - 316 - 36 + 6 + 18}'); time.sleep(.05)
time.sleep(1); swipe('hello'); shot('w1')
# Drawn while the finger is down.
x = [place(c) for c in 'world']
ptr(f'down {x[0][0]} {x[0][1]}', *[f'move {a[0] + (b[0] - a[0]) * i / 6} {a[1] + (b[1] - a[1]) * i / 6}' for a, b in zip(x, x[1:]) for i in range(1, 7)], f'run grim /out/{app}-w2.png', 'up')
text('keyb'); time.sleep(.1); shot('w3'); offer(0); press('sym'); state['rows'] = SY; press('.'); press('sym'); state['rows'] = EN
press('globe'); state['rows'] = RU; time.sleep(.2)
swipe('привет'); swipe('мир'); press('back'); swipe('какдела'[:3]); text(' еще'); time.sleep(.1); shot('w4'); offer(0); press('shift'); swipe('москва'); shot('w5')
press('enter'); time.sleep(.8)
g = open(got).read().strip('\n')
while app == 'xterm' and '\x08' in g: i = g.index('\x08'); g = g[:i - 1] + g[i + 1:]  # its Back, here only a sign
want = 'hello world keyboard. привет как ещё Москва'
print('OK  ' if g == want and keys.poll() is None else 'BAD ', app, repr(g), '' if g == want else 'want ' + repr(want))
print('\n'.join(l for l in open('/tmp/pkeys.log').read().splitlines() if not l.startswith('press'))[:900])
sp.run(['/out/pkeys-amd64', 'hide']); time.sleep(.8)
print('learned:', repr(open('/root/.local/share/pkeys/ru.own').read()) if os.path.exists('/root/.local/share/pkeys/ru.own') else None)
print(open('/proc/%d/status' % keys.pid).read().split('VmRSS:')[1].split('\n')[0].strip(), 'hidden')
