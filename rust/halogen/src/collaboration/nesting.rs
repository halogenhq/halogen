// yrs decodes a nested value, and deletes a nested element, by one stack frame a level, with no limit of its own. The
// blocks of an update name their parents by ID, so the walk here reads them all first, then follows the parents in a
// loop.

use std::collections::HashMap;

use yrs::block::{
    BLOCK_GC_REF_NUMBER, BLOCK_SKIP_REF_NUMBER, HAS_ORIGIN, HAS_PARENT_SUB, HAS_RIGHT_ORIGIN, ItemContent,
};
use yrs::encoding::read::{Error, Read};
use yrs::updates::decoder::{Decoder, DecoderV1};
use yrs::{Any, ClientID, ID};

// As the editor's documents, whose sanitizer drops what is deeper.
const MAX_DEPTH: usize = 100;

pub(super) fn is_bounded(update: &[u8]) -> bool {
    Blocks::read(update).is_ok_and(|blocks| blocks.are_bounded())
}

enum Parent {
    Root,
    Item(ID),
    // An item with a neighbour has the neighbour's parent.
    Neighbours(Option<ID>, Option<ID>),
}

struct Block {
    clock: u32,
    end: u32,
    parent: Parent,
    // Alone in what nests: a text's characters and an element's attributes are blocks too.
    is_type: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Depth {
    Unknown,
    Pending,
    Known(usize),
}

struct Blocks {
    blocks: Vec<Block>,
    // A client's blocks lie together, by their clocks.
    clients: HashMap<ClientID, std::ops::Range<usize>>,
}

impl Blocks {
    // Reads the blocks as `Update::decode` does.
    fn read(update: &[u8]) -> Result<Self, Error> {
        let mut decoder = Bounded(DecoderV1::from(update));
        let mut blocks = Vec::new();
        let mut clients = HashMap::new();
        for _ in 0..decoder.read_var::<u32>()? {
            let count: u32 = decoder.read_var()?;
            let client = decoder.read_client()?;
            let mut clock: u32 = decoder.read_var()?;
            let start = blocks.len();
            for _ in 0..count {
                let (len, item) = read_block(&mut decoder)?;
                let end = clock.checked_add(len).ok_or(Error::UnexpectedValue)?;
                if let Some((parent, is_type)) = item.filter(|_| len > 0) {
                    blocks.push(Block {
                        clock,
                        end,
                        parent,
                        is_type,
                    });
                }
                clock = end;
            }
            if clients.insert(client, start..blocks.len()).is_some() {
                return Err(Error::UnexpectedValue);
            }
        }
        Ok(Self { blocks, clients })
    }

    fn find(&self, id: &ID) -> Option<usize> {
        let range = self.clients.get(&id.client)?.clone();
        let start = range.start;
        let blocks = &self.blocks[range];
        let index = blocks.partition_point(|block| block.end <= id.clock);
        (blocks.get(index)?.clock <= id.clock).then_some(start + index)
    }

    // A block whose parent isn't here counts from the root: the draft is read again once the parent is merged in.
    fn are_bounded(&self) -> bool {
        let mut depths = vec![Depth::Unknown; self.blocks.len()];
        let mut stack = Vec::new();
        for first in 0..self.blocks.len() {
            stack.push(first);
            while let Some(&index) = stack.last() {
                if let Depth::Known(_) = depths[index] {
                    stack.pop();
                    continue;
                }
                let (from, levels) = match &self.blocks[index].parent {
                    Parent::Root => ([None, None], 1),
                    Parent::Item(id) => ([self.find(id), None], 1),
                    Parent::Neighbours(left, right) => (
                        [
                            left.as_ref().and_then(|id| self.find(id)),
                            right.as_ref().and_then(|id| self.find(id)),
                        ],
                        0,
                    ),
                };
                let before = stack.len();
                let mut deepest = 0;
                for from in from.into_iter().flatten() {
                    match depths[from] {
                        Depth::Known(depth) => deepest = deepest.max(depth),
                        Depth::Unknown => stack.push(from),
                        Depth::Pending => return false,
                    }
                }
                if stack.len() > before {
                    depths[index] = Depth::Pending;
                    continue;
                }
                let depth = (deepest + levels).max(1);
                if self.blocks[index].is_type && depth > MAX_DEPTH {
                    return false;
                }
                depths[index] = Depth::Known(depth);
                stack.pop();
            }
        }
        true
    }
}

fn read_block(decoder: &mut Bounded<'_>) -> Result<(u32, Option<(Parent, bool)>), Error> {
    let info = decoder.read_info()?;
    if info == BLOCK_SKIP_REF_NUMBER || info == BLOCK_GC_REF_NUMBER {
        return Ok((decoder.read_len()?, None));
    }
    let left = (info & HAS_ORIGIN != 0).then(|| decoder.read_left_id()).transpose()?;
    let right = (info & HAS_RIGHT_ORIGIN != 0)
        .then(|| decoder.read_right_id())
        .transpose()?;
    let parent = if left.is_some() || right.is_some() {
        Parent::Neighbours(left, right)
    } else {
        let parent = if decoder.read_parent_info()? {
            decoder.read_string()?;
            Parent::Root
        } else {
            Parent::Item(decoder.read_left_id()?)
        };
        if info & HAS_PARENT_SUB != 0 {
            decoder.read_string()?;
        }
        parent
    };
    let content = ItemContent::decode(decoder, info)?;
    let is_type = matches!(content, ItemContent::Type(_));
    Ok((content.len_utf16(), Some((parent, is_type))))
}

struct Bounded<'a>(DecoderV1<'a>);

