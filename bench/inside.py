#!/usr/bin/python3
# inside.py APP: in the container. Starts labwc and APP, types with a mouse on pkeys, prints what APP got.
import os, subprocess as sp, sys, time, http.server, threading, urllib.parse
app = sys.argv[1]
W, H = 414, 896
run = '/run/xdg'; os.makedirs(run, 0o700, exist_ok=True); os.makedirs('/tmp/.X11-unix', exist_ok=True)
os.environ.update(XDG_RUNTIME_DIR=run, HOME='/root', VPTR_W=str(W), VPTR_H=str(H), LC_ALL='C.UTF-8')
os.makedirs('/root/.config/labwc', exist_ok=True)
sp.run(['cp', '/bench-rc.xml', '/root/.config/labwc/rc.xml'])
log = lambda n: open(f'/tmp/{n}.log', 'w')
sp.Popen(['labwc'], env=dict(os.environ, WLR_BACKENDS='headless', WLR_RENDERER='pixman', WLR_HEADLESS_OUTPUTS='1'), stdout=log('labwc'), stderr=sp.STDOUT)
def until(f, s=20):
    end = time.time() + s
    while time.time() < end:
        if f(): return True
        time.sleep(.1)
    return False
until(lambda: os.path.exists(run + '/wayland-0')); os.environ['WAYLAND_DISPLAY'] = 'wayland-0'
sp.run(['wlr-randr', '--output', 'HEADLESS-1', '--custom-mode', '828x1792', '--scale', '2'], check=True)
got = '/tmp/got.txt'; open(got, 'w').close()
GTK = '''import gi,sys
gi.require_version("Gtk","3.0")
from gi.repository import Gtk
w=Gtk.Window();e=Gtk.Entry();w.add(e)
if "SECRET" in __import__("os").environ: e.set_visibility(False);e.set_input_purpose(Gtk.InputPurpose.PASSWORD)
e.connect("changed",lambda e:open("/tmp/got.txt","w").write(e.get_text()));w.show_all();Gtk.main()'''
QT = '''from PyQt6.QtWidgets import *
a=QApplication([]);e=QLineEdit();e.textChanged.connect(lambda t:open("/tmp/got.txt","w").write(t));e.show();a.exec()'''
if app == 'firefox':
    class S(http.server.BaseHTTPRequestHandler):
        def do_GET(s):
            s.send_response(200); s.send_header('Content-Type', 'text/html; charset=utf-8'); s.end_headers()
            q = urllib.parse.urlparse(s.path)
            if q.path == '/t': open(got, 'w').write(urllib.parse.unquote(q.query))
            elif q.path == '/': s.wfile.write(b'<textarea autofocus style="width:90%;height:300px" oninput="fetch(\'/t?\'+encodeURIComponent(this.value))"></textarea>')
        def log_message(*a): pass
    threading.Thread(target=http.server.HTTPServer(('127.0.0.1', 8000), S).serve_forever, daemon=True).start()
os.environ.update(QT_QPA_PLATFORM='wayland', GDK_BACKEND='wayland')
until(lambda: os.path.exists('/tmp/.X11-unix/X0'), 5); os.environ['DISPLAY'] = ':0'
cmd = {'foot': ['foot', 'sh', '-c', 'cat >' + got], 'xterm': ['xterm', '-u8', '-e', 'cat >' + got],
       'gtk': ['python3', '-c', GTK], 'qt': ['python3', '-c', QT], 'firefox': ['firefox', '--no-remote', 'http://127.0.0.1:8000/']}[app]
sp.Popen(cmd, stdout=log('app'), stderr=sp.STDOUT); time.sleep(12 if app == 'firefox' else 3)
if app == 'firefox': ptr_first = True
os.makedirs('/root/.config/pkeys'); open('/root/.config/pkeys/config', 'w').write('dictation = touch /tmp/said\nlanguages = en, ru\ncapitals = %s\n' % ('on' if 'WORDS' in os.environ else 'off'))
keys = sp.Popen(['/out/pkeys-amd64'], env=dict(os.environ, PKEYS_PROF='1'), stdout=log('pkeys'), stderr=sp.STDOUT); time.sleep(1.5)
shot = lambda n: sp.run(['grim', f'/out/{app}-{n}.png'])
top = H - 316 + 44  # of the first row of letters
MARKS = ".,?!'"
EN = ['qwertyuiop', 'asdfghjkl', 'zxcvbnm']; RU = ['йцукенгшщзх', 'фывапролджэ', 'ячсмитьбю']; SY = ['1234567890', '-/:;()₽&@"', MARKS]
SY2 = ['[]{}#%^*+=', '_\\|~<>$€£•', MARKS]; EM = ['😀😃😄😁😆😅😂🤣', '😊😇🙂🙃😉😍🥰😘']; HEARTS = ['❤🧡💛💚💙💜🖤🤍']
state = dict(rows=EN)
ptr = lambda *a: sp.run(['python3', '/ptr.py', str(W), str(H), *a], stdout=sp.DEVNULL, check=True)
at = lambda x, row: (4 + x * 406, top + 27 + 54 * row)
EXTRA = ['esc', 'tab', 'ctrl', 'alt', 'left', 'down', 'up', 'right']
FIXED = {'sym': at(.06, 3), 'emoji': at(.18, 3), ' ': at(.5, 3), 'enter': at(.88, 3), 'shift': at(.04, 2), 'back': at(.96, 2),
         'globe': (85, top + 243), 'super': (166, top + 243), 'hide': (248, top + 243), 'mic': (329, top + 243)}
