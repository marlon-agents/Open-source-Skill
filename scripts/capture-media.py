#!/usr/bin/env python3
"""
OpenSkill Store — Publication-Grade Media Capture & Video Pipeline

Generates:
  1. docs/screenshots/01-landing-hero.png              (1440x900)
  2. docs/screenshots/02-landing-security-desktop.png  (1440x900)
  3. docs/screenshots/03-store-top150.png              (1440x900)
  4. docs/screenshots/04-skill-detail-security.png     (1440x900)
  5. docs/screenshots/05-methodology-gates.png         (1440x900)
  6. docs/screenshots/06-mobile-responsive.png         (390x844)
  7. docs/media/social-preview.png                     (1280x640)
  8. docs/media/demo-cover.png                         (1440x900)
  9. docs/media/openskill-store-showcase.mp4           (1440x900, 30fps, H.264)
 10. docs/media/demo.gif                               (960px wide, 12fps, <6MB)

Usage:
  python scripts/capture-media.py
"""

from __future__ import annotations

import base64
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
import urllib.request
from pathlib import Path
from typing import Any

from playwright.sync_api import Browser, BrowserContext, Page, sync_playwright

ROOT = Path(__file__).resolve().parent.parent
DIST_DIR = ROOT / "dist"
SCREENSHOTS_DIR = ROOT / "docs" / "screenshots"
MEDIA_DIR = ROOT / "docs" / "media"
PORT = 4175
BASE_URL = f"http://127.0.0.1:{PORT}"


def log(msg: str) -> None:
    print(f"[media] {msg}", flush=True)


def run_cmd(cmd: list[str], check: bool = True, capture: bool = False) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        cmd,
        cwd=str(ROOT),
        check=check,
        text=True,
        stdout=subprocess.PIPE if capture else subprocess.DEVNULL,
        stderr=subprocess.PIPE if capture else subprocess.DEVNULL,
    )


def start_preview_server() -> subprocess.Popen[Any]:
    """Start local vite preview server on PORT, with fallback to Python http.server."""
    if not DIST_DIR.exists():
        raise FileNotFoundError(f"Build directory not found: {DIST_DIR}")

    vite_bin = ROOT / "node_modules" / ".bin" / ("vite.cmd" if os.name == "nt" else "vite")
    if vite_bin.exists():
        cmd = [str(vite_bin), "preview", "--port", str(PORT), "--strictPort", "--host", "127.0.0.1"]
    else:
        npx_cmd = shutil.which("npx.cmd") or shutil.which("npx")
        if npx_cmd:
            cmd = [npx_cmd, "vite", "preview", "--port", str(PORT), "--strictPort", "--host", "127.0.0.1"]
        else:
            cmd = [sys.executable, "-m", "http.server", str(PORT), "--bind", "127.0.0.1", "--directory", str(DIST_DIR)]

    log(f"Starting preview server: {' '.join(cmd)}")
    proc = subprocess.Popen(
        cmd,
        cwd=str(ROOT),
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        creationflags=subprocess.CREATE_NEW_PROCESS_GROUP if os.name == "nt" else 0,
    )

    deadline = time.time() + 25.0
    while time.time() < deadline:
        if proc.poll() is not None:
            # Fallback to python http.server if vite preview exited early
            log("vite preview exited early; falling back to python http.server")
            proc = subprocess.Popen(
                [sys.executable, "-m", "http.server", str(PORT), "--bind", "127.0.0.1", "--directory", str(DIST_DIR)],
                cwd=str(ROOT),
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                creationflags=subprocess.CREATE_NEW_PROCESS_GROUP if os.name == "nt" else 0,
            )
            time.sleep(1.0)
        try:
            with urllib.request.urlopen(f"{BASE_URL}/", timeout=2.0) as resp:
                if resp.status == 200:
                    log(f"Preview server ready at {BASE_URL}")
                    return proc
        except Exception:
            time.sleep(0.4)

    stop_preview_server(proc)
    raise RuntimeError(f"Preview server failed to respond at {BASE_URL} within 25s")


def stop_preview_server(proc: subprocess.Popen[Any] | None) -> None:
    if proc is None:
        return
    try:
        if os.name == "nt":
            subprocess.run(
                ["taskkill", "/F", "/T", "/PID", str(proc.pid)],
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
                check=False,
            )
        else:
            proc.terminate()
            proc.wait(timeout=5)
    except Exception:
        try:
            proc.kill()
        except Exception:
            pass


def wait_for_images(page: Page, timeout_ms: int = 4000) -> None:
    """Wait briefly for visible images to settle without failing on external avatars."""
    try:
        page.evaluate(
            """(timeoutMs) => new Promise((resolve) => {
                const imgs = Array.from(document.querySelectorAll('img')).filter(i => i.offsetParent !== null);
                if (!imgs.length) return resolve();
                let pending = imgs.length;
                const done = () => { if (--pending <= 0) resolve(); };
                const timer = setTimeout(resolve, timeoutMs);
                imgs.forEach(img => {
                    if (img.complete) return done();
                    img.addEventListener('load', done, { once: true });
                    img.addEventListener('error', done, { once: true });
                });
            })""",
            timeout_ms,
        )
    except Exception:
        pass


