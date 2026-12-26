//! Who writes a struct: the kernel, or a program (`docs/spec/VIDL.md` §4.2; owner item 583).
//!
//! What the kernel wrote may hold a value that a client's definition does not name, and the client
//! hands it over, marked as unknown. What a program wrote is checked strictly. The two read their
//! enum and bits fields into different Rust types, so a struct with such a field has one of the two
//! as its writer and never both. Nothing in a definition marks it: the generator works it out from
//! the methods of the library that declares the struct, and refuses a definition in which both
//! write it.

use std::rc::Rc;

use crate::model::{Library, Struct, Transport, Type};

/// What the C header and the reference say of a struct whose enum or bits fields the kernel wrote.
pub const REPORTED_FIELDS: &str = "The kernel writes it. An enum or bits field may hold a value that this definition does not name: treat it as not supported.";

/// The same of a system call's result `name`.
pub fn reported_result(name: &str) -> String {
    format!(
        "`{name}` may hold a value that this definition does not name: treat it as not supported."
    )
}

/// Every struct in `ty`, itself included. How deep structs nest is limited (§2).
fn structs_in(ty: &Type, found: &mut Vec<Rc<Struct>>) {
    match ty {
        Type::Struct(s) => {
            found.push(s.clone());
            for field in &s.fields {
                structs_in(&field.ty, found);
            }
        }
        Type::Array(elem, _) | Type::Vector(elem, _) => structs_in(elem, found),
        _ => {}
    }
}

/// Whether `ty` is an enum, a bits, or an array of them.
pub fn holds_names(ty: &Type) -> bool {
    match ty {
        Type::Enum(_) | Type::Bits(_) => true,
        Type::Array(elem, _) => holds_names(elem),
        _ => false,
    }
}

/// Whether a field of `s` itself is an enum or a bits, or an array of them. A struct inside it
/// answers for its own fields.
fn has_names(s: &Struct) -> bool {
    s.fields.iter().any(|field| holds_names(&field.ty))
}

/// Whether the kernel writes the struct `name` of `library`: in a `syscall` library, each one that
/// is in no parameter of its methods. One that no method names, such as an entry of the start
/// record, is the kernel's as well.
pub fn kernel_writes(library: &Library, name: &str) -> bool {
    library.transport == Transport::Syscall
        && !library
            .interfaces
            .iter()
            .flat_map(|interface| &interface.methods)
            .flat_map(|method| &method.params)
            .any(|param| {
                let mut found = Vec::new();
                structs_in(&param.ty, &mut found);
                found
                    .iter()
                    .any(|s| s.library == library.name && s.name == name)
            })
}

/// Whether the struct `s` of `library` hands over unknown values.
pub fn reported_struct(library: &Library, s: &Struct) -> bool {
    has_names(s) && kernel_writes(library, &s.name)
}

/// A struct that is used against its direction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mixed {
    /// The library that declares it.
    pub library: String,
    /// Its name there.
    pub name: String,
    /// What uses it so: a method, or a struct that the kernel writes.
    pub user: String,
}

/// The first struct with an enum or bits field that `library` uses against its direction: one that
/// the kernel writes in a parameter or in a channel message, or one that programs write in the
/// result of a system call or inside a struct that the kernel writes. `earlier` holds the libraries
/// that this one can use.
pub fn mixed(library: &Library, earlier: &[Library]) -> Option<Mixed> {
    let the_kernels_own = |s: &Struct| {
        if s.library == library.name {
            kernel_writes(library, &s.name)
        } else {
            earlier
                .iter()
                .find(|other| other.name == s.library)
                .is_some_and(|other| kernel_writes(other, &s.name))
        }
    };
    let against = |ty: &Type, from_the_kernel: bool, user: &str| {
        let mut found = Vec::new();
        structs_in(ty, &mut found);
        found
            .iter()
            .find(|s| has_names(s) && the_kernels_own(s) != from_the_kernel)
            .map(|s| Mixed {
                library: s.library.clone(),
                name: s.name.clone(),
                user: user.to_string(),
            })
    };
    let system_calls = library.transport == Transport::Syscall;
    for method in library.interfaces.iter().flat_map(|i| &i.methods) {
        for param in &method.params {
            if let Some(mixed) = against(&param.ty, false, &method.name) {
                return Some(mixed);
            }
        }
        for result in &method.returns {
            if let Some(mixed) = against(&result.ty, system_calls, &method.name) {
                return Some(mixed);
            }
        }
    }
    // A struct that the kernel writes and that no method names, with all that is inside it.
    library
        .structs
        .iter()
        .filter(|s| kernel_writes(library, &s.name))
        .find_map(|s| against(&Type::Struct(s.clone()), true, &s.name))
}
