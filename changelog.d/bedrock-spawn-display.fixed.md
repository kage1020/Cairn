- *(core)* A `spawn` whose `type=` names an entity the build's edition lacks, as
  `spawn type=text_display` in a Bedrock build, is `E_PARITY_UNSUPPORTED` at its line, as the
  `text_display` keyword is, with a further note that asks for an `@edition java` guard, where
  `cairn compile` wrote an entity the game drops. `cairn check` with no edition weighs such a spawn
  by each edition apart.
- *(formats)* The Bedrock writer refuses a spawned entity whose id is a display entity, whichever
  line placed it.