def wait_for_landing_ready(page: Page) -> None:
    page.wait_for_load_state("networkidle", timeout=15000)
    page.wait_for_function(
        """() => {
            const text = document.body.innerText || '';
            return text.length > 200 && !text.includes('Loading WASM');
        }""",
        timeout=15000,
    )
    time.sleep(0.9)
    wait_for_images(page)


def wait_for_store_ready(page: Page) -> None:
    page.wait_for_load_state("networkidle", timeout=15000)
    page.wait_for_function(
        """() => {
            const cards = document.querySelectorAll('.skill-card, .card, [data-skill], [data-repo], article');
            return cards.length >= 6;
        }""",
        timeout=15000,
    )
    time.sleep(0.9)
    wait_for_images(page)


def scroll_to_section(page: Page, keywords: list[str], fallback_ratio: float = 0.55) -> None:
    """Scroll cleanly to a section matching any keyword in id/class/heading text."""
    page.evaluate(
        """({ keywords, fallbackRatio }) => {
            const lower = keywords.map(k => k.toLowerCase());
            const candidates = Array.from(document.querySelectorAll('section, [id], h2, h3'));
            for (const el of candidates) {
                const id = (el.id || '').toLowerCase();
                const txt = (el.textContent || '').trim().toLowerCase();
                if (lower.some(k => id.includes(k) || (txt.length < 140 && txt.includes(k)))) {
                    const rect = el.getBoundingClientRect();
                    const y = Math.max(0, window.scrollY + rect.top - 72);
                    window.scrollTo({ top: y, behavior: 'instant' });
                    return;
                }
            }
            const maxY = Math.max(0, document.documentElement.scrollHeight - window.innerHeight);
            window.scrollTo({ top: Math.round(maxY * fallbackRatio), behavior: 'instant' });
        }""",
        {"keywords": keywords, "fallbackRatio": fallback_ratio},
    )
    time.sleep(0.5)


def smooth_scroll_to(page: Page, target_y: int, duration_ms: int = 1600) -> None:
    """Smooth eased scroll using requestAnimationFrame for silky video capture."""
    page.evaluate(
        """({ targetY, durationMs }) => new Promise((resolve) => {
            const startY = window.scrollY;
            const delta = targetY - startY;
            const start = performance.now();
            const ease = (t) => t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2;
            function step(now) {
                const p = Math.min(1, (now - start) / durationMs);
                window.scrollTo(0, startY + delta * ease(p));
                if (p < 1) requestAnimationFrame(step);
                else resolve();
            }
            requestAnimationFrame(step);
        })""",
        {"targetY": target_y, "durationMs": duration_ms},
    )


def open_first_skill_modal(page: Page) -> bool:
    """Click the top-ranked skill card to open the Skill Detail Modal."""
    selectors = [
        ".skill-card",
        "[data-skill]",
        "[data-repo]",
        ".card",
        "article",
    ]
    for sel in selectors:
        loc = page.locator(sel)
        if loc.count() > 0:
            try:
                loc.first.click(timeout=3000)
                time.sleep(0.7)
                return True
            except Exception:
                continue
    return False


def close_open_modal(page: Page) -> None:
    """Close any open modal cleanly via close button or Escape."""
    for sel in [
        "button[aria-label*='Close' i]",
        ".modal-close",
        ".close-btn",
        "[data-close-modal]",
        "dialog button",
    ]:
        loc = page.locator(sel)
        if loc.count() > 0 and loc.first.is_visible():
            try:
                loc.first.click(timeout=2000)
                time.sleep(0.4)
                return
            except Exception:
                pass
    page.keyboard.press("Escape")
    time.sleep(0.4)


def open_methodology_modal(page: Page) -> bool:
    """Open the Methodology / Scoring & Security Gates modal."""
    clicked = page.evaluate(
        """() => {
            const els = Array.from(document.querySelectorAll('button, a'));
            const match = els.find(el => {
                const t = (el.textContent || '').toLowerCase();
                const id = (el.id || '').toLowerCase();
                return id.includes('method') || t.includes('methodology') || t.includes('scoring') || t.includes('security gates') || t.includes('how it works');
            });
            if (match) { match.click(); return true; }
            return false;
        }"""
    )
    if clicked:
        time.sleep(0.7)
    return bool(clicked)


def click_verified_filter(page: Page) -> bool:
    """Click the VERIFIED (85+) security filter chip/button or select option."""
    clicked = page.evaluate(
        """() => {
            const buttons = Array.from(document.querySelectorAll('button, [role="button"], .chip, .filter-pill'));
            const btn = buttons.find(el => {
                const t = (el.textContent || '').toLowerCase();
                return t.includes('verified') && !t.includes('unverified');
            });
            if (btn) { btn.click(); return true; }
            const selects = Array.from(document.querySelectorAll('select'));
            for (const s of selects) {
                const opt = Array.from(s.options).find(o => o.value.toLowerCase().includes('verified') || o.text.toLowerCase().includes('verified'));
                if (opt) {
                    s.value = opt.value;
                    s.dispatchEvent(new Event('change', { bubbles: true }));
                    return true;
                }
            }
            return false;
        }"""
    )
    if clicked:
        time.sleep(0.6)
    return bool(clicked)


