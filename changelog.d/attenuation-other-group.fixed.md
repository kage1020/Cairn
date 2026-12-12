- *(redstone)* Delay insertion lays a buffer repeater for each part driving a net whose signal runs
  too weak, such as either output of a `mux`, where a repeater only the other part's signal reaches
  stood in the way. A larger struct no longer refuses with `E_ATTENUATION_LIMIT`, saying the signal
  leaves a buffer repeater at 0, what a smaller one lays.
