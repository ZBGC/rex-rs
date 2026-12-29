"""Finds links between the pages of the built website that lead nowhere."""

import sys
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import unquote, urldefrag

SITE = Path(__file__).resolve().parent.parent / "target/site"


class Page(HTMLParser):
    def __init__(self, text):
        super().__init__()
        self.ids, self.links = set(), []
        self.feed(text)

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        self.ids.add(attrs.get("id"))
        if link := attrs.get("href" if tag == "a" else "src"):
            self.links.append(link)


pages = {file: Page(file.read_text()) for file in SITE.glob("*.html") if file.name not in ("404.html", "print.html", "toc.html")}
bad = []
for file, page in pages.items():
    for link in page.links:
        if ":" in link.split("/")[0] or link.startswith("//"):
            continue
        path, part = urldefrag(unquote(link))
        to = (file.parent / path).resolve() if path else file
        if to == SITE / "print.html" or not path and not part:
            continue
        if not to.exists() or part and to in pages and part not in pages[to].ids:
            bad.append(f"{file.name}: {link}")
print(f"{len(pages)} pages")
sys.exit("\n".join(["Links that lead nowhere:", *bad]) if bad else 0)
