- *(core)* `E_MISSING_MATERIAL` on a `block_display` or a `hologram` says it "shows nothing" rather
  than "paints nothing", since neither paints a block, and `spec/lint` "Materials and targets" names
  the two among the members it is raised for.
