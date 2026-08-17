use crate::customize::Customize;
use crate::emitter::rust::rel_path::RustRelativePath;

pub(crate) struct FileAndMod {
  pub file:         String,
  pub relative_mod: RustRelativePath,
  pub customize:    Customize,
}
