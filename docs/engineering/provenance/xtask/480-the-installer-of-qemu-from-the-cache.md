# TASKS item 480: the Windows test of the package takes QEMU's installer from GitHub's cache

- **Files:** `.github/ci/install-qemu-windows.sh`: the file from the cache, or else from its site, and both digests on both ways;
  `.github/workflows/package.yml`: two steps of the job `windows`, and a sentence of the file's head;
  `developer-tools/xtask/src/package_test/installer.rs`: new, the tests of both; `developer-tools/xtask/src/package_test.rs`: the module;
  `developer-tools/xtask/src/merge_rule/fixed.rs`: the script's line in `SCRIPTS`
- **Authoring agent or contributor:** the coordinating session (Claude Opus 5.6), 2026-12-31
- **Applicable specifications:** none. GitHub's own descriptions of `actions/cache/restore` and `actions/cache/save`, read at their version
  6.1.0 on 2026-12-31
- **Architecture decision:** the Founder session's, 2026-12-31 (owner items 440 and 615): the cache in place of a longer limit
- **Source dependencies:** unchanged. One action more in one workflow: GitHub's own `actions/cache`, version 6.1.0 of 2026-06-26, MIT, pinned to
  the commit `55cc8345863c7cc4c66a329aec7e433d2d1c52a9`
- **Toolchain requirements:** unchanged
- **Code review:** the Founder session (an AI session) reads each changed line of the workflow and the script before the push. No person has
  reviewed it
- **Licensing status:** unchanged. The installer is QEMU's, made by Stefan Weil (GPL 2). It is kept in GitHub's cache for this repository and in
  nothing that the project publishes
- **Test evidence:** four host tests, and nine planted faults, each caught by the tests named beforehand, on one Mac, 2026-12-31. All of
  xtask's tests passed
- **Known external firmware/data dependencies:** the same file as before, with the same two published digests
- **Open-source references consulted (§3):** none

## Narrative

The Windows job of "Test the package" fetches a file of 199 MB from one volunteer's site in each run. On 2026-12-31 the site became slow, and
in one pull request the limit of 15 minutes cut the file off at 95.8 percent. A longer limit would only have asked more of the site.

**The file stands in the cache by its name and its SHA-512.** The job asks the cache first. The script then looks whether the file is there, and
fetches it only if it isn't. The size and both digests are checked at the same lines, wherever the file came from, before it runs. A file that
fails them ends the job, and nothing is fetched in its place: a cache with a wrong file is something that somebody has to look at.

**Only `main` writes the cache,** and only once the script has passed. A pull request reads it and leaves nothing there.

**The tests run the script itself,** by bash, with functions in the place of `curl` and of the programs that look at a file. The made-up installer
says which size and which digests it has. So no test asks the network. One test holds the three steps of the workflow word for word, by the
script's own name and digest, and that no other step of any workflow uses a cache.

**What this doesn't show.** The tests don't show that the real programs work out a digest rightly: the job on Windows does that, each time. Nor do
they show that the cache keeps the file and gives it back. The first run on `main` after this landed writes it, and the next one shows whether it
comes from there.
