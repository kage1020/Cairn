//! Sources the build's unit tests share.

/// A dispenser Java refuses because its lever powers only the cell above it, and Bedrock for the
/// lever no route reaches.
pub(super) const DISPENSER: &str = "theme t:\n  slot wall -> @cobblestone\n\nstruct s size=7x5\n  \
                                    floor mat_slot=wall\n  walls mat_slot=wall height=4\n  \
                                    roof kind=flat mat_slot=wall overhang=1\n  \
                                    dispenser id=p at=inside.back offset=2 y=1 fired_by=sig.p\n  \
                                    lever id=sw at=inside.back offset=2 y=3 -> sig.a\n  \
                                    logic sig.p = not sig.a\n  circuit region=floor void=4\n";
