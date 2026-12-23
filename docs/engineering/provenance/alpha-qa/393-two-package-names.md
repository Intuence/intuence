# TASKS item 393: the README says that the ZIP file and its folder have two names

- **Files:** `README.md`: the paragraph on how a plant's package is told from a real one
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-22, from lane C2's plan of the same day
- **Applicable specifications:** none
- **Architecture decision:** the Founder session's rulings on the plan, 2026-12-22 (owner item 440). TASKS item 393's entry
  has them
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read it on 2026-12-22. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** words only: no check, test or outcome changed for this item. The product-name gate passed
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The README gave one form for the names of the package's ZIP file and of the folder in it. They are two now, and it gives
both. What it says of a plant's package still holds for each: the name carries a commit that is none of the project's. When
this item was built, both names also said that the package is not for publication. TASKS item 403 has the owner's decision
on those words.

The tool itself needed no change for the names: it takes the one folder that it finds in the ZIP file, and never makes that
folder's name from the ZIP file's.
