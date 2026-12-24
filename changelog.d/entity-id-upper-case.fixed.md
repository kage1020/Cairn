- *(core)* An entity, item or enchantment id the game cannot have is refused at its value: one of
  the `minecraft` namespace with an upper-case letter, such as `type=Cat` or
  `minecraft:Text_Display`, at any target, and one of another namespace, such as `mymod:Golem`, in
  a Java build. `check` passed them and the game dropped what they named when it placed the
  structure. `TargetRegistry::admits_id` and `EditionTables::admits_id` answer the second.
