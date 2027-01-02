# The public site: the home page of Intuence Operating System, and an index of the public files

The home page says what Intuence Operating System is, what it does today and does not do yet, how it is made and how
to take part. Below that, and on the other pages, is the index of files.

- **Its words** are in `home_page` in `build.py`. Each claim is one that the repository's README,
  `docs/STATUS.md`, `docs/AUTHORSHIP.md`, `docs/ARCHITECTURE.md` or ADR-0009 makes. The three goals are the README's, from its
  section "Why Intuence Operating System", and each one's "Today" line is shortened from the README's:
  it leaves out some of what the README says is built, and adds nothing. When one of those changes,
  change the page with it: nothing checks that they agree.
- **Its figures** are read from the first table of `PROGRESS.md` at each build. If the table is not as
  `cargo xtask progress` writes it, the page gives no figures and links to `PROGRESS.md`.
- **Its name** is Intuence Operating System (owner items 519 to 522), with the Intuence wordmark and icon. Public pages used
  Arnava OS from 2026-12-02 (item 449). Records written before the rename (item 432; TASKS item 263)
  keep the earlier names, the rest of the repository carries the new ones, and the page says so.

## Design (TASKS item 357)

The owner asked on 2026-12-14 for the site to be made much better, with a current design. The pages are
still plain static files that this tool writes, with nothing to install and nothing run in the reader's
browser.

- **One stylesheet, the site's own.** `STYLE` in `build.py` is published as `site-<hash>.css`, named by
  the first ten hex digits of its SHA-256, so a changed stylesheet is a new file and no reader mixes an old
  one with new pages. It is hand-written CSS with the system's own fonts.
- **Nothing from anywhere else.** No page loads a script, a font, an image or a stylesheet from another
  address, and none holds a script, an inline style or a form. There is no analytics and no tracker
  (CLAUDE.md §61). Links to GitHub are ordinary links, which the reader chooses to follow.
- **Links that hold at any address** (TASKS item 344). A page names its stylesheet, its icon, its images and
  the other pages by the way from itself, such as `../../tree/docs/`. So the site looks right at a domain's
  root and below a folder alike. The canonical addresses, `og:url`, `og:image`, the sitemap's addresses and
  the one in `robots.txt` have to be full ones, and come from `BASE_URL`. The page for a wrong address is
  served at any depth, where no such way holds. The site is at the root of its own domain, so that page names
  everything from there, such as `/#files`. Below a folder it would have neither its style nor its links.
- **The architecture diagrams** (TASKS item 377) are `docs/assets/architecture-layers.svg` and
  `docs/assets/architecture-startup.svg`, published as the repository has them and kept nowhere else:
  `files.json` names them beside the brand's two images. The home page shows both, with their alt text,
  under "Architecture", and links to `docs/ARCHITECTURE.md`. A reader can open an SVG on its own,
  where no page's policy reaches, so `build.py` refuses one that holds a script, an event handler,
  foreign markup, or a reference to anything but itself.
- **A policy in each page.** The first element after the charset is a Content Security Policy: `default-src
  'none'`, with the stylesheet and images allowed from the site alone. GitHub Pages sets no response
  header of the site's choosing, so the policy is a `meta` element. A policy given that way cannot carry
  `frame-ancestors`, `report-uri` or `sandbox` (CSP Level 3, "The `meta` element"), so the site cannot
  forbid another page from framing it: a named limit. The pages hold nothing to click that changes
  anything.
- **Light and dark.** The colours are `LIGHT`, `DARK` and `ON_BRAND` in `build.py`, and the reader's
  own setting chooses the scheme. A test computes the contrast of every pair `pairs` gives, by WCAG 2.2's
  formula: at least 4.5 to 1 for text, and 3 to 1 for the focus ring. The brand's blue is `#2804FB` and
  its cream `#FFF8A6`.