def reset_security_filter(page: Page) -> None:
    page.evaluate(
        """() => {
            const buttons = Array.from(document.querySelectorAll('button, [role="button"], .chip, .filter-pill'));
            const btn = buttons.find(el => {
                const t = (el.textContent || '').trim().toLowerCase();
                return t === 'all' || t === 'all tiers' || t === 'all security';
            });
            if (btn) { btn.click(); return; }
            const selects = Array.from(document.querySelectorAll('select'));
            for (const s of selects) {
                if (s.options.length && (s.value.toLowerCase().includes('verified') || s.value.toLowerCase().includes('audited'))) {
                    s.selectedIndex = 0;
                    s.dispatchEvent(new Event('change', { bubbles: true }));
                }
            }
        }"""
    )
    time.sleep(0.4)


def load_catalog_stats() -> dict[str, Any]:
    seed_path = DIST_DIR / "data" / "catalog-seed.json"
    if not seed_path.exists():
        seed_path = ROOT / "data" / "catalog-seed.json"
    stats = {
        "total": 150,
        "verified": 0,
        "audited": 0,
        "total_stars": 0,
        "categories": 8,
    }
    if not seed_path.exists():
        return stats
    try:
        data = json.loads(seed_path.read_text(encoding="utf-8"))
        items = data.get("skills") or data.get("items") or []
        stats["total"] = len(items)
        summary = data.get("security_summary") or {}
        if summary.get("verified_count"):
            stats["verified"] = int(summary["verified_count"])
        if summary.get("audited_count"):
            stats["audited"] = int(summary["audited_count"])
        cats = set()
        for it in items:
            if not summary.get("verified_count"):
                tier = str(it.get("security_tier") or (it.get("security") or {}).get("tier") or "").upper()
                score = it.get("security_score") or (it.get("security") or {}).get("score") or 0
                if tier == "VERIFIED" or score >= 85:
                    stats["verified"] += 1
                elif tier == "AUDITED" or score >= 70:
                    stats["audited"] += 1
            stars = it.get("stars") if "stars" in it else (it.get("metrics") or {}).get("stars", 0)
            stats["total_stars"] += int(stars or 0)
            if it.get("category"):
                cats.add(it["category"])
        if cats:
            stats["categories"] = len(cats)
    except Exception as exc:
        log(f"Warning: could not parse catalog-seed.json stats: {exc}")
    return stats


def fmt_compact(n: int) -> str:
    if n >= 1_000_000:
        return f"{n / 1_000_000:.1f}M+"
    if n >= 1_000:
        return f"{n / 1_000:.0f}k+"
    return str(n)


def load_logo_svg() -> str:
    for rel in [
        ROOT / "web" / "assets" / "icons" / "openskill-mark.svg",
        DIST_DIR / "assets" / "icons" / "openskill-mark.svg",
    ]:
        if rel.exists():
            return rel.read_text(encoding="utf-8")
    return '<svg viewBox="0 0 64 64" width="64" height="64"><rect width="64" height="64" rx="14" fill="#a3e635"/></svg>'


def img_to_data_uri(path: Path) -> str:
    b64 = base64.b64encode(path.read_bytes()).decode("ascii")
    return f"data:image/png;base64,{b64}"


def capture_screenshots(browser: Browser) -> None:
    SCREENSHOTS_DIR.mkdir(parents=True, exist_ok=True)
    log("Capturing 6 high-resolution screenshots...")

    # Desktop 1440x900 context
    ctx = browser.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1)
    page = ctx.new_page()

    # 01 - Landing Hero
    page.goto(f"{BASE_URL}/", wait_until="domcontentloaded")
    wait_for_landing_ready(page)
    page.evaluate("window.scrollTo(0, 0)")
    time.sleep(0.3)
    p1 = SCREENSHOTS_DIR / "01-landing-hero.png"
    page.screenshot(path=str(p1))
    log(f"Saved {p1.relative_to(ROOT)}")

    # 02 - Landing Security Gates + Desktop Showcase
    scroll_to_section(page, ["security", "desktop", "6 gates", "native desktop", "audit"], fallback_ratio=0.58)
    p2 = SCREENSHOTS_DIR / "02-landing-security-desktop.png"
    page.screenshot(path=str(p2))
    log(f"Saved {p2.relative_to(ROOT)}")

    # 03 - Storefront Top 150
    page.goto(f"{BASE_URL}/store.html", wait_until="domcontentloaded")
    wait_for_store_ready(page)
    page.evaluate("window.scrollTo(0, 0)")
    time.sleep(0.3)
    p3 = SCREENSHOTS_DIR / "03-store-top150.png"
    page.screenshot(path=str(p3))
    log(f"Saved {p3.relative_to(ROOT)}")

    # 04 - Skill Detail Modal with 5-Factor Score & Security Audit Checklist
    if open_first_skill_modal(page):
        time.sleep(0.4)
        p4 = SCREENSHOTS_DIR / "04-skill-detail-security.png"
        page.screenshot(path=str(p4))
        log(f"Saved {p4.relative_to(ROOT)}")
        close_open_modal(page)
    else:
        log("Warning: could not open skill detail modal; capturing fallback view")
        page.screenshot(path=str(SCREENSHOTS_DIR / "04-skill-detail-security.png"))

    # 05 - Methodology Modal with 5 weights & 6 Security Gates
    if open_methodology_modal(page):
        time.sleep(0.4)
        p5 = SCREENSHOTS_DIR / "05-methodology-gates.png"
        page.screenshot(path=str(p5))
        log(f"Saved {p5.relative_to(ROOT)}")
        close_open_modal(page)
    else:
        log("Warning: could not open methodology modal; capturing fallback view")
        page.screenshot(path=str(SCREENSHOTS_DIR / "05-methodology-gates.png"))

    ctx.close()

    # 06 - Mobile Responsive Storefront (390x844)
    m_ctx = browser.new_context(
        viewport={"width": 390, "height": 844},
        device_scale_factor=1,
        is_mobile=True,
        has_touch=True,
    )
    m_page = m_ctx.new_page()
    m_page.goto(f"{BASE_URL}/store.html", wait_until="domcontentloaded")
    wait_for_store_ready(m_page)
    m_page.evaluate("window.scrollTo(0, 0)")
    time.sleep(0.3)
    p6 = SCREENSHOTS_DIR / "06-mobile-responsive.png"
    m_page.screenshot(path=str(p6))
    log(f"Saved {p6.relative_to(ROOT)}")
    m_ctx.close()


