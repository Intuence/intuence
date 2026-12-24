//! A table: one small number for every code point, in two arrays. The code points are cut into
//! blocks of [`BLOCK`]; each different block is kept once, and the index says which block each
//! stretch uses. So a look-up is two reads, the same work for every character.

use std::collections::HashMap;
use std::fmt::Write;

use crate::ucd::CODE_POINTS;

/// How many code points one block holds. The engine takes the same figure from the written file.
///
/// The index has room for 256 different blocks. With the data of Unicode 18.0.0, blocks of 256 take
/// up 145 of them for line breaks and 111 for letters, 41,472 and 32,768 bytes with the index.
/// Blocks of 128 would take up 215 and 165. They would save 5 KiB and 3 KiB, and leave little room
/// for later versions of the standard.
pub(crate) const BLOCK: usize = 256;

/// The widest line of a written array, in characters.
const WIDTH: usize = 100;

/// The two arrays.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    index: Vec<u8>,
    blocks: Vec<u8>,
}

impl Table {
    /// The table of `values`, one for every code point.
    pub fn new(values: &[u8]) -> Result<Self, String> {
        if values.len() != CODE_POINTS {
            return Err(format!(
                "{} values for {CODE_POINTS} code points",
                values.len()
            ));
        }
        let mut known: HashMap<&[u8], u8> = HashMap::new();
        let mut table = Self {
            index: Vec::new(),
            blocks: Vec::new(),
        };
        for block in values.chunks(BLOCK) {
            let next = known.len();
            let number = match known.get(block) {
                Some(number) => *number,
                None => {
                    let number = u8::try_from(next)
                        .map_err(|_| "more than 256 different blocks".to_string())?;
                    known.insert(block, number);
                    table.blocks.extend_from_slice(block);
                    number
                }
            };
            table.index.push(number);
        }
        Ok(table)
    }

    /// How many bytes the two arrays take.
    pub fn size(&self) -> usize {
        self.index.len() + self.blocks.len()
    }

    /// The value of `point`, read as the engine reads it.
    pub fn get(&self, point: usize) -> Option<u8> {
        let block = usize::from(*self.index.get(point / BLOCK)?);
        self.blocks.get(block * BLOCK + point % BLOCK).copied()
    }

    /// The two arrays as Rust source.
    pub(crate) fn rust(&self) -> String {
        let mut out = format!(
            "/// How many code points one block holds.\n\
             pub(crate) const BLOCK: usize = {BLOCK};\n"
        );
        for (name, says, values) in [
            (
                "INDEX",
                "Which block each stretch of code points uses.",
                &self.index,
            ),
            (
                "BLOCKS",
                "Every different block, one after the other.",
                &self.blocks,
            ),
        ] {
            let _ = write!(
                out,
                "\n/// {says}\n\
                 #[rustfmt::skip]\n\
                 pub(crate) static {name}: [u8; {}] = [\n",
                values.len()
            );
            let mut line = String::from("   ");
            for value in values {
                let word = format!(" {value},");
                if line.len() + word.len() > WIDTH {
                    out.push_str(&line);
                    out.push('\n');
                    line = String::from("   ");
                }
                line.push_str(&word);
            }
            out.push_str(&line);
            out.push_str("\n];\n");
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A value for every code point that repeats in some blocks and not in others.
    fn values() -> Vec<u8> {
        let mut values = vec![0; CODE_POINTS];
        values[0x41] = 1;
        values[BLOCK - 1] = 2;
        values[BLOCK] = 3;
        values[0x4E00..0x9FFF].fill(4);
        values[CODE_POINTS - 1] = 5;
        values
    }

    #[test]
    fn every_value_is_read_back() {
        let values = values();
        let table = Table::new(&values).expect("a table");
        for (point, value) in values.iter().enumerate() {
            assert_eq!(table.get(point), Some(*value), "U+{point:04X}");
        }
        assert_eq!(table.get(CODE_POINTS), None);
        // Six different blocks: the first two, the zeros, the fours, the block where the fours
        // stop one short, and the last.
        assert_eq!(table.blocks.len(), 6 * BLOCK);
        assert_eq!(table.size(), CODE_POINTS / BLOCK + 6 * BLOCK);
    }

    #[test]
    fn too_few_values_and_too_many_blocks_are_refused() {
        assert!(Table::new(&[0; 128]).is_err());
        let mut values = vec![0; CODE_POINTS];
        for (at, block) in values.chunks_mut(BLOCK).take(300).enumerate() {
            block[at % BLOCK] = u8::try_from(at / BLOCK + 1).expect("small");
        }
        let error = Table::new(&values).unwrap_err();
        assert!(error.contains("256 different blocks"), "{error}");
    }

    #[test]
    fn the_source_holds_every_number_and_no_long_line() {
        let table = Table::new(&values()).expect("a table");
        let source = table.rust();
        assert!(source.lines().all(|line| line.len() <= WIDTH));
        for (name, values) in [("INDEX", &table.index), ("BLOCKS", &table.blocks)] {
            let start = format!("static {name}: [u8; {}] = [", values.len());
            let (_, rest) = source.split_once(&start).expect("the array");
            let (body, _) = rest.split_once(']').expect("its end");
            let numbers: Vec<u8> = body
                .split(',')
                .map(str::trim)
                .filter(|word| !word.is_empty())
                .map(|word| word.parse().expect("a number"))
                .collect();
            assert_eq!(&numbers, values, "{name}");
        }
    }
}