- **The hero's lower edge, in the light scheme** (owner item 568; TASKS item 377): the wave under the blue is pure
  black, `#000000`, and a pure-black band as tall as the wave runs on below it to the top of "Status". Both sit in
  the hero's own bottom padding, so nothing below moves; nothing is written on them, and they are not printed. The
  dark scheme keeps its wave in the page's colour. A test holds all of this.
- **Motion only when asked for.** Page transitions, the cards' rise as they scroll into view, hover
  movement and smooth scrolling all sit inside `prefers-reduced-motion: no-preference`, and a test holds
  that. A browser without those features shows the page without them.
- **Finding your way.** A file's page and a folder's page each begin with the way down to it, every
  folder above being a link. A file's page gives its line count and size.
- **A budget for the home page:** 100 KiB for its HTML, the stylesheet and its images together,
  before compression, and 20 KiB for the stylesheet alone. Each build prints the home page's weight. A
  build over the budget says so in a warning and still publishes, as a file that grew too large does.
  Measured on 2026-12-14 at `dc22ec21`: 72,468 bytes (HTML 15,006, stylesheet 11,028, the wordmark
  43,567 and the icon 2,867).
  With the architecture diagrams (TASKS item 377), built on 2026-12-17 from this item's commit, with the light
  scheme's black band: 91,244 bytes (HTML 17,396, stylesheet 11,436, the wordmark 43,567, the icon 2,867, and the diagrams
  10,643 and 5,335).
