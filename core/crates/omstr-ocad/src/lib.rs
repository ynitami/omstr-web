mod byte_reader;
mod color;
mod file;
mod parameter_value;
mod scale_parameters;
mod structures;
mod symbol_hiding;
mod writer;

pub use byte_reader::{decode_single_byte, decode_utf16, OcadReadError};
pub use color::{Cmyk, OcadColor};
pub use file::{OcadDiagnostic, OcadFile, OcadParameterType, OcadRawParameterString, OcadRect};
pub use scale_parameters::OcadScaleParameters;
pub use structures::{
    OcadAreaSymbol, OcadCoordinate, OcadElementKind, OcadFileType, OcadHeader, OcadIndexEntry, OcadLineSymbol,
    OcadLineTextSymbol, OcadObject, OcadObjectStatus, OcadObjectType, OcadParameterString, OcadRectangleSymbol,
    OcadSymbol, OcadSymbolElement, OcadSymbolKind, OcadTextSymbol,
};
pub use writer::{OcadMapWriter, OcadMapWriterPlaced, OcadWriteError};
