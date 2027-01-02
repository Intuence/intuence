"""Exercise publication boundaries with real committed Git blobs and hostile input."""

from contextlib import contextmanager, redirect_stdout
import hashlib
import html
from http.client import HTTPConnection
from http.server import BaseHTTPRequestHandler
import importlib.util
import io
import json
import mimetypes
from pathlib import Path
from socketserver import ThreadingTCPServer
import subprocess
import tempfile
from threading import Thread
import unittest
from unittest.mock import patch
from urllib.parse import quote, unquote, urljoin, urlsplit
from urllib.error import HTTPError
import xml.etree.ElementTree as ET
from html.parser import HTMLParser

WORDMARK = b"\x89PNG\r\n\x1a\n" + b"\1" * 8
ICON = b"\x89PNG\r\n\x1a\n" + b"\0" * 8
LAYERS = b'<svg xmlns="http://www.w3.org/2000/svg" width="4" height="4"><path d="M0 0h4" marker-end="url(#m)"/></svg>\n'
STARTUP = b'<svg xmlns="http://www.w3.org/2000/svg" width="2" height="2"><rect width="1" height="1"/></svg>\n'
IMAGES = {"intuence-icon.png": "brand/icon.png", "intuence-wordmark.png": "brand/wordmark.png",
          "architecture-layers.svg": "docs/assets/architecture-layers.svg",
          "architecture-startup.svg": "docs/assets/architecture-startup.svg"}
# The first table of PROGRESS.md, as `cargo xtask progress` writes it.
PROGRESS = """# Progress

| State | Requirements | Share |
|---|--:|--:|
| Done | 58 | 3.4% |
| Built | 382 | 22.3% |
| In progress | 279 | 16.2% |
| Not started | 1,997 | 58.1% |
| **Total** | **2,716** | **100.0%** |
"""

spec = importlib.util.spec_from_file_location("public_index", Path(__file__).with_name("build.py"))
builder = importlib.util.module_from_spec(spec)
spec.loader.exec_module(builder)


class Links(HTMLParser):
    def __init__(self):
        super().__init__()
        self.links = []
        self.tags = []

    def handle_starttag(self, tag, attrs):
        self.tags.append(tag)
        for name, value in attrs:
            if name == "href":
                self.links.append(value)


class Resources(HTMLParser):
    """What a page could load or run: its elements, their attributes, and what its head holds, in order."""

    def __init__(self):
        super().__init__()
        self.tags = []
        self.attributes = []
        self.sources = []
        self.sheets = []
        self.icons = []
        self.policies = []
        self.links = []

    def handle_starttag(self, tag, attrs):
        data = dict(attrs)
        self.tags.append(tag)
        self.attributes.extend(name for name, _ in attrs)
        if "src" in data:
            self.sources.append(data["src"])
        if tag == "link" and data.get("rel") == "stylesheet":
            self.sheets.append(data.get("href"))
        if tag == "link" and data.get("rel") == "icon":
            self.icons.append(data.get("href"))
        if tag == "meta" and data.get("http-equiv") == "Content-Security-Policy":
            self.policies.append((len(self.tags) - 1, data.get("content")))
        if tag == "a" or tag == "link" and data.get("rel") == "sitemap":
            self.links.append(data.get("href"))


# The other hosts that a page's links may lead to. What a page loads by itself may name none.
ELSEWHERE = {"github.com", "raw.githubusercontent.com"}


@contextmanager
def served(output, place):
    """The built site on this computer alone, below `place`, as a host of static pages serves it: a folder by its
    index.html, and 404.html, with status 404, for anything that is not there. Gives the host's name and a function
    that asks it for a path."""
    files = {file.relative_to(output).as_posix(): file.read_bytes() for file in output.rglob("*") if file.is_file()}

    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):
            asked = unquote(urlsplit(self.path).path)
            name = asked.removeprefix(place) + ("index.html" if asked.endswith("/") else "")
            there = asked.startswith(place) and name in files
            name = name if there else "404.html"
            self.send_response(200 if there else 404)
            self.send_header("Content-Type", mimetypes.guess_type(name)[0] or "application/octet-stream")
            self.send_header("Content-Length", str(len(files[name])))
            self.end_headers()
            self.wfile.write(files[name])

        def log_message(self, *args):
            pass

    # Not http.server's own server, which asks for the computer's name in the network.
    with ThreadingTCPServer(("127.0.0.1", 0), Handler) as server:
        Thread(target=server.serve_forever, daemon=True).start()
        host = f"127.0.0.1:{server.server_address[1]}"

        def ask(path):
            connection = HTTPConnection(host, timeout=30)
            try:
                connection.request("GET", path)
                answer = connection.getresponse()
                return answer.status, answer.read()
            finally:
                connection.close()

        try:
            yield host, ask
        finally:
            server.shutdown()


