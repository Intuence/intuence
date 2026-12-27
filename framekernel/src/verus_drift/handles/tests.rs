//! The handle table's drift test, and its controls: each control plants one kind of drift, in the
//! real code, the copy or a file a stub stands for, and must be found.

use super::*;

/// `text` with `from`, found exactly once, made `to`.
fn edited(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "{from:?}");
    text.replacen(from, to, 1)
}

/// Whether one of `problems` holds every one of `words`.
fn holds(problems: &[String], words: &[&str]) -> bool {
    problems.iter().any(|p| words.iter().all(|w| p.contains(w)))
}

/// The problems with the real code made `real`.
fn with_real(real: &str) -> Vec<String> {
    let [_, copy, abi, nospec] = files();
    drift(real, &copy, &abi, &nospec)
}

/// The problems with the copy made `copy`.
fn with_copy(copy: &str) -> Vec<String> {
    let [real, _, abi, nospec] = files();
    drift(&real, copy, &abi, &nospec)
}

/// Where a planted method of `impl<T> HandleTable<T>` goes: before `into_objects`.
const BEFORE_INTO_OBJECTS: &str = "    /// Every object the table holds,";

#[test]
fn the_copy_is_the_real_code() {
    let [real, copy, abi, nospec] = files();
    assert_eq!(drift(&real, &copy, &abi, &nospec), Vec::<String>::new());
}

/// Control: one token of a compared method.
#[test]
fn a_changed_token_in_a_compared_method_is_found() {
    let [real, ..] = files();
    let found = with_real(&edited(
        &real,
        "        self.live += 1;",
        "        self.live += 2;",
    ));
    assert!(holds(&found, &["the method `insert`"]), "{found:#?}");
}

/// Control (the coordinating session's, on the arm comma): a comma that does not follow an arm's
/// block, taken out of the real `insert`'s struct literal, is still a difference.
#[test]
fn a_comma_that_is_not_an_arm_s_is_compared() {
    let [real, ..] = files();
    let found = with_real(&edited(
        &real,
        "                    kept: false,\n",
        "                    kept: false\n",
    ));
    assert!(holds(&found, &["the method `insert`"]), "{found:#?}");
}

/// How the comparison reads `real`, one function as the kernel would write it, against `copy`, the
/// same function as the copy would: the calls [`drift`] makes for a compared method, on planted
/// text.
fn compared(real: &str, copy: &str) -> Option<String> {
    let real = lex(real).unwrap();
    let copy = lex(copy).unwrap();
    difference(
        "the planted function",
        &as_compared(&texts(&real, 0, real.len() - 1)),
        &as_compared(&stripped_fn(&copy, 0, copy.len() - 1).unwrap()),
    )
}

/// That the comparison finds `real` and `copy` the same.
fn same(real: &str, copy: &str) {
    assert_eq!(compared(real, copy), None, "{real:?} against {copy:?}");
}

/// That the comparison finds `real` and `copy` different.
fn differ(real: &str, copy: &str) {
    assert!(compared(real, copy).is_some(), "{real:?} against {copy:?}");
}

/// Control 1 (the coordinating session's, on the parameter comma): the `,` that `rustfmt` writes
/// at the end of a parameter list it breaks over lines is no difference, on either side.
#[test]
fn the_comma_that_ends_a_parameter_list_is_left_out() {
    same(
        "fn duplicate(&self, h: Handle, new_rights: u32,\n) {}",
        "fn duplicate(&self, h: Handle, new_rights: u32) {}",
    );
    same(
        "fn duplicate(&self, h: Handle, new_rights: u32) {}",
        "fn duplicate(&self, h: Handle, new_rights: u32,\n) {}",
    );
}

