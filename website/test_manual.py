"""Optional browser smoke test. Run with Playwright and Chromium installed."""
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
import shutil
import sys
import threading

from playwright.sync_api import sync_playwright


class Quiet(SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


def exercise(page, base):
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("response", lambda r: errors.append(r.url) if r.status >= 400 else None)
    page.set_default_timeout(5000)
    page.goto(base + "index.html")
    page.locator('#sigils button[title="Magician"]').click()
    page.click("#class-guide")
    page.wait_for_selector('.sigil a[aria-current][href="#classes/magician"]')
    book = page.evaluate("MANUAL")
    magician = next(c for c in book["classes"] if c["id"] == "magician")
    skill = magician["abilities"][-1]
    page.fill("#spell", skill["name"])
    assert page.locator("#book details:visible").count() == 1
    page.keyboard.press("Control+k")
    page.fill("#query input", skill["name"])
    page.keyboard.press("ArrowDown")
    page.keyboard.press("Enter")
    anchor = "#skill-" + skill["id"] + "[open]"
    page.wait_for_selector(anchor)
    page.click("#save")
    page.reload()
    page.wait_for_selector(anchor)
    page.click('.chapter[href="#controls"]')
    page.fill("#binding", "jump")
    assert page.locator("#bindings .listrow:visible kbd").first.inner_text() == book["keys"]["jump"][1]
    page.click("#saved")
    page.click("#matches a")
    page.wait_for_selector(anchor)
    page.evaluate("location.hash='people/elf'")
    page.wait_for_selector('#race')
    for word in ("Sylvaris", "Cinderwick", "Arrival & factions"):
        assert word in page.inner_text("article")
    page.evaluate("location.hash='classes/enchanter/trainers'")
    page.wait_for_selector("#trainers")
    for word in ("Tiz Flux", "Cinderwick · Workshop"):
        assert word in page.inner_text("#trainers")
    page.click('.chapter[href="#party"]')
    page.check("#eligible")
    for level in (book["start_level"], book["start_level"] + 1, book["level_cap"]):
        page.fill("#hero", str(level))
        expected = [p for p in book["companions"] if p["level"] + book["party"]["companion_level_gap"] <= level]
        assert page.locator("#roster strong").all_text_contents() == [p["name"] for p in expected]
    page.click('.chapter[href="#challenge"]')
    page.click("#modes-list button:last-child")
    assert page.inner_text("#mode-info h3") == book["difficulty"][-1]["name"]
    page.click("#reading")
    page.fill("#scale", "140")
    page.check("#contrast")
    page.keyboard.press("Escape")
    page.reload()
    assert page.locator("body.high").count() == 1
    assert page.input_value("#scale") == "140"
    page.set_viewport_size({"width": 390, "height": 844})
    page.click("#menu")
    page.click('.chapter[href="#start"]')
    page.click("#origin-info a")
    page.wait_for_selector("#destinations .flash")
    chapters = page.locator(".chapter").evaluate_all("links => links.map(a=>a.hash)")
    for width in (320, 390, 768, 1024, 1440):
        page.set_viewport_size({"width": width, "height": 850})
        for chapter in chapters:
            page.evaluate("hash => location.hash=hash", chapter)
            page.wait_for_selector(f'.chapter[aria-current][href="{chapter}"]', state="attached")
            page.evaluate("document.fonts.ready")
            assert page.evaluate("document.documentElement.scrollWidth <= innerWidth"), (chapter, width)
            assert not any(bad in page.inner_text("article") for bad in ("undefined", "NaN", "[object Object]"))
    assert not errors, errors
    print(f"Verified {len(chapters)} chapters at five viewport widths and interactive controls.")


if __name__ == "__main__":
    directory = sys.argv[1] if len(sys.argv) > 1 else Path(__file__).parent
    with ThreadingHTTPServer(("127.0.0.1", 0), partial(Quiet, directory=directory)) as server:
        threading.Thread(target=server.serve_forever, daemon=True).start()
        with sync_playwright() as pw:
            browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
            exercise(browser.new_page(), f"http://127.0.0.1:{server.server_port}/")
            browser.close()
        server.shutdown()
