//! Op-owned decoded luma planes for running native row routes on derived-luma
//! sources (YUYV, packed color) under Rayon.
//!
//! Serial derived-luma routes decode rows into small rings as they stream.
//! Rings are sequential state, so when the automatic scheduler would run a
//! frame on Rayon an operation can instead decode the whole plane once, on the
//! row executor, into this reusable R8 frame and hand its rows to the native
//! route. The plane grows only when the source dimensions change.
//!
//! ```ignore
//! let decoded = self.derived_luma.decode(src_rows, RowExecutionWorkHint::Balanced)?;
//! let src_rows = self.derived_luma.rows_or(src_rows)?;
//! ```

use crate::{
    EidosError, EidosResult, FourCc, FrameLease, LumaPolicy, LumaRows, LumaSourceKind, allocate,
    luma_source,
    row_execution::{self, ExecutionSummary, RowExecutionWorkHint},
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// A reusable R8 frame holding the decoded luma of the last derived source.
#[derive(Default)]
pub struct DerivedLumaPlane {
    frame: Option<FrameLease>,
    /// Whether the last [`Self::decode`] filled the plane.
    active: bool,
}

impl DerivedLumaPlane {
    pub const fn new() -> Self {
        Self {
            frame: None,
            active: false,
        }
    }

    /// Whether `src` is a derived-luma source that the automatic scheduler
    /// would run on Rayon for the native route's work `hint`, so decoding it
    /// lets that route run in parallel. The decode is an extra pass over the
    /// frame: light routes pass [`RowExecutionWorkHint::LightNative`] so that
    /// where one core saturates memory (AArch64) they keep their serial
    /// derived-luma rings.
    pub fn applies(src: &LumaRows<'_>, hint: RowExecutionWorkHint) -> bool {
        matches!(
            src.kind(),
            LumaSourceKind::Yuyv | LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_)
        ) && row_execution::auto_prefers_rayon_with_hint(
            src.len(),
            src.width().saturating_mul(src.len()),
            hint,
        )
    }

    /// Decodes every row of `src` into the plane on the row executor when
    /// [`Self::applies`] holds, and returns that decode's executor (serial
    /// when nothing was decoded). [`Self::rows_or`] then yields the rows to
    /// read.
    pub fn decode(
        &mut self,
        src: &LumaRows<'_>,
        hint: RowExecutionWorkHint,
    ) -> EidosResult<ExecutionSummary> {
        self.decode_if(true, src, hint)
    }

    /// [`Self::decode`] for operations whose native route is parallel only
    /// in some configurations: nothing is decoded unless `wanted`.
    pub fn decode_if(
        &mut self,
        wanted: bool,
        src: &LumaRows<'_>,
        hint: RowExecutionWorkHint,
    ) -> EidosResult<ExecutionSummary> {
        self.active = false;
        if !wanted || !Self::applies(src, hint) {
            return Ok(ExecutionSummary::serial());
        }
        self.copy(src)
    }

    /// Copies (decoding if derived) every row of `src` into the plane on the
    /// row executor, whatever its kind; in-place operations use this to keep
    /// the source rows their windows read.
    pub fn copy(&mut self, src: &LumaRows<'_>) -> EidosResult<ExecutionSummary> {
        self.active = false;
        let (width, height) = (src.width(), src.len());
        let reusable = self.frame.as_ref().is_some_and(|frame| {
            let descriptor = frame.descriptor();
            descriptor.width as usize == width && descriptor.height as usize == height
        });
        if !reusable {
            self.frame = None;
            self.frame = Some(allocate(FourCc::R8, dimension(width)?, dimension(height)?)?);
        }
        let frame = self
            .frame
            .as_mut()
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "derived luma plane is missing",
            })?;
        let report = row_execution::for_each_visible_row_mut(frame, 0, |y, dst| {
            src.row(y)?.copy_luma_to(dst).map(|_| ())
        })?;
        self.active = true;
        Ok(report.into())
    }

    /// The plane's rows when the last [`Self::decode`] or [`Self::copy`]
    /// filled it.
    pub fn rows(&self) -> EidosResult<Option<LumaRows<'_>>> {
        match (&self.frame, self.active) {
            (Some(frame), true) => Ok(Some(luma_source(frame, LumaPolicy::PreferNative)?.rows()?)),
            _ => Ok(None),
        }
    }

    /// The decoded plane's native rows when the last [`Self::decode`] filled
    /// it, otherwise `src`.
    pub fn rows_or<'a>(&'a self, src: LumaRows<'a>) -> EidosResult<LumaRows<'a>> {
        Ok(self.rows()?.unwrap_or(src))
    }

    /// Bytes the retained plane holds.
    pub fn capacity_bytes(&self) -> usize {
        self.frame.as_ref().map_or(0, |frame| {
            frame.planes().iter().map(|plane| plane.data().len()).sum()
        })
    }
}

fn dimension(value: usize) -> EidosResult<u32> {
    u32::try_from(value).map_err(|_| EidosError::InvalidFrameDescriptor {
        reason: "derived luma plane dimension exceeds u32",
    })
}
