use bin_prot::{BinRead, BinWrite, Full, ReadError, Reader, Writer};

use crate::{Span, Time};

impl BinWrite for Time {
    fn size(&self) -> usize {
        self.unix_ns().size()
    }

    fn write(&self, w: &mut Writer<'_>) -> Result<(), Full> {
        self.unix_ns().write(w)
    }
}

impl BinRead<'_> for Time {
    fn read(r: &mut Reader<'_>) -> Result<Self, ReadError> {
        i64::read(r).map(Time::from_unix_ns)
    }
}

impl BinWrite for Span {
    fn size(&self) -> usize {
        self.ns().size()
    }

    fn write(&self, w: &mut Writer<'_>) -> Result<(), Full> {
        self.ns().write(w)
    }
}

impl BinRead<'_> for Span {
    fn read(r: &mut Reader<'_>) -> Result<Self, ReadError> {
        i64::read(r).map(Span::nanoseconds)
    }
}