/// Control 2 (the coordinating session's): a parameter dropped is still found, in planted text and
/// in the real `duplicate`.
#[test]
fn a_dropped_parameter_is_found() {
    differ("fn f(a: u32, b: u32,) {}", "fn f(a: u32,) {}");
    let [real, ..] = files();
    let found = with_real(&edited(
        &real,
        "        need: Need,\n        new_rights: u32,\n    ) ->",
        "        new_rights: u32,\n    ) ->",
    ));
    assert!(holds(&found, &["the method `duplicate`"]), "{found:#?}");
}

/// Control 3 (the coordinating session's): a return type's comma is compared, `(T,)` and `(T)`
/// being different types.
#[test]
fn a_return_type_s_comma_is_compared() {
    differ("fn f() -> (T,) {}", "fn f() -> (T) {}");
    differ("fn f(a: u32,) -> (T,) {}", "fn f(a: u32) -> (T) {}");
}

/// Control 4 (the coordinating session's): a comma in a parameter's own type is compared.
#[test]
fn a_parameter_type_s_comma_is_compared() {
    differ("fn f(a: (u32,)) {}", "fn f(a: (u32)) {}");
    differ("fn f(a: (u32,),) {}", "fn f(a: (u32)) {}");
}

/// Control 5 (the coordinating session's): in a body, a tuple's comma and a call's trailing comma
/// are compared.
#[test]
fn a_body_s_tuple_and_call_commas_are_compared() {
    differ("fn f() { let t = (x,); }", "fn f() { let t = (x); }");
    differ("fn f() { g(a, b,); }", "fn f() { g(a, b); }");
}

/// Control 6 (the coordinating session's): a comma in the generics is compared.
#[test]
fn a_comma_in_the_generics_is_compared() {
    differ("fn f<T,>() {}", "fn f<T>() {}");
}

/// Control 7 (the Founder session's): the parameter list is found past the whole generics, a
/// tuple and a `>>` in them included, so the tuple's comma is compared and the list's left out.
#[test]
fn the_parameter_list_is_found_past_a_tuple_in_the_generics() {
    differ(
        "fn f<X: Into<(u32,)>>(a: u32,) {}",
        "fn f<X: Into<(u32)>>(a: u32) {}",
    );
    same(
        "fn f<X: Into<(u32,)>>(a: u32,) {}",
        "fn f<X: Into<(u32,)>>(a: u32) {}",
    );
}

/// Control 7b (the Founder session's, and the coordinating session's second case): an `Fn(…)`
/// bound in the generics keeps its comma, and only the parameter list's is left out.
#[test]
fn an_fn_bound_s_comma_in_the_generics_is_compared() {
    let no_list_comma = "fn f<F: Fn(u32,)>(a: u32) {}";
    same("fn f<F: Fn(u32,)>(a: u32,) {}", no_list_comma);
    differ(no_list_comma, "fn f<F: Fn(u32)>(a: u32) {}");
}

/// Control 8 (the coordinating session's): the `>` of a `->` inside the generics does not close
/// them. The second case is what shows it: were the generics closed at the `->`, no parameter
/// list would be found and the list's comma would stand.
#[test]
fn an_arrow_in_the_generics_does_not_close_them() {
    differ(
        "fn f<F: Fn(u32) -> (u8,)>(a: u32,) {}",
        "fn f<F: Fn(u32) -> (u8)>(a: u32) {}",
    );
    same(
        "fn f<F: Fn(u32) -> (u8,)>(a: u32,) {}",
        "fn f<F: Fn(u32) -> (u8,)>(a: u32) {}",
    );
}

/// Control: a field's type.
#[test]
fn a_changed_field_type_is_found() {
    let [real, ..] = files();
    let found = with_real(&edited(&real, "    free: Vec<u32>,", "    free: Vec<u64>,"));
    assert!(holds(&found, &["the struct `HandleTable`"]), "{found:#?}");
}

/// Control: `Need`'s constant.
#[test]
fn a_changed_impl_of_need_is_found() {
    let [real, ..] = files();
    let found = with_real(&edited(
        &real,
        "    pub const NOTHING: Self = Self {\n        rights: 0,",
        "    pub const NOTHING: Self = Self {\n        rights: 1,",
    ));
    assert!(holds(&found, &["`impl Need`"]), "{found:#?}");
}

