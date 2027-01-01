//! The rules on the layer of a lent screen, with a stand-in for the kernel.

use std::cell::RefCell;
use std::collections::VecDeque;

use intuence_lent_screen::{
    CallFailed, Colours, Form, KEYS, Kernel, LentScreen, RawKey, Read, ReportedScreen, Screen,
};

use super::*;

/// What each read brings. The clock always stands at 10 ms.
struct Reads<'r>(&'r RefCell<VecDeque<Vec<RawKey>>>);

impl Kernel for Reads<'_> {
    fn wait(&mut self) -> Result<(), CallFailed> {
        Ok(())
    }

    fn read(&mut self, keys: &mut [RawKey; KEYS]) -> Result<Read, CallFailed> {
        let next = self.0.borrow_mut().pop_front();
        let next = next.expect("the program goes on after its end");
        keys[..next.len()].copy_from_slice(&next);
        Ok(Read::Keys(next.len()))
    }

    fn clock(&mut self) -> Result<u64, CallFailed> {
        Ok(10_000_000)
    }
}

/// A key's time and the clock have to have one unit, or no second Esc would ever count. The
/// question is on the screen at 10 ms, so an Esc counts from 310 ms on.
#[test]
fn a_second_esc_counts_300_milliseconds_after_the_question() {
    let key = |time, usage, kind| RawKey {
        time,
        page: 0x07,
        usage,
        kind,
        ..RawKey::default()
    };
    let (pressed, let_go) = (1, 2);
    let reads = RefCell::new(VecDeque::from([
        vec![key(1_000, A, pressed), key(2_000, ESCAPE, pressed)],
        vec![key(3_000, ESCAPE, let_go), key(309_999, ESCAPE, pressed)],
        vec![key(309_999, ESCAPE, let_go), key(310_000, ESCAPE, pressed)],
    ]));

    let form = Form::of(&ReportedScreen {
        width: 640,
        height: 480,
        stride: 640 * 4,
        length: 640 * 480 * 4,
        colours: Some(Colours::BlueFirst),
    });
    let form = form.unwrap();
    let screen = Screen::in_memory(kept(vec![0; form.words()]));
    let picture = kept(vec![0; form.words()]);
    let layer = LentScreen::new(Reads(&reads), screen, form, Scale::PLAIN, &US, picture);
    let memory = Memory {
        field: FieldMemory {
            words: kept(vec![0; 64]),
            lines: kept(vec![Line::default(); 65]),
        },
        lines: kept(vec![Line::default(); LINES]),
    };
    let script = Script::Plain;
    let mut page = Page::new(script.direction(), memory).unwrap();
    let mut engine = Toy::new(script);

    let ended = layer.unwrap().run(|layer| page.run(&mut engine, layer));
    assert_eq!(ended, Ok(Ok(())));
    assert_eq!(words_of(&page), "a");
    assert!(reads.borrow().is_empty(), "it ended too soon");
}