def render_branded_card(browser: Browser, html: str, width: int, height: int, out_path: Path) -> None:
    ctx = browser.new_context(viewport={"width": width, "height": height}, device_scale_factor=1)
    page = ctx.new_page()
    page.set_content(html, wait_until="load")
    time.sleep(0.25)
    page.screenshot(path=str(out_path))
    ctx.close()


def generate_social_preview_and_cover(browser: Browser, stats: dict[str, Any]) -> None:
    MEDIA_DIR.mkdir(parents=True, exist_ok=True)
    logo_svg = load_logo_svg()
    store_uri = img_to_data_uri(SCREENSHOTS_DIR / "03-store-top150.png")
    hero_uri = img_to_data_uri(SCREENSHOTS_DIR / "01-landing-hero.png")

    total_str = str(stats["total"])
    stars_str = fmt_compact(stats["total_stars"]) if stats["total_stars"] > 0 else "250k+"
    verified_str = f"{stats['verified']} Verified" if stats["verified"] > 0 else "6 Security Gates"

    # 1. Social Preview (1280x640)
    social_html = f"""<!doctype html>
<html><head><meta charset="utf-8"><style>
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    width: 1280px; height: 640px; overflow: hidden;
    background: radial-gradient(circle at 18% 20%, rgba(163,230,53,0.16), transparent 46%),
                radial-gradient(circle at 86% 82%, rgba(56,189,248,0.12), transparent 45%),
                linear-gradient(135deg, #070a08 0%, #0d130f 52%, #090d0b 100%);
    color: #f3f7f4;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Inter, Roboto, sans-serif;
    display: flex; align-items: center; padding: 48px 56px; gap: 44px;
    position: relative;
  }}
  .grid-bg {{
    position: absolute; inset: 0; opacity: 0.14;
    background-image: linear-gradient(rgba(163,230,53,0.16) 1px, transparent 1px),
                      linear-gradient(90deg, rgba(163,230,53,0.16) 1px, transparent 1px);
    background-size: 40px 40px;
    mask-image: radial-gradient(circle at 40% 50%, black 30%, transparent 85%);
  }}
  .left {{
    flex: 1.05; z-index: 2; display: flex; flex-direction: column; gap: 20px;
  }}
  .brand {{ display: flex; align-items: center; gap: 16px; }}
  .logo-box {{
    width: 64px; height: 64px; border-radius: 16px;
    background: rgba(163,230,53,0.10); border: 1px solid rgba(163,230,53,0.35);
    display: flex; align-items: center; justify-content: center; padding: 8px;
    box-shadow: 0 0 32px rgba(163,230,53,0.18);
  }}
  .logo-box svg {{ width: 48px; height: 48px; }}
  .eyebrow {{
    font-size: 13px; font-weight: 700; letter-spacing: 0.14em; text-transform: uppercase;
    color: #a3e635;
  }}
  h1 {{
    font-size: 54px; font-weight: 800; line-height: 1.04; letter-spacing: -0.03em;
    color: #ffffff;
  }}
  h1 span {{ color: #a3e635; }}
  .sub {{
    font-size: 19px; line-height: 1.45; color: #a7b5ab; max-width: 540px;
  }}
  .pills {{ display: flex; flex-wrap: wrap; gap: 10px; margin-top: 4px; }}
  .pill {{
    padding: 8px 14px; border-radius: 999px; font-size: 13px; font-weight: 600;
    background: rgba(255,255,255,0.05); border: 1px solid rgba(255,255,255,0.12);
    color: #e4ede7;
  }}
  .pill.accent {{
    background: rgba(163,230,53,0.14); border-color: rgba(163,230,53,0.45); color: #bef264;
  }}
  .metrics {{
    display: flex; gap: 28px; margin-top: 8px; padding-top: 18px;
    border-top: 1px solid rgba(255,255,255,0.09);
  }}
  .m-val {{ font-size: 26px; font-weight: 800; color: #ffffff; }}
  .m-lbl {{ font-size: 12px; color: #8c9c92; text-transform: uppercase; letter-spacing: 0.08em; margin-top: 2px; }}
  .right {{
    flex: 0.95; z-index: 2; display: flex; align-items: center; justify-content: center;
  }}
  .frame {{
    width: 540px; border-radius: 18px; overflow: hidden;
    border: 1px solid rgba(163,230,53,0.32);
    box-shadow: 0 28px 80px rgba(0,0,0,0.75), 0 0 40px rgba(163,230,53,0.12);
    background: #0d120e; transform: perspective(1100px) rotateY(-6deg) rotateX(2deg);
  }}
  .chrome {{
    height: 30px; background: #141b16; display: flex; align-items: center; padding: 0 12px; gap: 7px;
    border-bottom: 1px solid rgba(255,255,255,0.08);
  }}
  .dot {{ width: 9px; height: 9px; border-radius: 50%; }}
  .d1 {{ background: #ef4444; }} .d2 {{ background: #f59e0b; }} .d3 {{ background: #22c55e; }}
  .url {{
    margin-left: 10px; font-size: 11px; color: #8ea093; font-family: ui-monospace, monospace;
  }}
  .frame img {{ width: 100%; display: block; }}
</style></head>
<body>
  <div class="grid-bg"></div>
  <div class="left">
    <div class="brand">
      <div class="logo-box">{logo_svg}</div>
      <div>
        <div class="eyebrow">100% Rust · WebAssembly + Tauri 2.0</div>
        <div style="font-size:15px;color:#9fb0a4;margin-top:3px;">Open-Source AI Agent Skills Registry</div>
      </div>
    </div>
    <h1>OpenSkill <span>Store</span></h1>
    <div class="sub">
      Discover, audit, and install the Top {total_str} open-source AI Agent Skills with 5-factor scoring and 6 automated security gates.
    </div>
    <div class="pills">
      <div class="pill accent">Top {total_str} AI Skills</div>
      <div class="pill">Security Audited</div>
      <div class="pill">100% Rust WASM</div>
      <div class="pill">Web + Desktop</div>
    </div>
    <div class="metrics">
      <div><div class="m-val">{total_str}</div><div class="m-lbl">Ranked Skills</div></div>
      <div><div class="m-val">{stars_str}</div><div class="m-lbl">GitHub Stars</div></div>
      <div><div class="m-val">{verified_str}</div><div class="m-lbl">Security Audit</div></div>
    </div>
  </div>
  <div class="right">
    <div class="frame">
      <div class="chrome">
        <span class="dot d1"></span><span class="dot d2"></span><span class="dot d3"></span>
        <span class="url">openskill-store · /store.html</span>
      </div>
      <img src="{store_uri}" alt="OpenSkill Store" />
    </div>
  </div>
</body></html>"""

    social_path = MEDIA_DIR / "social-preview.png"
    render_branded_card(browser, social_html, 1280, 640, social_path)
    log(f"Saved {social_path.relative_to(ROOT)} (1280x640)")

    # 2. Demo Video Cover (1440x900)
    cover_html = f"""<!doctype html>
<html><head><meta charset="utf-8"><style>
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    width: 1440px; height: 900px; overflow: hidden; position: relative;
    background: #080b09;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Inter, Roboto, sans-serif;
  }}
  .bg {{
    position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover;
    filter: brightness(0.62) saturate(1.08);
  }}
  .vignette {{
    position: absolute; inset: 0;
    background: radial-gradient(circle at center, rgba(8,11,9,0.22) 0%, rgba(8,11,9,0.82) 100%);
  }}
  .center {{
    position: relative; z-index: 2; width: 100%; height: 100%;
    display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 24px;
  }}
  .play-btn {{
    width: 112px; height: 112px; border-radius: 50%;
    background: rgba(163,230,53,0.95);
    box-shadow: 0 0 0 14px rgba(163,230,53,0.22), 0 20px 60px rgba(0,0,0,0.65);
    display: flex; align-items: center; justify-content: center;
  }}
  .tri {{
    width: 0; height: 0; margin-left: 8px;
    border-top: 24px solid transparent;
    border-bottom: 24px solid transparent;
    border-left: 40px solid #090d0b;
  }}
  .badge {{
    padding: 10px 22px; border-radius: 999px;
    background: rgba(10,14,11,0.82); border: 1px solid rgba(163,230,53,0.45);
    color: #d9f99d; font-size: 16px; font-weight: 700; letter-spacing: 0.04em;
    backdrop-filter: blur(8px);
  }}
  .title {{
    font-size: 46px; font-weight: 800; color: #ffffff; letter-spacing: -0.02em;
    text-shadow: 0 8px 32px rgba(0,0,0,0.75);
  }}
</style></head>
<body>
  <img class="bg" src="{hero_uri}" />
  <div class="vignette"></div>
  <div class="center">
    <div class="play-btn"><div class="tri"></div></div>
    <div class="title">OpenSkill Store — Product Showcase</div>
    <div class="badge">100% Rust WebAssembly + Tauri Desktop · Top {total_str} Security-Audited AI Skills</div>
  </div>
</body></html>"""

    cover_path = MEDIA_DIR / "demo-cover.png"
    render_branded_card(browser, cover_html, 1440, 900, cover_path)
    log(f"Saved {cover_path.relative_to(ROOT)} (1440x900)")


