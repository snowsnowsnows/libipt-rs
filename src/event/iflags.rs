use crate::error::{PtError, PtErrorCode};
use crate::event::Event;
use derive_more::Deref;
use libipt_sys::{pt_event_type_ptev_enabled, pt_event_type_ptev_iflags};
use std::fmt::{Debug, Formatter};

/// iflags was generated
#[derive(Clone, Copy, Deref)]
#[repr(transparent)]
pub struct IFlags {
    pub(super) event: Event,
}
impl IFlags {
    /// The address at which iflags was generated
    #[must_use]
    pub const fn ip(&self) -> u64 {
        unsafe { self.event.0.variant.iflags.ip }
    }
}

impl Debug for IFlags {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "IFlags {{")?;
        self.fmt_common_fields(f)?;
        write!(
            f,
            "ip: 0x{:x?} }}",
            self.ip()
        )
    }
}

impl TryFrom<Event> for IFlags {
    type Error = PtError;

    fn try_from(event: Event) -> Result<Self, Self::Error> {
        if event.0.type_ == pt_event_type_ptev_iflags {
            Ok(Self { event })
        } else {
            Err(PtErrorCode::Invalid.into())
        }
    }
}