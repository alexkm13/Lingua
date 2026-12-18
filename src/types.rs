use std::collections::HashMap;
use uuid::Uuid;   

pub enum Language { English, Korean }
pub enum BlockType { Paragraph, Heading, List }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BlockId(Uuid);

impl BlockId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RevisionId(Uuid);

impl RevisionId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

pub struct Block {
    pub id: BlockId,
    pub curr_revision: RevisionId,
    pub kind: BlockType,
    pub deleted_by: Option<String>,
}

pub struct Revision {
    pub id: RevisionId,
    pub block_id: BlockId,
    pub content: String,
    pub language: Language,
    pub author: String,
    pub parent: Option<RevisionId>,
}

pub struct Document {
    pub blocks: HashMap<BlockId, Block>,
    pub revisions: HashMap<RevisionId, Revision>,
    pub order: Vec<BlockId>,
}

pub enum CommitOutcome {
    Accepted { revision: RevisionId },
    AcceptedButDeleted { revision: RevisionId, deleted_by: String },
}