def generate_title_cards(browser: Browser, tmp_dir: Path, stats: dict[str, Any]) -> tuple[Path, Path]:
    logo_svg = load_logo_svg()
    total_str = str(stats["total"])

    intro_html = f"""<!doctype html>
<html><head><meta charset="utf-8"><style>
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    width: 1440px; height: 900px; overflow: hidden;
    background: radial-gradient(circle at 50% 42%, rgba(163,230,53,0.16), transparent 55%),
                linear-gradient(160deg, #070a08 0%, #0d1410 55%, #080c0a 100%);
    color: #ffffff;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Inter, Roboto, sans-serif;
    display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 26px;
  }}
  .logo {{
    width: 108px; height: 108px; border-radius: 26px;
    background: rgba(163,230,53,0.12); border: 1px solid rgba(163,230,53,0.42);
    display: flex; align-items: center; justify-content: center; padding: 16px;
    box-shadow: 0 0 60px rgba(163,230,53,0.22);
  }}
  .logo svg {{ width: 76px; height: 76px; }}
  .eyebrow {{
    font-size: 16px; font-weight: 700; letter-spacing: 0.2em; text-transform: uppercase; color: #a3e635;
  }}
  h1 {{ font-size: 74px; font-weight: 800; letter-spacing: -0.03em; }}
  h1 span {{ color: #a3e635; }}
  .sub {{ font-size: 24px; color: #a8b7ad; font-weight: 500; }}
  .chips {{ display: flex; gap: 14px; margin-top: 8px; }}
  .chip {{
    padding: 10px 20px; border-radius: 999px; font-size: 16px; font-weight: 600;
    background: rgba(255,255,255,0.06); border: 1px solid rgba(255,255,255,0.14); color: #e2ece5;
  }}
</style></head>
<body>
  <div class="logo">{logo_svg}</div>
  <div class="eyebrow">100% Rust · WebAssembly + Tauri 2.0</div>
  <h1>OpenSkill <span>Store</span></h1>
  <div class="sub">100% Rust AI Skills Store — Top {total_str} Security-Audited Open-Source Skills</div>
  <div class="chips">
    <div class="chip">5-Factor Scoring</div>
    <div class="chip">6 Security Gates</div>
    <div class="chip">Web WASM + Native Desktop</div>
  </div>
</body></html>"""

    outro_html = f"""<!doctype html>
<html><head><meta charset="utf-8"><style>
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    width: 1440px; height: 900px; overflow: hidden;
    background: radial-gradient(circle at 50% 45%, rgba(163,230,53,0.16), transparent 55%),
                linear-gradient(160deg, #070a08 0%, #0d1410 55%, #080c0a 100%);
    color: #ffffff;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Inter, Roboto, sans-serif;
    display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 24px;
  }}
  .logo {{
    width: 92px; height: 92px; border-radius: 22px;
    background: rgba(163,230,53,0.12); border: 1px solid rgba(163,230,53,0.42);
    display: flex; align-items: center; justify-content: center; padding: 14px;
  }}
  .logo svg {{ width: 64px; height: 64px; }}
  h1 {{ font-size: 62px; font-weight: 800; letter-spacing: -0.03em; }}
  h1 span {{ color: #a3e635; }}
  .url {{
    padding: 14px 28px; border-radius: 14px; font-family: ui-monospace, SFMono-Regular, monospace;
    font-size: 22px; color: #bef264;
    background: rgba(163,230,53,0.10); border: 1px solid rgba(163,230,53,0.38);
  }}
  .chips {{ display: flex; gap: 14px; margin-top: 6px; }}
  .chip {{
    padding: 10px 20px; border-radius: 999px; font-size: 16px; font-weight: 600;
    background: rgba(255,255,255,0.06); border: 1px solid rgba(255,255,255,0.14); color: #dce7e0;
  }}
</style></head>
<body>
  <div class="logo">{logo_svg}</div>
  <h1>Explore OpenSkill <span>Store</span></h1>
  <div class="url">github.com/marlonferreira1800-hue/Open-source-Skill</div>
  <div class="chips">
    <div class="chip">Web App (Rust WASM)</div>
    <div class="chip">Desktop App (Tauri 2.0)</div>
    <div class="chip">MIT Open Source</div>
  </div>
</body></html>"""

    intro_png = tmp_dir / "intro.png"
    outro_png = tmp_dir / "outro.png"
    render_branded_card(browser, intro_html, 1440, 900, intro_png)
    render_branded_card(browser, outro_html, 1440, 900, outro_png)
    return intro_png, outro_png