- **Seen, not measured by a tool:** the pages were looked at in one browser engine (Chromium, in the
  Claude desktop app's browser pane) at 1280 and 375 CSS pixels wide, in both colour schemes. No screen
  reader and no other browser was tried, and no person has reviewed the design.

Task `PUBLIC-INDEX-2026-11-24`: make the public repository's appropriate files
available as linked static HTML with an XML sitemap, at
<https://intuence.systems/> (TASKS item 344). The repository owner requested this
implementation and Pages/Search Console configuration on 2026-11-24.
This host-only publishing tool changes no OS format, runtime dependency, release
version or requirement-completion claim.

## Publication contract

- `files.json` is the reviewed publication allowlist. New files are **not**
  automatically approved. Existing approved files update on pushes to `main`;
  deleted files disappear from a fresh artifact.
- Only regular committed blobs in `HEAD` are read, through Git. Untracked and
  ignored files, local modifications, symlinks, submodules and Git history are
  never published. No source file is run or included as active HTML.
- A type/path policy excludes environment and credential files, hidden local
  directories, key material, raw hardware logs, binary archives and cryptographic
  vector data. A content check refuses recognizable credentials and private-key
  encodings, binary/control characters and LFS pointers.
- An approved file over 2 MiB does not stop the site. Its page says that it is too large to show, and
  links to its plain text on GitHub at the same revision. `docs/engineering/TASKS.md` passed 2 MiB on
  2026-12-04, and until this rule existed the whole site stayed at the revision before it.
- Four images are published, and `files.json` names the committed file of each: the wordmark, the tab
  icon and the two architecture diagrams. Each must be a regular file, at most 256 KiB, and begin with its own format's bytes.
- The allowlist and filters reduce risk; pattern matching cannot prove that text
  has no secret. Review approved content changes before merging. A refusal stops
  deployment; it does not remove the previously published site. If a secret was
  already public, revoke it and remove it from both GitHub and Pages; do not rely
  on robots rules or a sitemap omission to conceal it.
- The build and the deployment both check current repository visibility through
  GitHub's **unauthenticated** API. If a shared runner receives HTTP 403 or 429,
  it instead checks GitHub's anonymous repository page: HTTP 200 at the exact
  repository URL and unique head metadata naming this repository and marking it
  public are all required. No token is used. Private repositories, redirects,
  missing/duplicate/mismatched metadata and failed checks refuse publication.
  Before making this repository private, disable or
  unpublish Pages separately: skipping a workflow does not remove an older site.
- The artifact contains only generated HTML, the one generated stylesheet, its four images, a sitemap,
  `robots.txt` and `.nojekyll`. It never
  uploads the checkout. Pull requests test/build without Pages write permission;
  deployment runs only from `main`. Actions are pinned by commit. The deploy job
  alone receives `pages: write` and `id-token: write`; no account secret is used.

## Maintenance and verification

Run from the repository root:

```sh
python3 -m unittest discover -s developer-tools/public-index -p 'test_*.py' -v
python3 developer-tools/public-index/build.py --candidates
python3 developer-tools/public-index/build.py --output /tmp/intuence-public-site-new
```

`--candidates` lists eligible paths, **not permission to publish them**. Review
each proposed addition to `files.json`. The build uses the committed allowlist
and committed file contents, so commit changes on a branch before previewing.
The output directory must not exist. Python 3.10+ and Git are the only local
dependencies; no package installation is needed. Builds perform no source
compilation and require network access only to confirm public visibility.

Tests exercise the actual Git-blob reader and output: unlisted/untracked/local
files, symlinks, path restrictions, secrets, binary/oversize files, LFS pointers,
HTML injection, URL encoding, sitemap coverage, the site's address wherever a full one is needed, the
whole text of `robots.txt`, complete internal-link reachability,
old-artifact refusal, private/unknown repository checks, the four images and the refusal of any other or
of an SVG that could load or run something, the architecture diagrams on the home page,
the page of a file that is too large, the progress figures and the name. Two additional tests
exercise the shared-runner API-rate-limit fallback and its refusal cases. Five more hold the design:
that every page carries the policy first and loads only the site's own stylesheet, icon and images, with
no script, inline style, frame or form, even when a file's own text holds them; that the stylesheet names
no other address, keeps to its size, and moves only for a reader who has not asked for less motion; the
contrast of every pair of colours, with a control that fails; the way down to a file and a folder, with
names escaped; and the home page's weight, with a build over its budget warned and still published. Three more
are TASKS item 344's. Two serve the built site on this computer alone, at 127.0.0.1, once at the root and once
below `/intuence/`. The first follows every link, stylesheet, icon and image from the home page, and asks for
wrong addresses at two depths, at the root alone, since the site is there. The second is its control: a site
with full addresses, which has to fail. The third is the control of the address check: a site built for either
of the two hosts it had before, or with one link to them, has to fail that check.

The Pages setting must use **GitHub Actions**. The existing CI and raw Markdown
`docs/` tree are preserved. The public-index workflow runs on every `main` push,
when manually dispatched, and in affected pull requests for validation. Its
publication list is explicit, rather than assuming every future file is safe.
Protect the `github-pages` environment so only `main` can deploy.

## Search Console and crawling

Use a URL-prefix property for <https://intuence.systems/>, verify
the homepage's `google-site-verification` tag, and submit `sitemap.xml` there.
The token in `files.json` is a public verification tag, not a login credential.
There is one and not two, since the earlier address only leads on to this one now.
Keep it in deployed HTML to retain verification. Do not try to verify ownership
of `github.com` or of another repository.

Every indexed page has an absolute self-canonical URL, a title, a description,
visible text and ordinary HTML links. There is no JavaScript requirement,
`noindex`, or snippet restriction on the content pages. The 404 page alone uses
`noindex` and is omitted from the sitemap. No artificial modification dates,
ranking claims, AI-specific markup or sitemap-ping requests are generated.

The site is at its host's root, so the build writes a `robots.txt` (TASKS item 344):
every path may be crawled, and it names the sitemap. Below `/intuence/`, where the
site was until then, such a file would not have controlled crawling, since one counts
only at the root of the host that serves it (RFC 9309). A wrong rule in it, such as
`Disallow: /`, would keep search engines from reading the site while every page looks
right, so a test holds its whole text. Check <https://intuence.systems/robots.txt> after
a deployment: a disallow rule or a server failure must be investigated. Submit the
sitemap in Search Console too.

Google decides which URLs to crawl, index, canonicalize and show. A sitemap and
an indexing request are hints. GitHub's own file URLs remain under GitHub's
crawling rules. AI Overviews and AI Mode require a page indexed in Google Search
and eligible for a snippet; there is no separate AI-index submission and no
guarantee of inclusion. A published source-file mirror may be treated as a
duplicate of GitHub or as low-value content. Clear, useful documentation is
more likely to help readers than an indiscriminate file dump.

## Provenance and evidence

Author: Codex, 2026-11-24, original host-side Python implementation with the
standard library; MIT OR Apache-2.0. The home page, the images, the figures and the rule for files
that are too large: Claude Opus 5.5 (the Founder session), 2026-12-04, on the owner's request to
update the site. No OS or third-party implementation source
was copied. No crate or shipping dependency was added. Acceptance: publication
boundary tests pass, the static link graph covers the sitemap, the Pages
deployment succeeds, and public HTTP responses contain the intended HTML and
sitemap. Search Console verification/submission is separate evidence from
actual indexing. No person has reviewed this implementation yet.

The design of 2026-12-14 (TASKS item 357): a Claude session (the Founder session), on the owner's
request. Original CSS and markup, written for this site from the standards below; no framework,
template or other site's stylesheet was copied, and no dependency was added. The header's mark is the
project's own icon (`assets/branding/intuence-icon.svg`), drawn as markup. No person has reviewed it.

The links that hold at any address, and their tests (TASKS item 344), 2026-12-30: a Claude session (lane
C2). Original code with the standard library alone. No source was copied, and no dependency was added. No
person has reviewed it.

The site's own domain, its `robots.txt` and the check of its address (TASKS item 344), 2027-01-02: the same
session. `robots.txt` and the check began in pull request 422, which another Claude session wrote. No source
was copied, and no dependency was added. No person has reviewed it.

The first Pages build and its retry on 2026-11-24 passed the eight original tests
but stopped at GitHub's anonymous API rate limit (HTTP 403). The fallback above
was added for that observed failure; all ten tests pass, including rejection of
private, missing, duplicate, redirected and mismatched page metadata. The public
metadata fields were inspected on GitHub's anonymous repository page that day.

Official documentation consulted on 2026-11-24:

- [GitHub Pages publishing sources](https://docs.github.com/en/pages/getting-started-with-github-pages/configuring-a-publishing-source-for-your-github-pages-site)
- [Custom Pages workflows](https://docs.github.com/en/pages/getting-started-with-github-pages/using-custom-workflows-with-github-pages)
- [Google sitemap construction/submission](https://developers.google.com/search/docs/crawling-indexing/sitemaps/build-sitemap)
- [Google robots.txt scope](https://developers.google.com/crawling/docs/robots-txt/robots-txt-spec)
- [Google AI features and websites](https://developers.google.com/search/docs/appearance/ai-features)

Consulted on 2026-12-13, for the move to the site's own domain (TASKS item 344):

- [Managing a custom domain for GitHub Pages](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/managing-a-custom-domain-for-your-github-pages-site):
  a site that a workflow of one's own publishes needs no `CNAME` file.
- [Verifying a custom domain for GitHub Pages](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/verifying-your-custom-domain-for-github-pages)
  and [HTTPS for GitHub Pages](https://docs.github.com/en/pages/getting-started-with-github-pages/securing-your-github-pages-site-with-https).

Consulted on 2026-12-14, for the design:

- [GitHub Pages limits](https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits):
  static files, a site of at most 1 GB, and no response headers of the site's choosing.
- [WCAG 2.2](https://www.w3.org/TR/WCAG22/) (W3C Recommendation, 12 December 2024): the definitions of
  relative luminance and contrast ratio, and success criteria 1.4.3 and 1.4.11.
- [Content Security Policy Level 3](https://www.w3.org/TR/CSP3/), "The `meta` element": what a policy
  delivered in the page can and cannot carry, and that it must come before what it governs.
