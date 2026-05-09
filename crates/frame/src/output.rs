pub enum Output<'a, T> {
    Borrowed(&'a mut T),
    Allocated(T),
}

impl<T> AsMut<T> for Output<'_, T> {
    fn as_mut(&mut self) -> &mut T {
        match self {
            Self::Borrowed(value) => value,
            Self::Allocated(value) => value,
        }
    }
}

impl<T> Output<'_, T> {
    pub fn into_allocated(self) -> Option<T> {
        match self {
            Self::Borrowed(_) => None,
            Self::Allocated(value) => Some(value),
        }
    }
}
