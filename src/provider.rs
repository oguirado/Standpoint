//! Negotiated authority for an externally supervised GUI surface.
use crate::{Result, atspi, require};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, path::PathBuf};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Surface {
    pub display: String,
    pub xauthority: PathBuf,
    pub xid: u32,
    pub pid: u32,
    pub start_time: u64,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Adapter {
    X11Atspi,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    Attach,
    PackedRgb,
    ObserveCheckbox,
    ToggleWithEffect,
    Detach,
    HumanTakeover,
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "adapter", rename_all = "snake_case", deny_unknown_fields)]
pub enum Registration {
    X11Atspi {
        surface: Surface,
        ax: atspi::Registration,
        required: BTreeSet<Capability>,
    },
}

impl Registration {
    pub(crate) fn run(&self) -> &str {
        let Self::X11Atspi { ax, .. } = self;
        &ax.run
    }

    pub(crate) fn surface(&self) -> &Surface {
        let Self::X11Atspi { surface, .. } = self;
        surface
    }
}

#[derive(Serialize)]
pub(crate) struct Agreement {
    adapter: Adapter,
    offered: BTreeSet<Capability>,
    negotiated: BTreeSet<Capability>,
}

impl Agreement {
    pub(crate) fn new(required: BTreeSet<Capability>) -> Result<Self> {
        use Capability::*;
        let offered =
            BTreeSet::from([Attach, PackedRgb, ObserveCheckbox, ToggleWithEffect, Detach]);
        require(required.is_subset(&offered), "unsupported_capability")?;
        let mut negotiated = required;
        negotiated.extend([Attach, Detach]);
        if negotiated.contains(&ToggleWithEffect) {
            negotiated.insert(ObserveCheckbox);
        }
        Ok(Self {
            adapter: Adapter::X11Atspi,
            offered,
            negotiated,
        })
    }

    pub(crate) fn check_action(&mut self, actionable: bool) -> Result<()> {
        if !actionable {
            self.offered.remove(&Capability::ToggleWithEffect);
            require(
                !self.allows(Capability::ToggleWithEffect),
                "unsupported_capability",
            )?;
        }
        Ok(())
    }

    pub(crate) fn allows(&self, capability: Capability) -> bool {
        self.negotiated.contains(&capability)
    }
}