/// Control: the `Typed` trait's signature.
#[test]
fn a_changed_trait_is_found() {
    let [real, ..] = files();
    let found = with_real(&edited(
        &real,
        "    fn object_type(&self) -> u32;",
        "    fn object_type(&self) -> u64;",
    ));
    assert!(holds(&found, &["the trait `Typed`"]), "{found:#?}");
}

/// Control: a method of the real table that is neither compared nor listed.
#[test]
fn a_new_method_is_found() {
    let [real, ..] = files();
    let found = with_real(&edited(
        &real,
        BEFORE_INTO_OBJECTS,
        &format!(
            "    pub fn spare(&self) -> usize {{\n        self.live\n    }}\n\n{BEFORE_INTO_OBJECTS}"
        ),
    ));
    assert!(
        holds(&found, &["`spare`", "neither compared nor listed"]),
        "{found:#?}"
    );
}

/// Control: an item at the top of the real file that is neither compared nor listed.
#[test]
fn a_new_item_is_found() {
    let [real, ..] = files();
    let found = with_real(&edited(
        &real,
        "use intuence_frame::nospec;\n",
        "use intuence_frame::nospec;\n\nconst SPARE: u32 = 1;\n",
    ));
    assert!(
        holds(
            &found,
            &["the const `SPARE`", "neither compared nor listed"]
        ),
        "{found:#?}"
    );
}

/// Control (the specification's, 3.12): a method that empties a slot, which the table does not
/// name.
#[test]
fn a_slot_emptied_outside_the_table_is_found() {
    let [real, ..] = files();
    let found = with_real(&edited(
        &real,
        BEFORE_INTO_OBJECTS,
        &format!(
            "    /// A slot emptied by a method 3.12's table does not name.\n    pub fn clear_one(&mut self, i: usize) {{\n        if let Some(slot) = self.slots.get_mut(i) {{\n            slot.object = None;\n        }}\n    }}\n\n{BEFORE_INTO_OBJECTS}"
        ),
    ));
    assert!(
        holds(
            &found,
            &["`HandleTable::clear_one`", "`slots.get_mut`", "3.12"]
        ),
        "{found:#?}"
    );
    assert!(
        holds(
            &found,
            &["`HandleTable::clear_one`", "a write to `object`", "3.12"]
        ),
        "{found:#?}"
    );
}

/// Control (the coordinating session's): a helper that empties a slot, called by a method with no
/// site of its own. The caller is found by its call: the rule follows calls.
#[test]
fn a_call_to_a_helper_that_empties_a_slot_is_found() {
    let [real, ..] = files();
    let found = with_real(&edited(
        &real,
        BEFORE_INTO_OBJECTS,
        &format!(
            "    /// A helper that empties a slot.\n    fn wipe(&mut self, i: usize) {{\n        if let Some(slot) = self.slots.get_mut(i) {{\n            slot.object = None;\n        }}\n    }}\n\n    /// Its caller, with no site of its own.\n    pub fn clear_all(&mut self) {{\n        for i in 0..self.slots.len() {{\n            self.wipe(i);\n        }}\n    }}\n\n{BEFORE_INTO_OBJECTS}"
        ),
    ));
    assert!(
        holds(
            &found,
            &[
                "`HandleTable::clear_all`",
                "calls `HandleTable::wipe`",
                "3.12"
            ]
        ),
        "{found:#?}"
    );
}

/// Control: a method with no site of its own that calls `remove`, one of the table's own paths.
#[test]
fn a_call_to_remove_from_another_method_is_found() {
    let [real, ..] = files();
    let at = "    /// Whether every handle in `list` is valid,";
    let found = with_real(&edited(
        &real,
        at,
        &format!(
            "    /// Removes `handle` by a path 3.12's table does not name.\n    pub fn close(&mut self, handle: Handle) -> bool {{\n        self.remove(handle, Need::NOTHING).is_ok()\n    }}\n\n{at}"
        ),
    ));
    assert!(
        holds(
            &found,
            &[
                "`HandleTable::close`",
                "calls `HandleTable::remove`",
                "3.12"
            ]
        ),
        "{found:#?}"
    );
}

