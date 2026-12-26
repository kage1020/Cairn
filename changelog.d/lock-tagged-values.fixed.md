- *(core)* The lock reader refuses a text field, `verified`, an edition, a mapping or a list under a
  tag of the document's own, as it already did a number: `verified: !foo true` read as verified, and
  `edition: !bedrock` as a Bedrock lock. `!<foo>` and a tag under a `%TAG` prefix count too. A value
  of another kind under one of YAML's own tags is refused as well, such as `verified: !!str false`
  or `mc_version: !!int 5`, and so is an unquoted number where text belongs, such as
  `mc_version: 26.3`, which every compile writes in quotes.
