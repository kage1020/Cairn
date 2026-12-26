- *(core)* `@intended_targets` drops a repeated version by looking its label up rather than comparing
  it with every label before it, so a list of 8,000 distinct versions no longer takes seconds on
  each check
