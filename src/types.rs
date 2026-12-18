use std::collections::HashMap;
use uuid::Uuid;   

pub enum Language { English, Korean }
pub enum BlockKind { Paragraph, Heading, List }

pub struct Document {
    blocks: HashMap<BlockId, Block>,          
    revisions: HashMap<RevisionId, Revision>, 
    order: Vec<BlockId>,                      
}

pub struct Block {
    id: BlockId,
    current_revision: RevisionId,  
    kind: BlockKind,
    deleted_by: Option<String>,    
}

pub struct Revision {
    id: RevisionId,
    block_id: BlockId,            
    contents: String,             
    language: Language,
    author: String,
    parent: Option<RevisionId>,   
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BlockId(Uuid);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RevisionId(Uuid);
    
pub enum CommitOutcome {
    Accepted { revision: RevisionId },
    SavedButBlockDeleted { revision: RevisionId, block: BlockId, deleted_by: String },
}