def record_walkthrough_scenes(browser: Browser, tmp_dir: Path) -> list[Path]:
    """Record live browser walkthrough scenes at 1440x900 via Playwright."""
    scenes: list[Path] = []

    # Scene 1: Landing Page Hero -> Smooth Scroll through Top 6, Security Gates & Desktop Showcase
    log("Recording Scene 1: Landing Page walkthrough...")
    s1_dir = tmp_dir / "scene1"
    s1_dir.mkdir(parents=True, exist_ok=True)
    ctx1 = browser.new_context(
        viewport={"width": 1440, "height": 900},
        record_video_dir=str(s1_dir),
        record_video_size={"width": 1440, "height": 900},
    )
    p1 = ctx1.new_page()
    p1.goto(f"{BASE_URL}/", wait_until="domcontentloaded")
    wait_for_landing_ready(p1)
    time.sleep(1.3)
    max_y = int(p1.evaluate("Math.max(0, document.documentElement.scrollHeight - window.innerHeight)"))
    smooth_scroll_to(p1, int(max_y * 0.42), duration_ms=1700)
    time.sleep(0.8)
    smooth_scroll_to(p1, int(max_y * 0.85), duration_ms=1700)
    time.sleep(1.0)
    v1 = p1.video.path()
    ctx1.close()
    scenes.append(Path(v1))

    # Scene 2: Top 150 Storefront -> VERIFIED filter -> Live Search
    log("Recording Scene 2: Storefront filters & live search...")
    s2_dir = tmp_dir / "scene2"
    s2_dir.mkdir(parents=True, exist_ok=True)
    ctx2 = browser.new_context(
        viewport={"width": 1440, "height": 900},
        record_video_dir=str(s2_dir),
        record_video_size={"width": 1440, "height": 900},
    )
    p2 = ctx2.new_page()
    p2.goto(f"{BASE_URL}/store.html", wait_until="domcontentloaded")
    wait_for_store_ready(p2)
    time.sleep(1.2)
    click_verified_filter(p2)
    time.sleep(1.3)
    smooth_scroll_to(p2, 420, duration_ms=1100)
    time.sleep(0.8)
    smooth_scroll_to(p2, 0, duration_ms=800)
    reset_security_filter(p2)
    # Type live search
    search_input = p2.locator("input[type='search'], input[placeholder*='Search' i], #search-input, .search-input").first
    if search_input.count() > 0:
        try:
            search_input.click(timeout=2000)
            search_input.type("claude", delay=95)
            time.sleep(1.5)
        except Exception:
            time.sleep(1.0)
    else:
        time.sleep(1.0)
    v2 = p2.video.path()
    ctx2.close()
    scenes.append(Path(v2))

    # Scene 3: Skill Detail Modal (5-Factor Score + Security Checklist) -> Methodology 6 Gates
    log("Recording Scene 3: Skill Detail & Methodology modals...")
    s3_dir = tmp_dir / "scene3"
    s3_dir.mkdir(parents=True, exist_ok=True)
    ctx3 = browser.new_context(
        viewport={"width": 1440, "height": 900},
        record_video_dir=str(s3_dir),
        record_video_size={"width": 1440, "height": 900},
    )
    p3 = ctx3.new_page()
    p3.goto(f"{BASE_URL}/store.html", wait_until="domcontentloaded")
    wait_for_store_ready(p3)
    time.sleep(0.8)
    open_first_skill_modal(p3)
    time.sleep(1.4)
    # Smoothly scroll modal body if scrollable
    p3.evaluate(
        """() => new Promise((resolve) => {
            const box = document.querySelector('.modal-body, .modal-content, dialog, [role="dialog"]');
            if (!box || box.scrollHeight <= box.clientHeight + 20) return resolve();
            const target = Math.min(340, box.scrollHeight - box.clientHeight);
            const start = performance.now();
            function step(now) {
                const p = Math.min(1, (now - start) / 1400);
                box.scrollTop = target * p;
                if (p < 1) requestAnimationFrame(step);
                else resolve();
            }
            requestAnimationFrame(step);
        })"""
    )
    time.sleep(1.4)
    close_open_modal(p3)
    time.sleep(0.5)
    open_methodology_modal(p3)
    time.sleep(2.4)
    v3 = p3.video.path()
    ctx3.close()
    scenes.append(Path(v3))

    return scenes


