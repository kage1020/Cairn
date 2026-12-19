- *(formats)* `diff_blocks::Compared` gains `by_id_alone`, each block the source builds that the
  comparison reads by its Bedrock id alone, as the new `bedrock_structure::ReadByIdAlone`, so a
  struct literal of `Compared` no longer compiles without it.
