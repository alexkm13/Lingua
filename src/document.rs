use std::collections::HashMap;
use crate::types::{Block, BlockId, BlockType, Language, Revision, RevisionId};

#[derive(Debug, PartialEq)]
pub enum InsertError {
    OutOfBounds { position: usize },
}

#[derive(Debug, PartialEq)]
pub enum MoveError {
    OutOfBounds { position: usize },
    InvalidKey { block: BlockId },
    DeadBlock { block: BlockId },
}

pub struct Document {
    blocks: HashMap<BlockId, Block>,
    revisions: HashMap<RevisionId, Revision>,
    order: Vec<BlockId>,
}

impl Document {
    
    pub fn new() -> Self {
        Self {
            blocks: HashMap::new(),
            revisions: HashMap::new(),
            order: Vec::new(),
        }
    }

    pub fn insert_block(
        &mut self, position: usize, kind: BlockType,
        content: String, language: Language, author: String) -> Result<BlockId, InsertError> {
        if position > self.order.len() {
            return Err(InsertError::OutOfBounds { position });
        }

        let rev_id = RevisionId::new();
        let block_id = BlockId::new();

        let new_rev = Revision {
            id: rev_id,
            block_id,
            content,
            language,
            author,
            parent: None,
        };

        let new_block = Block {
            id: block_id,
            curr_revision: rev_id,
            kind,
            deleted_by: None,
        };

        self.revisions.insert(rev_id, new_rev);
        self.blocks.insert(block_id, new_block);
        self.order.insert(position, block_id);

        Ok(block_id)
    }

    pub fn move_block(&mut self, position: usize, block: BlockId) -> Result<BlockId, MoveError> {
        let old_size = self.order.len();
        if position >= old_size { return Err(MoveError::OutOfBounds { position }); }
        if !self.blocks.contains_key(&block) { return Err(MoveError::InvalidKey { block }); }
        if self.blocks.get(&block).unwrap().deleted_by != None { return Err(MoveError::DeadBlock{block}); }

        let i = self.order.iter().position(|&b| b == block).expect("Every block must be in orders and blocks.");
        self.order.remove(i);
        self.order.insert(position, block);

        Ok(block)

    }
}