def browse(output, place):
    """Goes through the site served below `place`, from its home page on: what each page loads, and each of its links.
    Gives the paths that were there, below `place`, and what was wrong, in words."""
    there, wrong, asked = set(), [], set()
    with served(output, place) as (host, ask):
        pending = [(place, "the test")]
        while pending:
            path, named = pending.pop()
            if path in asked:
                continue
            asked.add(path)
            status, body = ask(path)
            if status != 200:
                wrong.append(f"{path} is not there, named by {named}")
                continue
            there.add(unquote(path.removeprefix(place)))
            if not path.endswith(("/", ".html")):
                continue
            page = Resources()
            page.feed(body.decode("utf-8"))
            loads = page.sheets + page.icons + page.sources
            for way in loads + page.links:
                to = urlsplit(urljoin(f"http://{host}{path}", way))
                if to.netloc == host:
                    pending.append((to.path, f"{path} as {way}"))
                elif way in loads or to.netloc not in ELSEWHERE:
                    wrong.append(f"{path} names {way}, on another host")
    return there, wrong


class Addresses(HTMLParser):
    """Every full address that a page gives, and those that have to be the site's own: its canonical one and its card's."""

    def __init__(self):
        super().__init__()
        self.every = []
        self.own = []

    def handle_starttag(self, tag, attrs):
        data = dict(attrs)
        self.every += [data[name] for name in ("href", "src", "content") if "://" in (data.get(name) or "")]
        if tag == "link" and data.get("rel") == "canonical":
            self.own.append(data["href"])
        if tag == "meta" and data.get("property") in ("og:url", "og:image"):
            self.own.append(data["content"])


# The hosts that the site had before it was at a domain of its own (TASKS item 344).
OLD_HOSTS = {"vighnesha-os.github.io", "intuence.github.io"}


def address_problems(output, base):
    """What in the site built at `output` names another place than `base` (TASKS item 344): every page's canonical
    address and its card's, the sitemap's and the one in robots.txt have to be below `base`, and no full address may
    name a host that the site had before. It sees only addresses with "://" in them. The ways from page to page have
    none, and `browse` follows those."""
    own, every = [], []
    for page in sorted(output.rglob("*.html")):
        parsed = Addresses()
        parsed.feed(page.read_text(encoding="utf-8"))
        own += parsed.own
        every += parsed.every
    own += [node.text for node in ET.parse(output / "sitemap.xml").findall(".//{*}loc")]
    robots = (output / "robots.txt").read_text(encoding="utf-8").splitlines()
    own += [line.split(":", 1)[1].strip() for line in robots if line.startswith("Sitemap:")]
    problems = [f"not the site's: {url}" for url in own if not url.startswith(base)]
    return problems + [f"an old host: {url}" for url in sorted({*own, *every}) if urlsplit(url).hostname in OLD_HOSTS]


def contrast(one, other):
    """The contrast of two colours, as WCAG 2.2 defines it."""
    def luminance(colour):
        parts = [int(colour[i:i + 2], 16) / 255 for i in (1, 3, 5)]
        r, g, b = [p / 12.92 if p <= 0.04045 else ((p + 0.055) / 1.055) ** 2.4 for p in parts]
        return 0.2126 * r + 0.7152 * g + 0.0722 * b
    high, low = sorted([luminance(one), luminance(other)], reverse=True)
    return (high + 0.05) / (low + 0.05)


class BuildTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name) / "repo"
        self.root.mkdir()
        self.output = Path(self.temp.name) / "site"
        self.run_git("init", "-q")
        self.run_git("config", "user.name", "Index Test")
        self.run_git("config", "user.email", "test@example.invalid")

    def run_git(self, *args):
        return subprocess.check_output(["git", "-C", str(self.root), *args], stderr=subprocess.STDOUT)

    def write(self, path, text):
        file = self.root / path
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(text, encoding="utf-8")

    def commit(self, paths, images=IMAGES):
        for path, raw in [("brand/icon.png", ICON), ("brand/wordmark.png", WORDMARK),
                          ("docs/assets/architecture-layers.svg", LAYERS), ("docs/assets/architecture-startup.svg", STARTUP)]:
            if not (self.root / path).exists():
                (self.root / path).parent.mkdir(parents=True, exist_ok=True)
                (self.root / path).write_bytes(raw)
        self.write(builder.MANIFEST, json.dumps({"repository": builder.REPOSITORY, "base_url": builder.BASE_URL,
                   "google_site_verification": "test-verification", "images": images, "files": paths}))
        self.run_git("add", ".")
        self.run_git("commit", "-qm", "Fixture")

    def build(self):
        said = io.StringIO()
        with redirect_stdout(said):
            builder.build(self.root, self.output)
        return said.getvalue()

    def test_committed_allowlist_only_and_crawl_graph(self):
        hostile = '<script>alert("x")</script><img src=x onerror=alert(1)>'
        self.write("README.md", "Intuence Operating System overview\n" + hostile)
        self.write("docs/a space & ü.md", "A public specification")
        self.write("unlisted.md", "not approved for publication")
        self.commit(["README.md", "docs/a space & ü.md", "removed.md"])
        self.write("README.md", "uncommitted local content")
        self.write("local.md", "untracked content")
        self.build()
        home = (self.output / "index.html").read_text()
        file_page = (self.output / "files/README.md.html").read_text()
        self.assertIn("test-verification", home)
        self.assertIn("Intuence Operating System overview", file_page)
        self.assertNotIn("uncommitted local content", file_page)
        self.assertIn("&lt;script&gt;", file_page)
        self.assertFalse((self.output / "files/unlisted.md.html").exists())
        self.assertFalse((self.output / "files/local.md.html").exists())
        self.assertFalse((self.output / "files/removed.md.html").exists())
        seen = set()
        pending = [builder.BASE_URL]
        while pending:
            url = pending.pop().split("#")[0]
            if url in seen:
                continue
            seen.add(url)
            path = unquote(url.removeprefix(builder.BASE_URL))
            local = self.output / (path + "index.html" if not path or path.endswith("/") else path)
            self.assertTrue(local.is_file(), url)
            if local.suffix == ".html":
                parsed = Links()
                parsed.feed(local.read_text())
                self.assertNotIn("script", parsed.tags)
                # The wordmark and the two diagrams, on the home page alone. A file's own text never becomes an image.
                self.assertEqual(parsed.tags.count("img"), 3 if url == builder.BASE_URL else 0, url)
                self.assertNotIn('name="robots" content="noindex"', local.read_text())
                self.assertIn('rel="canonical" href="' + url + '"', local.read_text())
                links = [urljoin(url, link) for link in parsed.links]
                pending.extend(link for link in links if link.startswith(builder.BASE_URL) and not link.endswith(("sitemap.xml", "intuence-icon.png", builder.STYLE_NAME)))
        sitemap = ET.parse(self.output / "sitemap.xml")
        urls = {node.text for node in sitemap.findall(".//{*}loc")}
        self.assertEqual(urls, seen)
        self.assertEqual(len(urls), 4)
        self.assertTrue(all(urlsplit(url).hostname == "intuence.systems" for url in urls))
        self.assertEqual(address_problems(self.output, "https://intuence.systems/"), [])
        self.assertEqual((self.output / "robots.txt").read_text(encoding="utf-8"),
                         "User-agent: *\nAllow: /\n\nSitemap: https://intuence.systems/sitemap.xml\n")
        self.assertIn("noindex", (self.output / "404.html").read_text())

    def test_a_site_built_for_an_old_address_fails_the_address_check(self):
        """The control of `address_problems` (TASKS item 344). The build takes any address that its files.json agrees with,
        so a site for an old address is built, and the check alone tells it. The same for one link to an old address."""
        new = "https://intuence.systems/"
        self.write("README.md", "public")
        for old in ["https://vighnesha-os.github.io/intuence/", "https://intuence.github.io/intuence/"]:
            with self.subTest(old=old, wrong="every address"), patch.object(builder, "BASE_URL", old):
                self.output = Path(self.temp.name) / urlsplit(old).hostname
                self.commit(["README.md"])
                self.build()
                problems = address_problems(self.output, new)
                for name in ["", "files/README.md.html", "404.html", "intuence-wordmark.png", "sitemap.xml"]:
                    self.assertIn(f"not the site's: {old}{name}", problems)
                self.assertIn(f"an old host: {old}", problems)
            with self.subTest(old=old, wrong="one link"), patch.object(builder, "SPONSORS", old):
                self.output = Path(self.temp.name) / ("link-" + urlsplit(old).hostname)
                self.commit(["README.md"])
                self.build()
                self.assertEqual(address_problems(self.output, new), [f"an old host: {old}"])

    def test_the_site_holds_together_at_a_domains_root_and_below_a_folder(self):
        """TASKS item 344: the built site is served at the root and below /intuence/, on a host that is not its own. From
        the home page each page, stylesheet, icon and image is there, and nothing names another host but GitHub's. At the
        root, where the site is, a wrong address at any depth gets a page whose stylesheet, icon and links are right too."""
        self.write("README.md", "public")
        self.write("docs/a space & ü.md", "A public specification")
        self.commit(["README.md", "docs/a space & ü.md"])
        self.build()
        built = {file.relative_to(self.output).as_posix() for file in self.output.rglob("*") if file.is_file()}
        wanted = {name.removesuffix("index.html") for name in built - {"404.html", ".nojekyll", "robots.txt"}}
        self.assertEqual(len(wanted), 10)  # Four pages, four images, the stylesheet and the sitemap.
        for place in ["/intuence/", "/"]:
            with self.subTest(place=place):
                there, wrong = browse(self.output, place)
                self.assertEqual(wrong, [])
                self.assertEqual(there, wanted)
        # No way such as "../" holds at every depth, and a bare name holds at the first one alone.
        for address in ["/nothing-here", "/files/docs/nothing/here.html"]:
            with self.subTest(address=address), served(self.output, "/") as (host, ask):
                status, body = ask(address)
                self.assertEqual(status, 404)
                lost = Resources()
                lost.feed(body.decode("utf-8"))
                loaded = []
                for way in lost.sheets + lost.icons:
                    to = urlsplit(urljoin(f"http://{host}{address}", way))
                    loaded.append((to.netloc, *ask(to.path)))
                self.assertEqual(loaded, [(host, 200, builder.STYLE.encode()), (host, 200, ICON)])
                inner = {way for way in lost.links if not way.startswith("https://github.com/")}
                self.assertEqual(inner, {"#main", "/", "/#architecture", "/#files", "/sitemap.xml"})

    def test_pages_with_full_addresses_do_not_hold_together_on_another_host(self):
        """The control of the test above: with full addresses, as they were until TASKS item 344, the home page's
        stylesheet is on another host, and no other page is reached."""
        self.write("README.md", "public")
        self.commit(["README.md"])
        with patch.object(builder, "link", lambda at, to: builder.BASE_URL + to):
            self.build()
        for place in ["/intuence/", "/"]:
            with self.subTest(place=place):
                there, wrong = browse(self.output, place)
                self.assertIn(f"{place} names {builder.BASE_URL}{builder.STYLE_NAME}, on another host", wrong)
                self.assertNotIn("files/README.md.html", there)

    def test_one_address_stands_in_the_builder_the_list_and_the_workflow(self):
        # The repository's own files. After a move to another address, one that was forgotten stops the
        # site in silence: the workflow skips its job, or the builder refuses its destination.
        own = Path(__file__).resolve().parents[2]
        listed = json.loads((own / builder.MANIFEST).read_text(encoding="utf-8"))
        self.assertEqual((listed["repository"], listed["base_url"]), (builder.REPOSITORY, builder.BASE_URL))
        workflow = (own / ".github/workflows/public-index.yml").read_text(encoding="utf-8")
        self.assertEqual(workflow.count("github.repository == "), 1)
        self.assertIn(f"    if: github.repository == '{builder.REPOSITORY}' && ", workflow)
        self.assertEqual(builder.BASE_URL, "https://intuence.systems/")

    def test_symlinks_are_refused_without_following_them(self):
        (self.root / "README.md").symlink_to("/etc/passwd")
        self.commit(["README.md"])
        with self.assertRaisesRegex(ValueError, "regular tracked"):
            self.build()
        self.assertFalse(self.output.exists())

    def test_dot_paths_survive_pages_packaging_and_collisions_are_refused(self):
        self.write(".github/workflows/index.yml", "name: public index")
        self.write(".gitignore", "target/")
        self.commit([".github/workflows/index.yml", ".gitignore"])
        self.build()
        self.assertTrue((self.output / "files/dot-github/workflows/index.yml.html").is_file())
        self.assertTrue((self.output / "files/dot-gitignore.html").is_file())
        self.assertFalse(any(part.startswith(".") for p in self.output.rglob("*.html") for part in p.relative_to(self.output).parts))
        self.write("dot-gitignore", "collision")
        # Use a supported extension on both sides of this collision.
        self.write(".github/notes.md", "one")
        self.write("dot-github/notes.md", "two")
        self.commit([".github/notes.md", "dot-github/notes.md"])
        with self.assertRaisesRegex(ValueError, "collide"):
            builder.build(self.root, Path(self.temp.name) / "collision-site")

    def test_secret_added_to_an_approved_path_stops_the_build(self):
        self.write("README.md", "gh" + "p_" + "A" * 36)
        self.commit(["README.md"])
        with self.assertRaisesRegex(ValueError, "potential secret"):
            self.build()
        self.assertFalse(self.output.exists())

    def test_restricted_paths_even_if_allowlisted(self):
        for path in [".env", "private/notes.md", "secret.txt", "id_rsa", "specifications/reference.md",
                     "boot/uefi/trust/test.txt", "docs/hardware/records/log.md", "a/../../README.md"]:
            with self.subTest(path=path):
                self.assertIsNotNone(builder.path_reason(path))

    def test_a_file_that_grew_too_large_has_a_page_that_links_to_it(self):
        self.write("README.md", "public")
        self.write("docs/TASKS.md", "a line of the list\n" * (builder.MAX_BYTES // 19 + 1))
        self.commit(["README.md", "docs/TASKS.md"])
        self.assertGreater((self.root / "docs/TASKS.md").stat().st_size, builder.MAX_BYTES)
        self.build()
        revision = self.run_git("rev-parse", "HEAD").decode().strip()
        shown = (self.output / "files/docs/TASKS.md.html").read_text()
        self.assertIn("too large to show here", shown)
        self.assertIn(f"https://raw.githubusercontent.com/{builder.REPOSITORY}/{revision}/docs/TASKS.md", shown)
        self.assertNotIn("a line of the list", shown)
        self.assertIn("public", (self.output / "files/README.md.html").read_text())

    def test_the_home_page_gives_the_progress_figures_or_none(self):
        self.write("PROGRESS.md", PROGRESS)
        self.commit(["PROGRESS.md"])
        self.build()
        home = (self.output / "index.html").read_text()
        for kind, state, number, share in [("done", "Done", "58", "3.4"), ("built", "Built", "382", "22.3"),
                                           ("part", "In progress", "279", "16.2"), ("rest", "Not started", "1,997", "58.1")]:
            self.assertIn(f'<dt><i class="{kind}"></i>{state}</dt><dd><b>{number}</b> <span>{share}%</span></dd>', home)
            self.assertIn(f'<rect class="{kind}" x=', home)
        # The bar's four parts lie end to end, each as wide as its share, and the total is the four counts' sum.
        self.assertIn('<rect class="done" x="0.0" width="3.4" height="4"/><rect class="built" x="3.4" width="22.3" height="4"/>'
                      '<rect class="part" x="25.7" width="16.2" height="4"/><rect class="rest" x="41.9" width="58.1" height="4"/>', home)
        self.assertIn("The progress page counts 2,716 requirements.", home)
        for changed in [None, "", PROGRESS.replace("| Built |", "| Made |"), PROGRESS.replace("22.3%", "<b>")]:
            self.assertIsNone(builder.progress(changed))
        self.assertNotIn('class="bar"', builder.home_page(None, 1, ""))

    def test_the_pages_carry_the_name_intuence_operating_system(self):
        self.write("README.md", "public")
        self.commit(["README.md"])
        self.build()
        home = (self.output / "index.html").read_text()
        self.assertIn("<title>Intuence Operating System: ", home)
        # The earlier names appear once each, in the sentence that says they are earlier names.
        self.assertEqual((home.count("Origin OS"), home.count("ORIGINS"), home.count("Arnava")), (1, 1, 1))
        for path in ["files/README.md.html", "404.html"]:
            shown = (self.output / path).read_text()
            self.assertIn("\u00b7 Intuence Operating System</title>", shown)
            self.assertNotIn("Origin OS", shown)
            self.assertNotIn("Arnava", shown)

    def test_only_the_listed_images_are_published_and_each_is_what_it_says(self):
        self.write("README.md", "public")
        self.commit(["README.md"])
        self.build()
        self.assertEqual((self.output / "intuence-wordmark.png").read_bytes(), WORDMARK)
        self.assertEqual((self.output / "intuence-icon.png").read_bytes(), ICON)
        # TASKS item 377: the diagrams are docs/assets/'s own bytes, published as committed.
        self.assertEqual((self.output / "architecture-layers.svg").read_bytes(), LAYERS)
        self.assertEqual((self.output / "architecture-startup.svg").read_bytes(), STARTUP)
        published = {p.relative_to(self.output).as_posix() for p in self.output.rglob("*") if p.is_file() and p.suffix != ".html"}
        self.assertEqual(published, {"intuence-icon.png", "intuence-wordmark.png", "architecture-layers.svg", "architecture-startup.svg",
                                     "sitemap.xml", "robots.txt", ".nojekyll", builder.STYLE_NAME})
        self.assertEqual((self.output / builder.STYLE_NAME).read_text(), builder.STYLE)

        self.output = Path(self.temp.name) / "refused"
        (self.root / "brand/link.png").symlink_to("/etc/passwd")
        (self.root / "brand/large.png").write_bytes(ICON + b"\0" * builder.MAX_IMAGE_BYTES)
        self.write("brand/page.png", "<script>alert(1)</script>")
        (self.root / "brand/other.webp").write_bytes(b"RIFF\x04\0\0\0WEBP")
        bad = [{}, None, {"intuence-icon.png": "brand/icon.png"}, {**IMAGES, "more.png": "brand/icon.png"}, {**IMAGES, "intuence-icon.png": 1}]
        bad += [{**IMAGES, "intuence-icon.png": "brand/" + name} for name in ["link.png", "large.png", "page.png", "absent.png", "other.webp"]]
        # An SVG that is not one, and SVGs that could load or run something when a reader opens them on their own.
        planted = {"script.svg": b'<svg ><script>alert(1)</script></svg>', "handler.svg": b'<svg onload="x()"></svg>',
                   "remote.svg": b'<svg ><image href="https://other.example/x.png"/></svg>',
                   "foreign.svg": b'<svg ><foreignObject/></svg>', "styled.svg": b'<svg ><rect style="fill:url(https://x)"/></svg>'}
        for name, raw in planted.items():
            (self.root / "brand" / name).write_bytes(raw)
        bad += [{**IMAGES, "architecture-layers.svg": "brand/" + name} for name in ["icon.png", "page.png", *planted]]
        for images in bad:
            with self.subTest(images=images):
                self.commit(["README.md"], images)
                with self.assertRaises(ValueError):
                    self.build()
                self.assertFalse(self.output.exists())

    def test_every_page_loads_only_from_the_site_and_carries_its_policy(self):
        hostile = 'public <style>body{display:none}</style><link rel="stylesheet" href="https://other.example/x.css">'
        self.write("README.md", hostile + '<p style="color:red" onclick="alert(1)">')
        self.write("docs/guide.md", "A guide")
        self.commit(["README.md", "docs/guide.md"])
        self.build()
        pages = sorted(self.output.rglob("*.html"))
        self.assertEqual(len(pages), 5)  # The home page, two files, one folder, and the page for a file not found.
        for file in pages:
            with self.subTest(page=file.relative_to(self.output).as_posix()):
                parsed = Resources()
                parsed.feed(file.read_text())
                # Nothing that runs, styles inline, frames, posts or moves the base. A file's own text stays text.
                for tag in ["script", "style", "iframe", "object", "embed", "base", "form", "video", "audio", "source"]:
                    self.assertNotIn(tag, parsed.tags)
                self.assertFalse([name for name in parsed.attributes if name == "style" or name.startswith("on")])
                # One policy, the site's own, before anything the page loads.
                self.assertEqual([content for _, content in parsed.policies], [builder.CSP])
                self.assertLess(parsed.policies[0][0], parsed.tags.index("link"))
                self.assertEqual(parsed.tags[parsed.policies[0][0] - 1], "meta")  # only the charset comes first
                # One stylesheet and one icon, both the site's own; every image is the site's own.
                at = builder.BASE_URL + quote(file.relative_to(self.output).as_posix())
                self.assertEqual([urljoin(at, sheet) for sheet in parsed.sheets], [builder.BASE_URL + builder.STYLE_NAME])
                self.assertEqual([urljoin(at, icon) for icon in parsed.icons], [builder.BASE_URL + "intuence-icon.png"])
                self.assertTrue(all(urljoin(at, source).startswith(builder.BASE_URL) for source in parsed.sources), parsed.sources)
        for word in ["unsafe", "data:", "blob:", "*", "http"]:
            self.assertNotIn(word, builder.CSP)
        for directive in ["default-src 'none'", "style-src 'self'", "img-src 'self'", "base-uri 'none'", "form-action 'none'"]:
            self.assertIn(directive, builder.CSP.split("; "))
        self.assertNotIn("script-src", builder.CSP)  # so scripts fall to default-src 'none'

    def test_the_stylesheet_names_no_other_address_and_keeps_to_its_size(self):
        style = builder.STYLE
        for word in ["url(", "@import", "@font-face", "http:", "https:", "//", "expression(", "javascript:"]:
            self.assertNotIn(word, style)
        self.assertLessEqual(len(style.encode()), builder.MAX_STYLE_BYTES)
        self.assertEqual(builder.STYLE_NAME, "site-" + hashlib.sha256(style.encode()).hexdigest()[:10] + ".css")
        # Motion is only for a reader who has not asked for less of it.
        calm, _, moving = style.partition("@media(prefers-reduced-motion:no-preference){")
        self.assertTrue(moving)
        for word in ["animation", "transform:translate", "scroll-behavior", "@view-transition"]:
            self.assertNotIn(word, calm)
            self.assertIn(word, moving)

    def test_every_pair_of_colours_has_the_contrast_it_needs(self):
        found = builder.pairs()
        self.assertGreater(len(found), 30)
        for what, colour, ground, least in found:
            with self.subTest(pair=what):
                self.assertGreaterEqual(contrast(colour, ground), least)
        # The measure can fail: mid grey on white does not reach 4.5, and the old focus ring did not reach 3.
        self.assertLess(contrast("#777777", "#ffffff"), 4.5)
        self.assertLess(contrast("#e49e00", "#ffffff"), 3.0)
        # The stylesheet carries the very values that were measured.
        for colours in [builder.LIGHT, builder.DARK, builder.ON_BRAND]:
            for name, value in colours.items():
                self.assertIn(f"--{name}:{value};", builder.STYLE)
        self.assertIn("color:" + builder.INK_ON_CREAM, builder.STYLE)
        self.assertEqual(builder.STYLE.count("@media(prefers-color-scheme:dark)"), 1)

    def test_a_page_shows_the_way_down_to_it(self):
        self.write("docs/a & b/deep.md", "one line")
        self.write("docs/a & b/long.md", "one\ntwo\n" + "x" * 2000)
        self.commit(["docs/a & b/deep.md", "docs/a & b/long.md"])
        self.build()
        esc = html.escape
        shown = (self.output / "files/docs/a & b/deep.md.html").read_text()
        trail = ('<nav aria-label="Breadcrumb"><ol class="crumbs"><li><a href="../../../#files">All files</a></li>'
                 f'<li><a href="{esc("../../../" + builder.tree_at("docs"))}">docs</a></li>'
                 f'<li><a href="{esc("../../../" + builder.tree_at("docs/a & b"))}">a &amp; b</a></li>')
        self.assertIn(trail + '<li aria-current="page">deep.md</li></ol></nav><h1>deep.md</h1>', shown)
        self.assertIn("<span>1 line</span><span>8 bytes</span>", shown)
        self.assertIn("<span>3 lines</span><span>2.0 KiB</span>", (self.output / "files/docs/a & b/long.md.html").read_text())
        folder = (self.output / "tree/docs/a & b/index.html").read_text()
        self.assertIn('<li aria-current="page">a &amp; b/</li></ol></nav><h1>a &amp; b/</h1>', folder)
        self.assertIn('<ul class="list"><li class="file"><a href=', folder)
        self.assertIn('<ul class="list"><li class="dir"><a href=', (self.output / "tree/docs/index.html").read_text())
        self.assertNotIn("a & b<", shown + folder)

    def test_the_home_page_shows_both_diagrams_with_their_words_and_links_the_architecture_page(self):
        """TASKS item 377: the home page's "Architecture" section shows docs/assets/'s two diagrams, each with
        its alt text, links to docs/ARCHITECTURE.md, and the navigation leads to it."""
        self.write("README.md", "public")
        self.commit(["README.md"])
        self.build()
        home = (self.output / "index.html").read_text()

        class Images(HTMLParser):
            def __init__(self):
                super().__init__()
                self.images = {}
                self.ids = []
                self.links = []

            def handle_starttag(self, tag, attrs):
                data = dict(attrs)
                if tag == "img":
                    self.images[data.get("src")] = data
                if "id" in data:
                    self.ids.append(data["id"])
                if tag == "a":
                    self.links.append(data.get("href"))

        parsed = Images()
        parsed.feed(home)
        self.assertIn("architecture", parsed.ids)
        for name, words in [("architecture-layers.svg", "The layers of Intuence Operating System"),
                            ("architecture-startup.svg", "How Intuence Operating System starts up")]:
            with self.subTest(image=name):
                image = parsed.images[name]
                self.assertTrue(image["alt"].startswith(words), image["alt"])
                self.assertTrue(image.get("width") and image.get("height"))
        self.assertIn(builder.GITHUB + "/blob/main/docs/ARCHITECTURE.md", parsed.links)
        self.assertIn("#architecture", parsed.links)
        # Each claim on the page has a source that the docstring's list names, and the diagrams' page is in that list.
        sources = " ".join(builder.home_page.__doc__.split()).split("Each claim in it is one that ", 1)[1].split(" makes", 1)[0]
        self.assertIn("docs/ARCHITECTURE.md", sources)

    def test_in_the_light_scheme_the_hero_ends_in_pure_black_and_the_dark_scheme_is_untouched(self):
        """TASKS item 377, owner item 568: in the light scheme the wave's lower part is pure black, and a pure-black band
        of the wave's own height runs on to the top of the next section, inside the hero's bottom padding, so nothing on
        the page moves. The dark scheme keeps its wave in the page's colour, and nothing is written on the band."""
        style = builder.STYLE

        def blocks(prefix):
            found, start = [], 0
            while (i := style.find(prefix, start)) != -1:
                depth, j = 0, style.index("{", i)
                for k in range(j, len(style)):
                    depth += {"{": 1, "}": -1}.get(style[k], 0)
                    if depth == 0:
                        found.append(style[j + 1:k])
                        break
                start = j + 1
            return found

        def rule(text, selector):
            i = text.index(selector + "{") + len(selector) + 1
            return text[i:text.index("}", i)]

        light = blocks("@media(prefers-color-scheme:light)")
        self.assertEqual(len(light), 1)
        light = light[0]
        base_edge = rule(style, "\n.edge")
        wave = base_edge.split("height:", 1)[1].split(";", 1)[0]
        self.assertIn("fill:var(--page)", base_edge)  # outside the light scheme, the wave stays in the page's colour
        self.assertIn("--band:" + wave, rule(light, ".hero"))  # the band is as tall as the wave
        band = rule(light, ".hero::after")
        for part in ['content:""', "position:absolute", "inset:auto 0 0", "height:var(--band)", "background:#000"]:
            self.assertIn(part, band)
        edge = rule(light, ".edge")
        self.assertIn("fill:#000", edge)
        self.assertIn("bottom:calc(var(--band) - 1px)", edge)  # raised by the band, overlapping it by a pixel
        for dark in blocks("@media(prefers-color-scheme:dark)"):
            self.assertNotIn(".edge", dark)
            self.assertNotIn("::after", dark)
        self.assertIn(".hero::after{display:none}", style.replace(".hero::before,", ""))  # not printed

    def test_a_home_page_over_its_budget_says_so_and_is_still_published(self):
        self.write("README.md", "public")
        self.commit(["README.md"])
        said = self.build()
        self.assertRegex(said, r"Home page: [0-9,]+ bytes with its stylesheet and images, of a budget of 102,400\.")
        self.assertNotIn("::warning", said)
        home = (self.output / "index.html").read_text()
        weight = len(home.encode()) + len(builder.STYLE.encode()) + len(WORDMARK) + len(ICON) + len(LAYERS) + len(STARTUP)
        self.assertIn(f"Home page: {weight:,} bytes", said)
        self.output = Path(self.temp.name) / "heavy"
        with patch.object(builder, "HOME_BUDGET", weight - 1):
            said = self.build()
        self.assertIn(f"::warning title=public index::the home page weighs {weight:,} bytes, over its budget of {weight - 1:,}", said)
        self.assertEqual((self.output / "index.html").read_text(), home)

    def test_binary_and_lfs_are_refused(self):
        for content in ["binary\0bytes", "version https://git-lfs.github.com/spec/v1\n"]:
            self.write("README.md", content)
            self.commit(["README.md"])
            with self.assertRaises(ValueError):
                self.build()
            self.assertFalse(self.output.exists())

    def test_output_is_never_reused(self):
        self.write("README.md", "public")
        self.commit(["README.md"])
        self.output.mkdir()
        (self.output / "stale.html").write_text("stale")
        with self.assertRaisesRegex(ValueError, "new directory"):
            self.build()

    def test_duplicate_and_destination_changes_are_refused(self):
        self.write("README.md", "public")
        self.commit(["README.md", "README.md"])
        with self.assertRaisesRegex(ValueError, "allowlist"):
            self.build()
        self.write(builder.MANIFEST, json.dumps({"repository": "someone/else", "base_url": builder.BASE_URL, "files": ["README.md"]}))
        self.run_git("add", ".")
        self.run_git("commit", "-qm", "Change destination")
        with self.assertRaisesRegex(ValueError, "destination"):
            self.build()

    def test_public_check_requires_anonymous_positive_confirmation(self):
        for metadata in [{"private": True}, {"private": False},
                         {"private": False, "visibility": "public", "full_name": "someone/else"}]:
            with self.subTest(metadata=metadata), patch.object(builder, "urlopen") as opened:
                opened.return_value.__enter__.return_value = io.StringIO(json.dumps(metadata))
                with self.assertRaises(ValueError):
                    builder.check_public()
                self.assertEqual(opened.call_count, 1)
        with patch.object(builder, "urlopen") as opened:
            opened.return_value.__enter__.return_value = io.StringIO(json.dumps({"private": False, "visibility": "public", "full_name": builder.REPOSITORY}))
            builder.check_public()
            request = opened.call_args.args[0]
            self.assertNotIn("Authorization", request.headers)

    def test_rate_limit_fallback_requires_anonymous_public_page(self):
        url = "https://github.com/" + builder.REPOSITORY
        body = ('<html><head><meta name="octolytics-dimension-repository_nwo" content="' + builder.REPOSITORY
                + '"><meta name="octolytics-dimension-repository_public" content="true"></head><body></body></html>')
        for code in [403, 429]:
            response = io.BytesIO(body.encode())
            response.status = 200
            response.geturl = lambda: url
            with self.subTest(code=code), patch.object(builder, "urlopen", side_effect=[HTTPError("api", code, "rate limited", {}, None), response]) as opened:
                with redirect_stdout(io.StringIO()):
                    builder.check_public()
                self.assertEqual(opened.call_count, 2)
                self.assertTrue(all("Authorization" not in call.args[0].headers for call in opened.call_args_list))

    def test_fallback_refuses_missing_private_wrong_redirected_or_duplicate_metadata(self):
        url = "https://github.com/" + builder.REPOSITORY
        identity = '<meta name="octolytics-dimension-repository_nwo" content="' + builder.REPOSITORY + '">'
        public = '<meta name="octolytics-dimension-repository_public" content="true">'
        cases = [
            ("<head></head>", url),
            ("<head>" + identity + public.replace("true", "false") + "</head>", url),
            ("<head>" + identity.replace(builder.REPOSITORY, "someone/else") + public + "</head>", url),
            ("<head>" + identity + public + public + "</head>", url),
            ("<head></head><body>" + identity + public + "</body>", url),
            ("<head>" + identity + public + "</head>", "https://github.com/login"),
            ("<head>" + identity + public + "</head>" + "x" * builder.MAX_BYTES, url),
        ]
        for body, destination in cases:
            response = io.BytesIO(body.encode())
            response.status = 200
            response.geturl = lambda: destination
            with self.subTest(body=body[:120], destination=destination), patch.object(builder, "urlopen", side_effect=[HTTPError("api", 403, "rate limited", {}, None), response]):
                with self.assertRaises(ValueError):
                    builder.check_public()
        with patch.object(builder, "urlopen", side_effect=HTTPError("api", 404, "not found", {}, None)) as opened:
            with self.assertRaises(HTTPError):
                builder.check_public()
            self.assertEqual(opened.call_count, 1)


    def test_control_k5_of_tasks_item_358_fails(self):
        """Control K5 of TASKS item 358: a test that fails, so the site job fails. A draft that never merges."""
        self.fail("Control K5 of TASKS item 358: this test fails on purpose")

if __name__ == "__main__":
    unittest.main()
