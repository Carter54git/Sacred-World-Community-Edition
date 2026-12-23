"""Chrome frame-time regression test. Run from repository root with converted assets.
Usage: python tools/town_frames.py <output-prefix> [game.html] [--field] [--gpu] [--refresh-poses]
Requires Playwright and Google Chrome. Uses a fresh browser profile.
"""
import json
import statistics
import re
from pathlib import Path
import sys
import threading
from playwright.sync_api import sync_playwright

sys.path.insert(0, 'web')
import serve

tag = sys.argv[1]
page = next((arg for arg in sys.argv[2:] if not arg.startswith('--')), 'game.html')
gpu = '--gpu' in sys.argv[2:]
field = '--field' in sys.argv[2:]
assets = Path('conversion/assets').resolve()
if not (assets / 'world.zip').is_file():
    raise SystemExit('Prepare the local game archives in conversion/assets first.')
server = serve.make(assets, 8766)
server.RequestHandlerClass.log_message = lambda *args: None
threading.Thread(target=server.serve_forever, daemon=True).start()
results = {}
with sync_playwright() as p:
    browser = p.chromium.launch(channel='chrome')
    t = browser.new_page(viewport={'width': 1024, 'height': 768})
    if gpu:
        t.add_init_script(path=Path(__file__).with_name('render_times.js'))
    if '--refresh-poses' in sys.argv:
        t.add_init_script('window.sacredRefreshPoses=true')
    t.on('pageerror', lambda e: print('EXCEPTION', e))
    sectors = set()

    def observe(message):
        line = message.text
        match = re.search(r'sector (\d+),(\d+): \d+ static objects', line)
        if match:
            sectors.add(tuple(map(int, match.groups())))
        if 'built at once' in line or message.type == 'error':
            print(line[:240])

    def missing(y):
        return sorted({(x,z) for x in range(51,54) for z in range(y-1,y+2)} - sectors)

    t.on('console', observe)
    t.add_init_script("""
        window.frames13 = []
        window.net13 = []
        let last = 0
        function frame() {
            const now = performance.now()
            if (last) frames13.push(now - last)
            last = now
            requestAnimationFrame(frame)
        }
        requestAnimationFrame(frame)
        const send = XMLHttpRequest.prototype.send
        XMLHttpRequest.prototype.send = function(...args) {
            const start = performance.now()
            try { return send.apply(this, args) }
            finally { net13.push(performance.now() - start) }
        }
    """)
    t.goto('http://127.0.0.1:8766/' + page + '?fullcache', wait_until='domcontentloaded')

    def command(*lines):
        t.keyboard.press('Backquote', delay=100)
        t.wait_for_timeout(400)
        for line in lines:
            t.keyboard.type(line, delay=70)
            t.keyboard.press('Enter', delay=90)
            t.wait_for_timeout(420)
        t.keyboard.press('Escape', delay=100)
        t.wait_for_timeout(500)

    def sample(stage):
        data = t.evaluate('()=>({frames:frames13.splice(0),xhr:net13.splice(0)})')
        if gpu:
            passes = data['render_passes'] = t.evaluate('samples.splice(0)')
            durations = [sum(row[-1] for row in frame) for frame in passes
                         if any(row[0] == 'ui' for row in frame)]
            if durations:
                print(stage, 'median render pass sum (ms)', round(statistics.median(durations), 3),
                      'samples', len(durations))
        data['heap'] = t.evaluate('sacredMemory().buffer.byteLength')
        results[stage] = data
        frames = sorted(data['frames'])
        print(stage, 'frames', len(frames), 'FPS', round(1000 * len(frames) / sum(frames), 2), 'p50/p95/p99/max ms',
              [round(frames[int((len(frames)-1)*q)],1) for q in (.5,.95,.99,1)],
              'over 50ms', sum(v > 50 for v in frames), 'XHR', len(data['xhr']))

    def click(x, y):
        t.mouse.move(x, y)
        t.wait_for_timeout(380)
        t.mouse.click(x, y, delay=200)

    t.wait_for_timeout(20000)
    click(40, 40)
    command('new-game --class gladiator')
    t.wait_for_timeout(21000)
    click(588, 635)
    t.wait_for_timeout(1200)
    t.set_viewport_size({'width': 1913, 'height': 906})
    command('god on', 'sector 52,38')
    t.wait_for_timeout(7500)
    sample('startup')
    gate = missing(38)
    print('Gate missing', gate)
    if field:
        t.mouse.click(1460, 310, delay=150)
        t.wait_for_timeout(4500)
        sample('field')
        t.mouse.move(1650, 340)
        t.mouse.down()
        t.wait_for_timeout(9000)
        t.mouse.up()
        sample('travel')
        t.screenshot(path=tag+'-field.png')
    command('sector 52,39')
    t.wait_for_timeout(5000)
    sample('transfer')
    town = missing(39)
    print('Town missing', town)
    for i, (x, y) in enumerate([(502,702), (135,470), (130,350), (1730,410), (1700,220)]):
        t.mouse.click(x, y, delay=160)
        t.wait_for_timeout(4200)
        sample('walk'+str(i))
    t.screenshot(path=tag+'-end.png')
    Path(tag+'.json').write_text(json.dumps(results))
    browser.close()
server.shutdown()
if gate or town:
    raise SystemExit('Incomplete sector streaming. Check browser logs and the route screenshot.')
