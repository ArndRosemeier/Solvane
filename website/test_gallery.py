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
    assert page.locator("#home .strip a").count() == 5
    assert page.evaluate("""async () => {
        const links = [...document.querySelectorAll('.strip a')];
        return (await Promise.all(links.map(async a => {
            const img = a.querySelector('img');
            await img.decode();
            const target = document.getElementById(a.dataset.city);
            return img.naturalWidth === 640 && target.dataset.place === a.textContent.trim();
        }))).every(Boolean);
    }""")
    for width, height in [(320, 620), (390, 844), (760, 390), (820, 1180),
                          (1024, 768), (1280, 720), (1440, 900), (1920, 1080)]:
        page.set_viewport_size(dict(width=width, height=height))
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth"), width
        assert page.evaluate("""() => {
            const rect = s => document.querySelector(s).getBoundingClientRect();
            return rect('.intro').top >= rect('header').bottom - 1 &&
              rect('.intro').bottom < rect('.strip').top &&
              rect('.outline').right <= innerWidth;
        }"""), width

    assert page.is_visible("#game-shots")
    assert page.locator("#game-shots .grid a").count() == 14
    page.click(".city-rule a")
    page.click("#view-valenport")
    for link in page.locator("#game-shots .grid a").all():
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
    assert sliders.count() == 2
    for slider, labels in zip(sliders.all(), ["68% day, 32% dusk", "68% first pass, 32% later pass"]):
        slider.evaluate("""e => {
            e.value = 68;
            e.dispatchEvent(new Event('input'));
        }""")
        assert slider.get_attribute("aria-valuetext") == labels
        assert slider.evaluate("e => e.parentElement.style.getPropertyValue('--split')") == "68%"

    page.click("#sound")
    page.wait_for_selector('#sound[aria-pressed="true"]')
    page.click('[data-city="view-khaz-durn"]')
    page.click("#listen")
    page.wait_for_function("!document.querySelector('#theme').paused && document.querySelector('header audio').paused")
    page.keyboard.press("ArrowLeft")
    assert not page.is_visible("#listen")
    page.wait_for_function("document.querySelector('#theme').paused && !document.querySelector('header audio').paused")
    page.keyboard.press("Escape")
    page.click('.filters [aria-controls="city-shots"]')
    page.click('#ironspine')
    page.click("#listen")
    page.wait_for_function("!document.querySelector('#theme').paused && document.querySelector('header audio').paused")
    for _ in range(page.locator("#city-shots .grid a").count()):
        page.wait_for_function("document.querySelector('#theme').readyState >= 2 && !document.querySelector('#theme').paused")
        page.evaluate("document.querySelector('#viewer img').decode()")
        page.keyboard.press("ArrowRight")
    assert "Ironspine" in page.inner_text("#viewer strong")
    page.keyboard.press("Escape")
    page.wait_for_function("document.querySelector('#theme').paused && !document.querySelector('header audio').paused")
    page.click("#sound")
    page.click('nav a[href="#gallery"]')
    for section in ("game-shots", "art-shots", "city-shots"):
        page.click(f'.filters [aria-controls="{section}"]')
        page.click(f"#{section} .grid a:first-child")
        assert page.is_visible("#listen") == (section == "city-shots")
        page.keyboard.press("ArrowLeft")
        assert page.get_attribute("#viewer img", "src") == page.locator(f"#{section} .grid a:last-child").evaluate("a=>a.href")
        page.click("#viewer .close")
    page.click('nav a[href="#home"]')
    page.click(".slides .next")
    page.wait_for_selector('.slides [data-art="veridia"][aria-pressed=true]')
    page.set_viewport_size(dict(width=390, height=844))
    page.click(".menu")
    page.click('nav a[href="#gallery"]')
    assert not page.is_visible("nav")
    page.click('.filters [aria-controls="game-shots"]')
    page.click('#view-brambleford')
    session = page.context.new_cdp_session(page)
    for event, points in [("touchStart", [dict(x=280, y=350)]),
                          ("touchMove", [dict(x=100, y=350)]), ("touchEnd", [])]:
        session.send("Input.dispatchTouchEvent", dict(type=event, touchPoints=points))
    page.wait_for_selector('#viewer strong:text("Duskhollow Fen")')
    page.click("#viewer .close")
    page.click('.filters [aria-controls="city-shots"]')
    page.click("#city-shots a:first-child")
    page.click("#viewer .next")
    assert "Vael-Root" in page.inner_text("#viewer strong")
    page.click("#viewer .close")
    page.set_viewport_size(dict(width=760, height=390))
    page.click('[data-city="view-sylvaris"]')
    assert "Sylvaris" in page.inner_text("#viewer strong")
    assert page.locator("#listen").bounding_box()["y"] < 345
    page.click("#viewer .close")
    check_flight(page)
    assert not errors, errors
    print("Verified homepage, gallery, music and navigation at eight viewport sizes.")


def check_flight(page):
    assert not page.evaluate("""performance.getEntriesByType("resource")
        .some(entry => entry.name.endsWith("/griffin.webp"))""")
    page.evaluate("""() => {
        const sky = document.querySelector('#sky').getContext('2d');
        const draw = sky.drawImage.bind(sky);
        window.framesSeen = new Set();
        sky.drawImage = (image, ...args) => {
            if (image.src.endsWith('/griffin.webp')) framesSeen.add(args.slice(0,2).join());
            draw(image, ...args);
        };
        window.scrollTo(0,0);
    }""")
    page.click('[data-art="crown"]')
    page.emulate_media(reduced_motion="no-preference")
    page.wait_for_function("framesSeen.size >= 3")
    page.emulate_media(reduced_motion="reduce")
    page.wait_for_timeout(100)
    count = page.evaluate("framesSeen.size")
    page.wait_for_timeout(200)
    assert page.evaluate("framesSeen.size") == count


if __name__ == "__main__":
    directory = sys.argv[1] if len(sys.argv) > 1 else Path(__file__).parent
    with ThreadingHTTPServer(("127.0.0.1", 0), partial(Quiet, directory=directory)) as server:
        threading.Thread(target=server.serve_forever, daemon=True).start()
        with sync_playwright() as pw:
            browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
            exercise(browser.new_page(reduced_motion="reduce", has_touch=True), f"http://127.0.0.1:{server.server_port}/")
            browser.close()
        server.shutdown()
