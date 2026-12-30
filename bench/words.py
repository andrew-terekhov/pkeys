# Part of inside.py: swipes and takes offers, and looks at what the app got.
def swipe(w, ms=None):
    ptr('way %d ' % (ms or 130 * len(w)) + ' '.join('%f %f' % place(c) for c in w)); time.sleep(.05)
# The row above the letters needs a moment after it has changed.
def offer(i): time.sleep(.25); ptr(f'tap {4 + (i + .5) * 406 / 3.4} {top - 19}'); time.sleep(.05)
def clear(): offer(3.0 - .3)
time.sleep(1)
def own(l):
    p = f'/root/.local/share/pkeys/{l}.own'; return open(p).read() if os.path.exists(p) else None
if 'SECRET' in os.environ:  # a password: nothing offered, swiped or learned
    swipe('hello'); text('wor '); text('wor'); time.sleep(.1); shot('secret'); press('enter'); sp.run(['/out/pkeys-amd64', 'hide']); time.sleep(.8)
    g = open(got).read(); print('OK  ' if g == 'hwor wor' and own('en') is None else 'BAD ', 'secret', repr(g), own('en')); sys.exit()
foot = app == 'foot'  # it says that it is a terminal: no words above the letters, but swipes
swipe('hello'); shot('w1')
# Drawn while the finger is down.
x = [place(c) for c in 'world']
ptr(f'down {x[0][0]} {x[0][1]}', *[f'move {a[0] + (b[0] - a[0]) * i / 6} {a[1] + (b[1] - a[1]) * i / 6}' for a, b in zip(x, x[1:]) for i in range(1, 7)], f'run grim /out/{app}-w2.png', 'up')
text('keyb'); time.sleep(.1); shot('w3'); foot or offer(0); press('sym'); state['rows'] = SY; press('.'); press('sym'); state['rows'] = EN
press('globe'); state['rows'] = RU; time.sleep(.2)
swipe('привет'); swipe('мир'); press('back'); swipe('какдела'[:3]); text(' еще'); time.sleep(.1); shot('w4'); foot or offer(0); press('shift'); swipe('москва'); shot('w5')
text(' ми'); time.sleep(.1); shot('w6'); foot or clear(); time.sleep(.1); shot('w7'); [press('back') for _ in range(3)]
press('enter'); time.sleep(.8)
g = open(got).read().strip('\n')
while app == 'xterm' and '\x08' in g: i = g.index('\x08'); g = g[:i - 1] + g[i + 1:]  # its Back, here only a sign
want = 'hello world keyb. привет как еще Москва' if foot else 'hello world keyboard. привет как ещё Москва' if app == 'xterm' else 'Hello world keyboard. Привет как ещё Москва'
print('OK  ' if g == want and keys.poll() is None else 'BAD ', app, repr(g), '' if g == want else 'want ' + repr(want))
print('\n'.join(l for l in open('/tmp/pkeys.log').read().splitlines() if not l.startswith('press'))[:900])
sp.run(['/out/pkeys-amd64', 'hide']); time.sleep(.8)
print('learned:', repr(own('ru')), oct(os.stat('/root/.local/share/pkeys/ru.own').st_mode) if own('ru') else '')
if own('ru'):
    sp.run(['/out/pkeys-amd64', 'forget', 'Привет']); print('without one:', repr(own('ru')))
    sp.run(['/out/pkeys-amd64', 'forget']); print('without any:', repr(own('ru')))
# How a swipe is written down.
p = sp.Popen(['/out/pkeys-amd64', 'practice', 'ru', '2', '/tmp/way.tsv'], stdout=sp.PIPE); sp.run(['/out/pkeys-amd64', 'show']); time.sleep(1); swipe('мир'); time.sleep(.3); swipe('как'); time.sleep(.3)
print('practice:', p.poll(), [len(l.split('\t')) for l in open('/tmp/way.tsv')], '|'.join(p.stdout.read().decode().split('\n')[2:4])); sp.run(['/out/pkeys-amd64', 'hide']); time.sleep(.8)
print(open('/proc/%d/status' % keys.pid).read().split('VmRSS:')[1].split('\n')[0].strip(), 'hidden')