/// Control: an executable method in the copy that is not compared.
#[test]
fn an_extra_method_in_the_copy_is_found() {
    let [_, copy, ..] = files();
    let at = "    /// Handles in the table.";
    let found = with_copy(&edited(
        &copy,
        at,
        &format!("    fn extra(&self) -> usize {{\n        self.live\n    }}\n\n{at}"),
    ));
    assert!(
        holds(&found, &["`extra`", "not one the drift test compares"]),
        "{found:#?}"
    );
}

/// Control: Verus's `assert(…)` outside a `proof` block is not taken out.
#[test]
fn a_verus_assert_outside_a_proof_block_is_found() {
    let [_, copy, ..] = files();
    let found = with_copy(&edited(
        &copy,
        "        self.live += 1;\n        Ok(join(index, slot.generation))",
        "        self.live += 1;\n        assert(self.live > 0);\n        Ok(join(index, slot.generation))",
    ));
    assert!(holds(&found, &["the method `insert`"]), "{found:#?}");
}

/// Control: a constant of the copy.
#[test]
fn a_changed_constant_is_found() {
    let [_, copy, ..] = files();
    let found = with_copy(&edited(
        &copy,
        "pub const SLOT_BITS: u32 = 24;",
        "pub const SLOT_BITS: u32 = 25;",
    ));
    assert!(holds(&found, &["the constant `SLOT_BITS`"]), "{found:#?}");
}

/// Control: the stub of `intuence-abi`'s `Error`.
#[test]
fn a_changed_error_stub_is_found() {
    let [_, copy, ..] = files();
    let found = with_copy(&edited(
        &copy,
        "        LoanEnded = -15,",
        "        LoanEnded = -16,",
    ));
    assert!(holds(&found, &["the stub `Error`"]), "{found:#?}");
}

/// Control: the stub of `intuence-abi`'s `Handle`.
#[test]
fn a_changed_handle_stub_is_found() {
    let [_, copy, ..] = files();
    let found = with_copy(&edited(
        &copy,
        "    pub type Handle = u64;",
        "    pub type Handle = u32;",
    ));
    assert!(holds(&found, &["the stub `Handle`"]), "{found:#?}");
}

/// Control: the stub of `nospec::index`, its promise changed.
#[test]
fn a_changed_index_promise_is_found() {
    let [_, copy, ..] = files();
    let found = with_copy(&edited(
        &copy,
        "                i >= len ==> r is None,",
        "                i > len ==> r is None,",
    ));
    assert!(holds(&found, &["`nospec::index`'s promise"]), "{found:#?}");
}

/// Control: the real `nospec::index`'s parameters swapped. Their types are the same, so only the
/// promise, read with the real function's names in their order, finds it.
#[test]
fn the_real_index_s_parameters_swapped_are_found() {
    let [real, copy, abi, nospec] = files();
    let nospec = edited(
        &nospec,
        "pub fn index(index: usize, len: usize) -> Option<usize> {",
        "pub fn index(len: usize, index: usize) -> Option<usize> {",
    );
    let found = drift(&real, &copy, &abi, &nospec);
    assert!(holds(&found, &["`nospec::index`'s promise"]), "{found:#?}");
    assert!(!holds(&found, &["the types differ"]), "{found:#?}");
}

/// Control: the real `nospec::index`'s parameter of another type.
#[test]
fn the_real_index_s_parameter_type_changed_is_found() {
    let [real, copy, abi, nospec] = files();
    let nospec = edited(
        &nospec,
        "pub fn index(index: usize, len: usize)",
        "pub fn index(index: u64, len: usize)",
    );
    let found = drift(&real, &copy, &abi, &nospec);
    assert!(
        holds(&found, &["`nospec::index`: the types differ"]),
        "{found:#?}"
    );
}

