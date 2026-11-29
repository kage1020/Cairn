- *(redstone)* `E_ATTENUATION_LIMIT` for an input no buffer repeater lifts names the input and the
  signal it reads, the strength it reads and needs, where the signal last starts and at what
  strength, and the blocks of dust it runs over from there, and says they are more than 15 only
  where they are: a `counter` input that needs 14, three blocks of dust past a buffer repeater, was
  reported as dust running past 15 blocks. Its fix offers moving a sensor that drives the signal
  nearer the input or lining it up with it, and keeps a wider struct or a deeper `void`, the only
  option it offers where a cell drives the signal.