impl Bounded<'_> {
    fn skip_any(&mut self, depth: usize) -> Result<(), Error> {
        if depth > MAX_DEPTH {
            return Err(Error::UnexpectedValue);
        }
        match self.read_u8()? {
            120 | 121 | 126 | 127 => {}
            125 => {
                self.read_var::<i64>()?;
            }
            124 => {
                self.read_exact(4)?;
            }
            122 | 123 => {
                self.read_exact(8)?;
            }
            116 | 119 => {
                self.read_buf()?;
            }
            118 => {
                for _ in 0..self.read_var::<usize>()? {
                    self.read_string()?;
                    self.skip_any(depth + 1)?;
                }
            }
            117 => {
                for _ in 0..self.read_var::<usize>()? {
                    self.skip_any(depth + 1)?;
                }
            }
            _ => return Err(Error::UnexpectedValue),
        }
        Ok(())
    }
}

impl Read for Bounded<'_> {
    fn read_exact(&mut self, len: usize) -> Result<&[u8], Error> {
        self.0.read_exact(len)
    }

    fn read_u8(&mut self) -> Result<u8, Error> {
        self.0.read_u8()
    }
}

impl Decoder for Bounded<'_> {
    // The value itself is of no use here.
    fn read_any(&mut self) -> Result<Any, Error> {
        self.skip_any(1)?;
        Ok(Any::Undefined)
    }

    fn reset_ds_cur_val(&mut self) {
        self.0.reset_ds_cur_val();
    }

    fn read_ds_clock(&mut self) -> Result<u32, Error> {
        self.0.read_ds_clock()
    }

    fn read_ds_len(&mut self) -> Result<u32, Error> {
        self.0.read_ds_len()
    }

    fn read_left_id(&mut self) -> Result<ID, Error> {
        self.0.read_left_id()
    }

    fn read_right_id(&mut self) -> Result<ID, Error> {
        self.0.read_right_id()
    }

    fn read_client(&mut self) -> Result<ClientID, Error> {
        self.0.read_client()
    }

    fn read_info(&mut self) -> Result<u8, Error> {
        self.0.read_info()
    }

    fn read_parent_info(&mut self) -> Result<bool, Error> {
        self.0.read_parent_info()
    }

    fn read_type_ref(&mut self) -> Result<u8, Error> {
        self.0.read_type_ref()
    }

    fn read_len(&mut self) -> Result<u32, Error> {
        self.0.read_len()
    }

    fn read_json(&mut self) -> Result<Any, Error> {
        self.0.read_json()
    }

    fn read_key(&mut self) -> Result<std::sync::Arc<str>, Error> {
        self.0.read_key()
    }

    fn read_to_end(&mut self) -> Result<&[u8], Error> {
        self.0.read_to_end()
    }
}

#[cfg(test)]
mod tests {
    use yrs::updates::decoder::Decode;
    use yrs::{Doc, ReadTxn, StateVector, Text, Transact, Update, XmlElementPrelim, XmlFragment, XmlTextPrelim};

    use super::*;

