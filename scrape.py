#!/usr/bin/env python3
"""
Scrape all Slurm documentation pages and save as markdown files.
"""

import os
import re
import sys
import time
from urllib.parse import urljoin, urlparse

# Some Slurm man pages (e.g. sacct) have hundreds of nested table cells;
# bump the limit so markdownify doesn't hit Python's default of 1000.
sys.setrecursionlimit(10000)

import requests
from bs4 import BeautifulSoup
from markdownify import markdownify as md

BASE_URL = "https://slurm.schedmd.com/"
INDEX_URL = "https://slurm.schedmd.com/documentation.html"
OUTPUT_DIR = "docs"
DELAY = 0.5  # seconds between requests


def get_page(url, session):
    """Fetch a URL and return its HTML, or None on failure."""
    try:
        resp = session.get(url, timeout=30)
        resp.raise_for_status()
        return resp.text
    except Exception as e:
        print(f"  ERROR fetching {url}: {e}")
        return None


def extract_content(html, url):
    """Return the main content element from a page."""
    soup = BeautifulSoup(html, "html.parser")

    # Drop navigation chrome we don't want
    for sel in (".slurm-search", "header", "nav", "footer"):
        for el in soup.select(sel):
            el.decompose()

    # Prefer the explicit main content wrapper used by schedmd pages
    for selector in ("div.content[role='main']", "div.section", "main", "body"):
        content = soup.select_one(selector)
        if content:
            return content

    return None


def make_links_absolute(element, page_url):
    """Rewrite relative hrefs and srcs to absolute URLs in-place."""
    for tag in element.find_all("a", href=True):
        href = tag["href"]
        if not href.startswith(("http://", "https://", "mailto:", "#")):
            tag["href"] = urljoin(page_url, href)

    for tag in element.find_all("img", src=True):
        src = tag["src"]
        if not src.startswith(("http://", "https://")):
            tag["src"] = urljoin(page_url, src)


def html_to_markdown(element, page_url):
    """Convert a BeautifulSoup element to clean markdown."""
    if element is None:
        return ""

    make_links_absolute(element, page_url)

    try:
        text = md(
            str(element),
            heading_style="ATX",
            bullets="-",
            code_language="",
            strip=["script", "style"],
        )
    except RecursionError:
        # Fall back to plain text for pages with extreme nesting depth
        text = element.get_text(separator="\n")

    # Collapse runs of 3+ blank lines down to 2
    text = re.sub(r"\n{3,}", "\n\n", text)
    return text.strip()


def collect_links(html):
    """Return relative .html page slugs found in the page."""
    soup = BeautifulSoup(html, "html.parser")
    links = set()
    for a in soup.find_all("a", href=True):
        href = a["href"]
        if href.startswith("http"):
            parsed = urlparse(href)
            if parsed.netloc == "slurm.schedmd.com" and parsed.path.endswith(".html"):
                links.add(parsed.path.lstrip("/"))
        elif href.endswith(".html") and not href.startswith("#"):
            links.add(href.split("#")[0])
    return links


def slug_to_filename(slug):
    """'configurator.easy.html' -> 'configurator_easy.md'"""
    name = os.path.splitext(slug)[0]
    name = name.replace(".", "_")
    return name + ".md"


def main():
    os.makedirs(OUTPUT_DIR, exist_ok=True)

    session = requests.Session()
    session.headers["User-Agent"] = (
        "Mozilla/5.0 (Slurm-docs scraper for personal offline use)"
    )

    # --- collect pages from the index ---
    print(f"Fetching index: {INDEX_URL}")
    index_html = get_page(INDEX_URL, session)
    if not index_html:
        print("Failed to fetch index page. Aborting.")
        return

    pages = collect_links(index_html)
    pages.add("documentation.html")

    # also follow man_index.html to pick up individual man-page links
    if "man_index.html" in pages:
        time.sleep(DELAY)
        print("Fetching man page index…")
        man_html = get_page(urljoin(BASE_URL, "man_index.html"), session)
        if man_html:
            pages.update(collect_links(man_html))

    pages = sorted(pages)
    total = len(pages)
    print(f"\nFound {total} pages to scrape.\n")

    # --- scrape each page ---
    failed = []
    for i, slug in enumerate(pages, 1):
        url = urljoin(BASE_URL, slug)
        filename = slug_to_filename(slug)
        out_path = os.path.join(OUTPUT_DIR, filename)

        print(f"[{i:3}/{total}] {slug}  ->  {filename}")

        # Skip pages already saved from a previous run
        if os.path.exists(out_path):
            print(f"        already exists, skipping")
            continue

        html = get_page(url, session)
        if html is None:
            failed.append(slug)
            continue

        content = extract_content(html, url)
        markdown = html_to_markdown(content, url)

        if markdown:
            with open(out_path, "w", encoding="utf-8") as f:
                f.write(f"<!-- Source: {url} -->\n\n")
                f.write(markdown)
        else:
            print(f"  WARNING: no content extracted")
            failed.append(slug)

        time.sleep(DELAY)

    # --- summary ---
    saved = total - len(failed)
    print(f"\nDone. {saved}/{total} pages saved to ./{OUTPUT_DIR}/")
    if failed:
        print(f"\nFailed ({len(failed)}):")
        for slug in failed:
            print(f"  {slug}")


if __name__ == "__main__":
    main()
