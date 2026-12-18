use crate::types::{Block, BlockId, BlockType, Document, Language, Revision, RevisionId};

impl Document {
    pub fn insert_block(
        &mut self, position: usize, kind: BlockType, 
        content: String, language: Language, author: String) -> BlockId {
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

        block_id
    }
}