    // One client, one block: an `Any` item under the root `default`, whose value is `depth` arrays, each the only
    // item of the one before.
    fn nested_value(depth: usize) -> Vec<u8> {
        let mut update = vec![1, 1, 7, 0, 8, 1, 7];
        update.extend(b"default");
        update.push(1);
        update.extend([117, 1].repeat(depth - 1));
        update.push(126);
        update.push(0);
        update
    }

    // `depth` elements of one client, from the clock `from`, each the child of the one before, and the first deleted
    // when `is_deleted`.
    fn nested_elements(from: u32, depth: u32, is_deleted: bool) -> Vec<u8> {
        let mut update = vec![1];
        write_var(&mut update, depth);
        update.push(7);
        write_var(&mut update, from);
        for clock in from..from + depth {
            update.push(7);
            if clock == 0 {
                update.push(1);
                update.push(7);
                update.extend(b"default");
            } else {
                update.extend([0, 7]);
                write_var(&mut update, clock - 1);
            }
            update.extend([3, 1, b'p']);
        }
        if is_deleted {
            update.extend([1, 7, 1, 0, 1]);
        } else {
            update.push(0);
        }
        update
    }

    fn write_var(bytes: &mut Vec<u8>, mut value: u32) {
        while value > 127 {
            bytes.push(128 | (value & 127) as u8);
            value >>= 7;
        }
        bytes.push(value as u8);
    }

    #[test]
    fn a_value_nests_as_deep_as_an_editors_document() {
        assert!(Update::decode_v1(&nested_value(100)).is_ok());
        assert!(is_bounded(&nested_value(100)));
        assert!(!is_bounded(&nested_value(101)));
        assert!(!is_bounded(&nested_value(100_000)));
    }

    #[test]
    fn elements_nest_as_deep_as_an_editors_document() {
        assert!(Update::decode_v1(&nested_elements(0, 100, true)).is_ok());
        assert!(is_bounded(&nested_elements(0, 100, true)));
        assert!(!is_bounded(&nested_elements(0, 101, false)));
        assert!(!is_bounded(&nested_elements(0, 50_000, true)));
    }

    #[test]
    fn elements_that_nest_too_deep_across_updates_show_once_merged() {
        let updates = [nested_elements(0, 60, false), nested_elements(60, 60, false)];
        assert!(updates.iter().all(|update| is_bounded(update)));
        assert!(!is_bounded(&yrs::merge_updates_v1(updates).unwrap()));
    }

    #[test]
    fn a_neighbours_child_is_as_deep_as_the_neighbour() {
        // The element at the clock 1 follows the one at 0, and so on, each in the parent of the first.
        let mut update = nested_elements(0, 100, false);
        update.pop();
        update[1] = 101;
        // An empty text beside the hundredth element, then a child in it.
        let mut beside = update.clone();
        beside.extend([0x87, 7, 99, 6]);
        beside.push(0);
        assert!(is_bounded(&beside));
        beside.pop();
        beside[1] = 102;
        beside.extend([7, 0, 7, 100, 6, 0]);
        assert!(!is_bounded(&beside));
    }

    #[test]
    fn the_deepest_element_keeps_its_text_and_attributes() {
        let mut update = nested_elements(0, 100, false);
        update.pop();
        update[1] = 101;
        update.extend([4 | HAS_PARENT_SUB, 0, 7, 99, 1, b'x', 1, b'y', 0]);
        assert!(Update::decode_v1(&update).is_ok());
        assert!(is_bounded(&update));
    }

    #[test]
    fn a_long_flat_document_is_bounded() {
        let doc = Doc::new();
        let article = doc.get_or_insert_xml_fragment("default");
        let mut txn = doc.transact_mut();
        for index in 0..500 {
            let text = article
                .push_back(&mut txn, XmlElementPrelim::empty("paragraph"))
                .push_back(&mut txn, XmlTextPrelim::new(""));
            for word in ["Begin ", "small", ". "] {
                text.insert(&mut txn, 0, word);
                text.push(&mut txn, word);
            }
            if index % 7 == 0 {
                article.remove_range(&mut txn, 0, 1);
            }
        }
        assert!(is_bounded(&txn.encode_state_as_update_v1(&StateVector::default())));
        assert!(is_bounded(Update::EMPTY_V1));
    }

    #[test]
    fn what_yrs_refuses_is_not_bounded() {
        assert!(!is_bounded(b"not an update"));
        assert!(!is_bounded(&[]));
    }
}
