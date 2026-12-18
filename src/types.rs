use std::collections::HashMap;
use uuid::Uuid;   

pub enum Language { English, Korean }
pub enum BlockType { Paragraph, Heading, List }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BlockId(Uuid);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RevisionId(Uuid);

pub struct Block {
    id: BlockId,
    revision: RevisionId,
    type: BlockType,
    deleted_by: Option<String>,
}

pub struct Revision {
    id: RevisionId,
    content: String,
    language: Language,
    author: String,
    parent: Option<RevisionId>,
}

pub struct Document {
    blocks: HashMap<BlockId, Block>,
    revisions: HashMap<RevisionId, Revision>,
    order: Vec<BlockId>,
}

pub enum CommitOutcome {
    Accepted { revision: RevisionId },
    AcceptedButDeleted { revision: RevisionId, deleted_by: String },
}

