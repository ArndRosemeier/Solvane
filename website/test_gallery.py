"""Run the homepage checks against website/ or an unpacked static website ZIP."""
from functools import partial
from http.server import ThreadingHTTPServer
from pathlib import Path
import shutil
import sys
import threading

from playwright.sync_api import sync_playwright
from test_manual import Quiet


def exercise(page, base):
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("response", lambda r: errors.append(r.url) if r.status >= 400 else None)
    page.set_default_timeout(12000)
    page.goto(base)
    page.evaluate("document.fonts.ready")
    assert page.locator("audio").evaluate_all("els => els.every(a => a.paused)")
    for width, height in [(320, 620), (390, 844), (760, 390), (820, 1180),
                          (1024, 768), (1280, 720), (1440, 900), (1920, 1080)]:
        page.set_viewport_size(dict(width=width, height=height))
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth"), width
        assert page.evaluate("""() => {
            const rect = s => document.querySelector(s).getBoundingClientRect();
            return rect('.intro h1').top >= rect('header').bottom - 1 &&
              rect('.intro small').bottom <= rect('#home').bottom &&
              rect('.outline').right <= innerWidth;
        }"""), width

    check_stages(page)
    check_classes(page)
    photos = page.locator("#game-shots .grid a")
    assert photos.count() >= 12
    photos.first.click()
    for link in photos.all():
        assert link.evaluate("""async a => {
            const img = document.querySelector('#viewer img');
            await img.decode();
            return img.src === a.href && img.naturalWidth >= 2000 &&
              document.querySelector('#full-view').href === a.href &&
              document.querySelector('#viewer strong').textContent.includes(a.dataset.place);
        }""")
        page.keyboard.press("ArrowRight")
    page.keyboard.press("Escape")

    sliders = page.locator(".split-view input")
    assert sliders.count() == 1
    for slider, labels in zip(sliders.all(), ["68% first pass, 32% later pass"]):
        slider.evaluate("""e => {
            e.value = 68;
            e.dispatchEvent(new Event('input'));
        }""")
        assert slider.get_attribute("aria-valuetext") == labels
        assert slider.evaluate("e => e.parentElement.style.getPropertyValue('--split')") == "68%"

    page.click("#sound")
    page.wait_for_selector('#sound[aria-pressed="true"]')
    page.locator("#game-shots a[data-track]").first.click()
    page.click("#listen")
    page.wait_for_function("!document.querySelector('#theme').paused && document.querySelector('header audio').paused")
    page.keyboard.press("Escape")
    page.wait_for_function("document.querySelector('#theme').paused && !document.querySelector('header audio').paused")
    page.click("#watch")
    page.wait_for_function("document.querySelector('header audio').paused")
    page.click("#trailer .close")
    page.wait_for_function("!document.querySelector('header audio').paused")
    page.click("#sound")
    for section in ("art-shots", "game-shots"):
        page.click(f'.filters [aria-controls="{section}"]')
        page.click(f"#{section} .grid a:first-child")
        page.keyboard.press("ArrowLeft")
        assert page.get_attribute("#viewer img", "src") == page.locator(f"#{section} .grid a:last-child").evaluate("a=>a.href")
        page.click("#viewer .close")
    page.set_viewport_size(dict(width=390, height=844))
    page.click(".menu")
    page.click('nav a[href="#gallery"]')
    assert not page.is_visible("nav")
    photos.nth(1).click()
    session = page.context.new_cdp_session(page)
    for event, points in [("touchStart", [dict(x=280, y=350)]),
                          ("touchMove", [dict(x=100, y=350)]), ("touchEnd", [])]:
        session.send("Input.dispatchTouchEvent", dict(type=event, touchPoints=points))
    page.wait_for_function("a => document.querySelector('#viewer img').src === a", arg=photos.nth(2).evaluate("a=>a.href"))
    page.click("#viewer .close")
    assert not errors, errors
    print("Verified homepage, gallery, music and navigation at eight viewport sizes.")


def check_stages(page):
    """Every place in a reel has its picture, and choosing it brings that picture to the screen."""
    for stage in page.locator(".stage").all():
        stage.scroll_into_view_if_needed()
        for link in stage.locator(".reel a").all():
            link.click()
            clip = link.get_attribute("data-clip")
            picture = stage.locator(f'.screen img[src="media/scenes/{clip}.webp"]')
            assert picture.evaluate("async e => { await e.decode(); return e.naturalWidth >= 1600; }"), clip
            assert link.get_attribute("aria-current") == "true"
            assert link.locator("img").evaluate("async e => { e.loading = 'eager'; await e.decode(); return e.naturalWidth === 480; }"), clip


def check_classes(page):
    buttons = page.locator("#sigils button")
    assert buttons.count() == 14
    for button in buttons.all():
        button.click()
        name = button.get_attribute("title")
        assert page.inner_text(".detail h2").lower() == name.lower()
        picture = page.locator(f'#classes .screen img[src="media/classes/{name.lower()}.webp"]')
        assert picture.evaluate("async e => { await e.decode(); return e.naturalWidth >= 1600; }"), name


def check_films(page):
    """With motion allowed, the film on screen runs and the button stops it."""
    page.wait_for_function("(v => v && v.currentTime > .2)(document.querySelector('#home video'))")
    page.click("#still")
    assert page.evaluate("document.querySelector('#home video').paused")


if __name__ == "__main__":
    directory = sys.argv[1] if len(sys.argv) > 1 else Path(__file__).parent
    with ThreadingHTTPServer(("127.0.0.1", 0), partial(Quiet, directory=directory)) as server:
        threading.Thread(target=server.serve_forever, daemon=True).start()
        with sync_playwright() as pw:
            browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
            exercise(browser.new_page(reduced_motion="reduce", has_touch=True), f"http://127.0.0.1:{server.server_port}/")
            if (Path(directory) / "video").is_dir():
                moving = browser.new_page()
                moving.goto(f"http://127.0.0.1:{server.server_port}/")
                check_films(moving)
            browser.close()
        server.shutdown()
