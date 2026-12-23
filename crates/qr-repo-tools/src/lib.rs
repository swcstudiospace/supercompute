//! qr-repo-tools — repository text-transformation and verification tools.
//!
//! Rust rewrite of five Julia TOOL scripts:
//!
//! | Julia source | Module |
//! |---|---|
//! | `010_prompt-patterns/update_readme.jl` | [`update_readme`] |
//! | `010_prompt-patterns/update_to_programmer.jl` | [`update_to_programmer`] |
//! | `010_prompt-patterns/verify_programmer_transformation.jl` | [`verify_programmer`] |
//! | `010_template-patterns/fix_julia_syntax.jl` | [`fix_julia_syntax`] |
//! | `010_template-patterns/verify_julia_conversion.jl` | [`verify_julia_conversion`] |
//!
//! Each script becomes a pure content transformation or a typed directory
//! report, plus a thin file wrapper matching the script's behaviour. The
//! Julia sources use regexes throughout; this crate is dependency-free, so
//! the patterns are implemented by the hand-rolled matchers in
//! [`textutil`], which cover exactly the pattern shapes the sources use.

pub mod fix_julia_syntax;
pub mod textutil;
pub mod update_readme;
pub mod update_to_programmer;
pub mod verify_julia_conversion;
pub mod verify_programmer;

pub use fix_julia_syntax::fix_julia_syntax;
pub use update_readme::update_readme_content;
pub use update_to_programmer::transform_to_programmer;
pub use verify_julia_conversion::{verify_conversion, ConversionReport};
pub use verify_programmer::{verify_directory, VerificationReport};
