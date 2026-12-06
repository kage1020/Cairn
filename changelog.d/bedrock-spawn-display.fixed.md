- *(core)* A `spawn` whose `type=` names an entity its edition's pack lists as lacking, as
  `spawn type=text_display` in a Bedrock build, is `E_PARITY_UNSUPPORTED` at its line, as the
  `text_display` keyword is, with a further note that asks for an `@edition java` guard, where
  `cairn compile` wrote an entity the game drops. `cairn check` with no edition weighs such a spawn
  by each edition apart.
- *(formats)* The Bedrock writer refuses an entity whose id the Bedrock pack lists as lacking, such
  as a display entity, whichever line placed it.
