use truetype::Tag;

use crate::tape::Read;
use crate::{Parser, Result};

/// A font file.
pub struct File {
    /// The parsers of the fonts.
    pub fonts: Vec<Parser>,
}

impl File {
    /// Read a file.
    pub fn read<T: crate::tape::Read>(tape: &mut T) -> Result<File> {
        if &Read::peek::<Tag>(tape)?.0 == b"ttcf" {
            raise!("found a TrueType collection, which is not supported yet");
        }
        Ok(File {
            fonts: vec![Parser::read(tape)?],
        })
    }
}

dereference! { File::fonts => [Parser] }