def probe_duration(path: Path) -> float:
    res = run_cmd(
        [
            "ffprobe",
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
            str(path),
        ],
        capture=True,
    )
    return float(res.stdout.strip())


def compose_video_and_gif(intro_png: Path, outro_png: Path, raw_scenes: list[Path], tmp_dir: Path) -> None:
    """Normalize scenes, stitch with smooth xfade transitions, and export MP4 + GIF."""
    log("Normalizing clips and composing showcase MP4 with xfade transitions...")

    intro_mp4 = tmp_dir / "00_intro.mp4"
    outro_mp4 = tmp_dir / "99_outro.mp4"

    # Convert intro/outro PNGs to 2.5s 30fps MP4 clips
    for png, out_mp4 in [(intro_png, intro_mp4), (outro_png, outro_mp4)]:
        run_cmd(
            [
                "ffmpeg", "-y",
                "-loop", "1", "-i", str(png),
                "-t", "2.5",
                "-vf", "scale=1440:900:flags=lanczos,fps=30,format=yuv420p",
                "-c:v", "libx264", "-preset", "medium", "-crf", "18",
                "-pix_fmt", "yuv420p",
                str(out_mp4),
            ]
        )

    # Trim initial blank/loading frames (first 1.2s) and normalize each recorded webm to 1440x900 30fps
    norm_clips: list[Path] = [intro_mp4]
    target_caps = [7.0, 8.0, 8.5]
    for idx, (raw, cap_sec) in enumerate(zip(raw_scenes, target_caps), start=1):
        dur = probe_duration(raw)
        start_trim = 1.0 if dur > 3.0 else 0.0
        usable = max(2.5, min(cap_sec, dur - start_trim))
        out_clip = tmp_dir / f"0{idx}_scene.mp4"
        run_cmd(
            [
                "ffmpeg", "-y",
                "-ss", f"{start_trim:.2f}",
                "-i", str(raw),
                "-t", f"{usable:.2f}",
                "-vf", "scale=1440:900:flags=lanczos,fps=30,format=yuv420p",
                "-an",
                "-c:v", "libx264", "-preset", "medium", "-crf", "19",
                "-pix_fmt", "yuv420p",
                str(out_clip),
            ]
        )
        norm_clips.append(out_clip)

    norm_clips.append(outro_mp4)

    # Build chained xfade filtergraph
    fade_d = 0.45
    durations = [probe_duration(c) for c in norm_clips]
    inputs: list[str] = []
    for c in norm_clips:
        inputs.extend(["-i", str(c)])

    filter_parts: list[str] = []
    prev_label = "[0:v]"
    offset = durations[0] - fade_d
    for i in range(1, len(norm_clips)):
        out_label = f"[v{i}]" if i < len(norm_clips) - 1 else "[vout]"
        filter_parts.append(
            f"{prev_label}[{i}:v]xfade=transition=fade:duration={fade_d:.2f}:offset={max(0.1, offset):.2f}{out_label}"
        )
        prev_label = out_label
        offset += durations[i] - fade_d

    final_mp4 = MEDIA_DIR / "openskill-store-showcase.mp4"
    run_cmd(
        [
            "ffmpeg", "-y",
            *inputs,
            "-filter_complex", ";".join(filter_parts),
            "-map", "[vout]",
            "-c:v", "libx264", "-preset", "medium", "-crf", "20",
            "-pix_fmt", "yuv420p",
            "-movflags", "+faststart",
            str(final_mp4),
        ]
    )
    final_dur = probe_duration(final_mp4)
    log(f"Saved {final_mp4.relative_to(ROOT)} ({final_dur:.2f}s, {final_mp4.stat().st_size / 1024 / 1024:.2f} MB)")

    # Export animated highlight GIF (~11-13s, 960px wide, 12fps, < 6 MB)
    log("Encoding animated highlight GIF (palettegen + paletteuse)...")
    final_gif = MEDIA_DIR / "demo.gif"
    speed_factor = 0.48  # ~25s -> ~12s snappy highlight reel
    for width, fps in [(960, 12), (880, 11), (800, 10)]:
        palette = tmp_dir / f"palette_{width}.png"
        vf_base = f"setpts={speed_factor}*PTS,fps={fps},scale={width}:-1:flags=lanczos"
        run_cmd(
            [
                "ffmpeg", "-y",
                "-i", str(final_mp4),
                "-vf", f"{vf_base},palettegen=max_colors=192:stats_mode=diff",
                str(palette),
            ]
        )
        run_cmd(
            [
                "ffmpeg", "-y",
                "-i", str(final_mp4),
                "-i", str(palette),
                "-lavfi", f"{vf_base}[x];[x][1:v]paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle",
                str(final_gif),
            ]
        )
        size_mb = final_gif.stat().st_size / (1024 * 1024)
        log(f"GIF attempt ({width}px @ {fps}fps): {size_mb:.2f} MB")
        if size_mb < 5.9:
            break

    log(f"Saved {final_gif.relative_to(ROOT)} ({final_gif.stat().st_size / 1024 / 1024:.2f} MB)")


def main() -> int:
    SCREENSHOTS_DIR.mkdir(parents=True, exist_ok=True)
    MEDIA_DIR.mkdir(parents=True, exist_ok=True)

    stats = load_catalog_stats()
    log(f"Catalog stats detected: {stats}")

    server: subprocess.Popen[Any] | None = None
    try:
        server = start_preview_server()
        with tempfile.TemporaryDirectory(prefix="openskill_media_") as tmp:
            tmp_dir = Path(tmp)
            with sync_playwright() as pw:
                browser = pw.chromium.launch(headless=True)
                try:
                    capture_screenshots(browser)
                    generate_social_preview_and_cover(browser, stats)
                    intro_png, outro_png = generate_title_cards(browser, tmp_dir, stats)
                    raw_scenes = record_walkthrough_scenes(browser, tmp_dir)
                finally:
                    browser.close()
            compose_video_and_gif(intro_png, outro_png, raw_scenes, tmp_dir)
        log("All media assets generated successfully!")
        return 0
    finally:
        stop_preview_server(server)


if __name__ == "__main__":
    raise SystemExit(main())
