use std::borrow::Cow;

use rustc_serialize::ContextOrd;
#[cfg(feature = "nightly")]
use {
    rustc_macros::{Decodable_NoContext, Encodable_NoContext, StableHash},
    rustc_span::{Symbol, sym},
};

/// Crate type, as specified by `#![crate_type]`
#[derive(Copy, Clone, Debug, Hash, PartialEq, Default, PartialOrd, Eq, Ord)]
#[cfg_attr(feature = "nightly", derive(StableHash, Encodable_NoContext, Decodable_NoContext))]
pub enum CrateType {
    /// `#![crate_type = "bin"]`
    Executable,
    /// `#![crate_type = "dylib"]`
    Dylib,
    /// `#![crate_type = "rlib"]` or `#![crate_type = "lib"]`
    #[default]
    Rlib,
    /// `#![crate_type = "staticlib"]`
    StaticLib,
    /// `#![crate_type = "cdylib"]`
    Cdylib,
    /// `#![crate_type = "proc-macro"]`
    ProcMacro,
    /// `#![crate_type = "sdylib"]`
    // Unstable; feature(export_stable)
    Sdylib,
}

impl<Ctx> ContextOrd<Ctx> for CrateType {
    fn stable_cmp_with_context(_context: Ctx) -> impl FnMut(&Self, &Self) -> std::cmp::Ordering {
        <Self as Ord>::cmp
    }
}

#[cfg(feature = "nightly")]
impl CrateType {
    /// Pairs of each `#[crate_type] = "..."` value and the crate type it resolves to
    pub fn all() -> &'static [(Symbol, Self)] {
        debug_assert_eq!(CrateType::default(), CrateType::Rlib);
        &[
            (sym::lib, CrateType::Rlib),
            (sym::rlib, CrateType::Rlib),
            (sym::dylib, CrateType::Dylib),
            (sym::cdylib, CrateType::Cdylib),
            (sym::staticlib, CrateType::StaticLib),
            (sym::proc_dash_macro, CrateType::ProcMacro),
            (sym::bin, CrateType::Executable),
            (sym::sdylib, CrateType::Sdylib),
        ]
    }

    /// Same as [`CrateType::all`], but does not include unstable options.
    /// Used for diagnostics.
    pub fn all_stable() -> &'static [(Symbol, Self)] {
        debug_assert_eq!(CrateType::default(), CrateType::Rlib);
        &[
            (sym::lib, CrateType::Rlib),
            (sym::rlib, CrateType::Rlib),
            (sym::dylib, CrateType::Dylib),
            (sym::cdylib, CrateType::Cdylib),
            (sym::staticlib, CrateType::StaticLib),
            (sym::proc_dash_macro, CrateType::ProcMacro),
            (sym::bin, CrateType::Executable),
        ]
    }
}

#[cfg(feature = "nightly")]
impl TryFrom<Symbol> for CrateType {
    type Error = ();

    fn try_from(value: Symbol) -> Result<Self, Self::Error> {
        Ok(match value {
            sym::bin => CrateType::Executable,
            sym::dylib => CrateType::Dylib,
            sym::staticlib => CrateType::StaticLib,
            sym::cdylib => CrateType::Cdylib,
            sym::rlib => CrateType::Rlib,
            sym::lib => CrateType::default(),
            sym::proc_dash_macro => CrateType::ProcMacro,
            sym::sdylib => CrateType::Sdylib,
            _ => return Err(()),
        })
    }
}

impl std::fmt::Display for CrateType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            CrateType::Executable => "bin".fmt(f),
            CrateType::Dylib => "dylib".fmt(f),
            CrateType::Rlib => "rlib".fmt(f),
            CrateType::StaticLib => "staticlib".fmt(f),
            CrateType::Cdylib => "cdylib".fmt(f),
            CrateType::ProcMacro => "proc-macro".fmt(f),
            CrateType::Sdylib => "sdylib".fmt(f),
        }
    }
}

#[cfg(feature = "nightly")]
impl rustc_error_messages::IntoDiagArg for CrateType {
    fn full_string(self) -> rustc_error_messages::DiagArgValue {
        self.to_string().full_string()
    }
}

#[derive(Clone, Debug, Hash)]
#[cfg_attr(feature = "nightly", derive(StableHash, Encodable_NoContext, Decodable_NoContext))]
pub enum CrateTypes {
    /// `#![crate_type = "bin"]`
    Executable,
    /// `#![crate_type = "proc-macro"]`
    ProcMacro,
    /// `#![crate_type = "sdylib"]`
    // Unstable; feature(export_stable)
    Sdylib,

    Lib(Vec<LibCrateType>),
}

#[derive(Copy, Clone, Debug, Hash, PartialEq, PartialOrd, Eq, Ord)]
#[cfg_attr(feature = "nightly", derive(StableHash, Encodable_NoContext, Decodable_NoContext))]
pub enum LibCrateType {
    /// `#![crate_type = "dylib"]`
    Dylib,
    /// `#![crate_type = "rlib"]` or `#![crate_type = "lib"]`
    Rlib,
    /// `#![crate_type = "staticlib"]`
    StaticLib,
    /// `#![crate_type = "cdylib"]`
    Cdylib,
}

impl CrateTypes {
    pub fn to_list(&self) -> Cow<'static, [CrateType]> {
        match self {
            CrateTypes::Executable => (&[CrateType::Executable]).into(),
            CrateTypes::ProcMacro => (&[CrateType::ProcMacro]).into(),
            CrateTypes::Sdylib => (&[CrateType::Sdylib]).into(),
            CrateTypes::Lib(crate_types) => crate_types
                .iter()
                .map(|crate_type| match crate_type {
                    LibCrateType::Dylib => CrateType::Dylib,
                    LibCrateType::Rlib => CrateType::Rlib,
                    LibCrateType::StaticLib => CrateType::StaticLib,
                    LibCrateType::Cdylib => CrateType::Cdylib,
                })
                .collect(),
        }
    }

    pub fn only_rlib(&self) -> bool {
        match self {
            CrateTypes::Executable | CrateTypes::ProcMacro | CrateTypes::Sdylib => false,
            CrateTypes::Lib(tys) => tys.iter().all(|ty| *ty == LibCrateType::Rlib),
        }
    }

    pub fn any_rlib(&self) -> bool {
        match self {
            CrateTypes::Executable | CrateTypes::ProcMacro | CrateTypes::Sdylib => false,
            CrateTypes::Lib(tys) => tys.iter().any(|ty| *ty == LibCrateType::Rlib),
        }
    }

    pub fn never_linked(&self) -> bool {
        match self {
            CrateTypes::Executable | CrateTypes::ProcMacro | CrateTypes::Sdylib => false,
            CrateTypes::Lib(tys) => tys.iter().all(|ty| match ty {
                LibCrateType::Rlib | LibCrateType::StaticLib => true,
                LibCrateType::Dylib | LibCrateType::Cdylib => false,
            }),
        }
    }

    pub fn any_has_metadata(&self) -> bool {
        match self {
            CrateTypes::Executable | CrateTypes::Sdylib => false,
            CrateTypes::ProcMacro => true,
            CrateTypes::Lib(tys) => tys.iter().any(|ty| match ty {
                LibCrateType::Dylib | LibCrateType::Rlib => true,
                LibCrateType::StaticLib | LibCrateType::Cdylib => false,
            }),
        }
    }
}
