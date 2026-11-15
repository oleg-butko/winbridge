//! Two explicit original Desktop dispositions; serialized observations cannot
//! construct either. Legacy isolated callers are separately gated by admission.
use crate::{
    artifact::Pinned,
    desktop_driver::{DesktopQuiescence, DesktopReplacementCustody},
    desktop_headless::{HeadlessDesktop, HeadlessReplacementCustody},
    installed_set::PinnedInstalledSet,
    journal::{UpdateAuthority, UpdateJournal},
    runtime_replacement::RuntimeReplacementPermit,
    shutdown::{ShutdownExitGuard, ShutdownIntent},
};
use winbridge_platform::desktop_launch_gate::DesktopLaunchGate;
use winbridge_protocol::update::SupervisorRecord;
type Result<T> = std::result::Result<T, String>;

pub(crate) enum DesktopDisposition {
    Exited(Box<DesktopQuiescence>),
    Headless(Box<HeadlessDesktop>),
}
pub(crate) enum ReplacementDesktopCustody {
    Exited(Box<DesktopReplacementCustody>),
    Headless(Box<HeadlessReplacementCustody>),
}
impl DesktopDisposition {
    pub(crate) fn is_headless(&self) -> bool {
        matches!(self, Self::Headless(_))
    }
    pub(crate) fn require_physical(&self) -> Result<()> {
        match self {
            Self::Exited(gui) => gui.require_physical(),
            Self::Headless(no_gui) => no_gui.require_physical(),
        }
    }
    pub(crate) fn require_current(
        &self,
        journal: &mut UpdateJournal,
        owner: &UpdateAuthority,
    ) -> Result<()> {
        match self {
            Self::Exited(gui) => gui.require_current(journal, owner),
            Self::Headless(no_gui) => no_gui.require_current(journal, owner),
        }
    }
    pub(crate) fn require_replacement(
        &self,
        journal: &UpdateJournal,
        owner: &UpdateAuthority,
        supervisor: &SupervisorRecord,
        original: &ShutdownExitGuard,
        permit: &RuntimeReplacementPermit,
    ) -> Result<()> {
        match self {
            Self::Exited(gui) => {
                gui.require_replacement(journal, owner, supervisor, original, permit)
            }
            Self::Headless(no_gui) => {
                no_gui.require_replacement(journal, owner, supervisor, original, permit)
            }
        }
    }
    pub(crate) fn into_replacement_parts(
        self,
        shutdown: &ShutdownIntent,
    ) -> (
        ReplacementDesktopCustody,
        PinnedInstalledSet,
        Option<Pinned>,
    ) {
        match self {
            Self::Exited(gui) => {
                let (custody, installed, image) = gui.into_replacement_parts(shutdown);
                (
                    ReplacementDesktopCustody::Exited(Box::new(custody)),
                    installed,
                    Some(image),
                )
            }
            Self::Headless(no_gui) => {
                let (custody, installed) = no_gui.into_replacement_parts(shutdown);
                (
                    ReplacementDesktopCustody::Headless(Box::new(custody)),
                    installed,
                    None,
                )
            }
        }
    }
}
impl ReplacementDesktopCustody {
    pub(crate) fn launch_gate(&self) -> Result<&DesktopLaunchGate> {
        match self {
            Self::Exited(gui) => gui.launch_gate(),
            Self::Headless(no_gui) => Ok(no_gui.gate()),
        }
    }
    pub(crate) fn require(&self, shutdown: &ShutdownIntent) -> Result<()> {
        match self {
            Self::Exited(gui) => gui.require(shutdown),
            Self::Headless(no_gui) => no_gui.require(shutdown),
        }
    }
}
