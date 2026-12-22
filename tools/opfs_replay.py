"""Run against the loopback server in an isolated browser profile."""
from playwright.sync_api import sync_playwright

with sync_playwright() as playwright:
    browser = playwright.chromium.launch(channel="chrome")
    page = browser.new_page()
    page.goto("http://127.0.0.1:8765/")
    page.evaluate("""async () => {
        const response = await fetch('assets/archives.json')
        const revisions = JSON.parse(response.headers.get('X-Sacred-Revisions'))
        const name = 'assets/world.zip', length = (await response.json())[name]
        window.readRange = () => new Promise((resolve, reject) => {
            const worker = new Worker('./prefetch.js')
            const timeout = setTimeout(() => {
                worker.terminate()
                reject(Error('Missing worker response'))
            }, 10000)
            worker.onerror = e => reject(Error(e.message))
            worker.onmessage = async ({data}) => {
                clearTimeout(timeout)
                worker.terminate()
                const hash = await crypto.subtle.digest('SHA-256', data.data)
                resolve([data.data.byteLength, ...new Uint8Array(hash)])
            }
            worker.postMessage({archives:[[name,length]], chunk:65536,
                                budget:4194304, full:false, revisions})
        })
    }""")
    first = page.evaluate("readRange()")
    assert first[0] == 4194304
    page.route("**/world.zip", lambda route: route.abort())
    assert page.evaluate("readRange()") == first
    browser.close()
    print("OPFS replay with archive access blocked passed")
