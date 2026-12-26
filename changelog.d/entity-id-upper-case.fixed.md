- *(core)* An entity, item or enchantment id the game cannot have is refused at its value: one of
  the `minecraft` namespace with an upper-case letter, such as `type=Cat` or
  `minecraft:Text_Display`, at any target, with the lower-cased id offered, and one of another
  namespace, such as `mymod:Golem`, in a Java build, with the `@edition bedrock` guard that keeps
  it. `check` passed them and the game dropped what they named when it placed the structure.
  `TargetRegistry::inadmissible_id` and `EditionTables::inadmissible_id` answer the second, and
  `PackView::standing_for` has a view refuse only what none of several editions can have.
