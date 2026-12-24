//! Texts for comparing two forms of the same rules: every one of a length, and many long ones.

/// One character for each different value that `value` gives: the first that has it. To the rules,
/// two characters with the same value are the same.
pub(crate) fn kinds(value: fn(char) -> u8) -> Vec<char> {
    let mut seen = [false; 256];
    (char::MIN..=char::MAX)
        .filter(|character| !std::mem::replace(&mut seen[usize::from(value(*character))], true))
        .collect()
}

/// `text` as a string, and where in its bytes each character begins; the last place is its end.
pub(crate) fn joined(text: &[char]) -> (String, Vec<usize>) {
    let joined: String = text.iter().collect();
    let mut places: Vec<usize> = joined.char_indices().map(|(at, _)| at).collect();
    places.push(joined.len());
    (joined, places)
}

/// Hands over every text of `length` characters that `kinds` can make.
pub(crate) fn every_text(kinds: &[char], length: usize, mut hand_over: impl FnMut(&[char])) {
    // Counts as an odometer does, with one digit for each character.
    let mut digits = vec![0; length];
    loop {
        let text: Vec<char> = digits.iter().map(|digit| kinds[*digit]).collect();
        hand_over(&text);
        let Some(at) = digits.iter().rposition(|digit| digit + 1 < kinds.len()) else {
            return;
        };
        digits[at] += 1;
        digits[at + 1..].fill(0);
    }
}

/// Hands over `count` texts of 4 to 19 characters. Each is made of four of `kinds` alone, so that
/// a rule on several characters in a row meets them often. The seed is fixed, so every run has the
/// same texts.
pub(crate) fn long_texts(kinds: &[char], count: usize, mut hand_over: impl FnMut(&[char])) {
    // Marsaglia's xorshift, "Xorshift RNGs" (2003), with the shifts 13, 7 and 17.
    let mut state = 441_u64;
    let mut below = |limit: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 33) as usize % limit
    };
    for _ in 0..count {
        let few = [(); 4].map(|()| kinds[below(kinds.len())]);
        let length = 4 + below(16);
        let text: Vec<char> = (0..length).map(|_| few[below(few.len())]).collect();
        hand_over(&text);
    }
}

#[test]
fn the_texts_are_as_many_and_as_long_as_said() {
    let kinds = kinds(|character| u8::from(character.is_ascii_digit()));
    assert_eq!(kinds, ['\0', '0']);
    let mut texts = Vec::new();
    every_text(&kinds, 3, |text| texts.push(text.to_vec()));
    assert!(texts.iter().all(|text| text.len() == 3));
    texts.sort_unstable();
    texts.dedup();
    assert_eq!(texts.len(), 8);
    let (mut shortest, mut longest, mut count) = (usize::MAX, 0, 0);
    long_texts(&kinds, 1_000, |text| {
        shortest = shortest.min(text.len());
        longest = longest.max(text.len());
        count += 1;
    });
    assert_eq!((shortest, longest, count), (4, 19, 1_000));
}