def place(c):
    if c in EXTRA: return 4 + (EXTRA.index(c) + .5) / 8 * 406, top - 19
    if c in FIXED: return FIXED[c]
    if c.startswith('kind'): return at(.125 + (int(c[4:]) + .5) * .09375, 3)
    r = state['rows']; i = next(i for i, l in enumerate(r) if c in l); n, of = len(r[i]), max(map(len, r)); j = r[i].index(c)
    return at((1.5 + (j + .5) * (of - 3) / n) / of if i == 2 and n + 3 <= of else ((of - n) / 2 + j + .5) / of, i)
def press(c):
    x, y = place(c); ptr(f'tap {x} {y}')
def text(t):
    for c in t:
        if c.isupper(): press('shift')
        press(c.lower())
if app == 'firefox': ptr('tap 100 200')
if 'WORDS' in os.environ: exec(open('/words.py').read()); sys.exit()
shot('1-en'); text('Hello qz')
press('back'); press('globe'); state['rows'] = RU; text('Привет ')
def hold(c, slide, n=None):
    x, y = place(c)
    ptr(f'down {x} {y}', 'wait 550', f'move {x + slide} {y}', 'wait 60', f'run grim /out/{app}-hold-{n}.png', 'up')
hold('е', 0, 'yo'); hold('ь', 0, 'hard'); shot('2-ru')
press('sym'); state['rows'] = SY; text('1₽,'); hold("'", 0, 'tick'); shot('3-sym'); press('shift'); state['rows'] = SY2; text('€'); shot('3-sym2')
press(' '); state['rows'] = RU; text('я')
a = place('sym'); state['rows'] = SY; b = place('7'); state['rows'] = RU  # slides to a sign, and is back at the letters
ptr(f'down {a[0]} {a[1]}', 'wait 60', f'move {(a[0] + b[0]) / 2} {(a[1] + b[1]) / 2}', 'wait 60', f'move {b[0]} {b[1]}', 'wait 60', f'run grim /out/{app}-slide.png', 'up'); text('ю')
if app != 'xterm':  # it has no such letters
    press('emoji'); state['rows'] = EM; time.sleep(.3); shot('4-emoji'); text('😀🥰'); press('kind3'); state['rows'] = HEARTS; time.sleep(.2); text('❤🤍'); shot('4-hearts'); press('sym')
state['rows'] = SY
press('sym'); text('.!')
line = app in ('foot', 'xterm')
if not line: press('left'); text('2'); press('right')  # before the last one
press('enter'); time.sleep(.6)
want = 'Hello qПривет ёъ1₽,`€ я7ю' + ('' if app == 'xterm' else '😀🥰❤\ufe0f🤍') + '.!'
if app == 'xterm': want = want.replace('q', 'qz\x08', 1)  # its Back is ^H unless told otherwise
if not line: want = want.replace('.!', '.2!')
g = open(got).read().strip('\n')
# On the Russian page: Ctrl+U clears a line of a terminal, Ctrl+A chooses all of a field; what follows is all there is.
press('sym'); state['rows'] = RU; text('аб '); time.sleep(.3); press('ctrl'); press('г' if line else 'ф'); text('да'); press('enter'); time.sleep(.6)
g2 = open(got).read().strip('\n').split('\n')[-1]
if g2 != 'да': g += ' then ' + repr(g2)
press('super'); press('ы'); press('super'); press('super'); press('mic'); time.sleep(.3)
for f in ('super-s', 'super'):
    if not os.path.exists('/tmp/' + f): print('BAD ', app, f, 'did nothing')
if not os.path.exists('/tmp/said'): print('BAD ', app, 'the microphone started nothing')
press('hide'); time.sleep(.7); shot('5-hidden')
sp.run(['/out/pkeys-amd64', 'toggle']); time.sleep(.7); shot('6-again')
print('OK  ' if g == want and keys.poll() is None else 'BAD ', app, repr(g), '' if g == want else 'want ' + repr(want), '| pkeys', 'alive' if keys.poll() is None else 'DEAD')
own = open('/tmp/pkeys.log').read()
if 'letter' in own: print('BAD ', app, 'letters missing')
print('\n'.join(own.splitlines()[:3]))
if g != want or keys.poll() is not None: print(open('/tmp/app.log').read()[-800:], open('/tmp/labwc.log').read()[-600:])
