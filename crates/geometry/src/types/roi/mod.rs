use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoiDescriptor {
    pub rect: RectI,
    pub origin: PointI,
}
impl RoiDescriptor {
    pub fn new(rect: RectI) -> EidosResult<Self> {
        rect.to_frame_roi()?;
        Ok(Self {
            rect,
            origin: PointI {
                x: rect.x,
                y: rect.y,
            },
        })
    }

    pub fn view<'a>(self, frame: &'a FrameLease) -> EidosResult<FrameRoiView<'a>> {
        roi_view(frame, self.rect.to_frame_roi()?)
    }
}