/// The site search finds each form that could empty or rewrite a slot, and no read.
#[test]
fn the_site_search_finds_each_form_and_no_read() {
    for (code, site) in [
        (
            "fn f(&mut self) { self.slots.clear(); }",
            Some("`slots.clear`"),
        ),
        (
            "fn f(&mut self) { self.slots.retain(|s| s.object.is_none()); }",
            Some("`slots.retain`"),
        ),
        (
            "fn f(&mut self) { self.slots[0].object = None; }",
            Some("an index of `slots`"),
        ),
        (
            "fn f(&mut self) { for s in self.slots.iter_mut() { s.generation = 1; } }",
            Some("`slots.iter_mut`"),
        ),
        (
            "fn f(&mut self) { wipe(&mut self.slots); }",
            Some("`slots` borrowed mutably"),
        ),
        (
            "fn f(&mut self) { self.slots = Vec::new(); }",
            Some("a write to `slots`"),
        ),
        (
            "fn f(&mut self) { let Self { slots, .. } = self; slots.clear(); }",
            Some("`slots` named otherwise"),
        ),
        (
            "fn f(s: &mut Slot<u32>) { s.object = None; }",
            Some("the type `Slot` named"),
        ),
        (
            "fn f(s: &mut X) { s.object.replace(1); }",
            Some("`object.replace`"),
        ),
        (
            "fn f(s: &mut X) { core::mem::take(&mut s.object); }",
            Some("`object` borrowed mutably"),
        ),
        (
            "fn f(s: &mut X) { (s.object, s.generation) = (None, 2); }",
            Some("a write to `object`"),
        ),
        (
            "fn f(s: &mut X) { s.generation += 1; }",
            Some("a write to `generation`"),
        ),
        (
            "fn f(s: &mut X) { s.rights |= 1; }",
            Some("a write to `rights`"),
        ),
        (
            "fn f(s: &mut X) { s.kept = false; }",
            Some("a write to `kept`"),
        ),
        (
            "fn f(s: &mut X) { widen(&mut s.rights); }",
            Some("`rights` borrowed mutably"),
        ),
        (
            "fn f(s: &mut X) { match s.object { Some(ref mut o) => {} None => {} } }",
            Some("a `ref mut` binding"),
        ),
        (
            "fn f(&mut self) { *self = Self::new(1); }",
            Some("`*self` assigned"),
        ),
        (
            "fn f(&mut self, o: &mut Self) { core::mem::swap(self, o); }",
            Some("`self` handed to a call"),
        ),
        ("fn f(&self) -> usize { self.slots.len() }", None),
        (
            "fn f(&self, i: usize) -> bool { self.slots.get(i).is_some_and(|s| s.object.is_some()) }",
            None,
        ),
        (
            "fn f(&self, s: &X, g: u64) -> bool { s.generation == g && (&s.object).is_some() }",
            None,
        ),
        (
            "fn f(&self, s: &X, need: u32) -> bool { s.kept && s.rights & need == need }",
            None,
        ),
        (
            "fn f(&self, h: Handle) -> bool { self.kept(h).is_some() }",
            None,
        ),
        (
            "fn f(&mut self) -> bool { self.slots.try_reserve(1).is_ok() }",
            None,
        ),
        (
            "fn f(limit: usize) -> Self { Self { slots: Vec::new(), free: Vec::new(), limit, live: 0 } }",
            None,
        ),
        ("fn f(self) -> usize { self.live }", None),
    ] {
        let tokens = lex(code).unwrap();
        let found = slot_sites(&tokens);
        match site {
            Some(s) => assert!(found.iter().any(|(f, _)| f == s), "{code}: {found:?}"),
            None => assert!(found.is_empty(), "{code}: {found:?}"),
        }
    }
}
