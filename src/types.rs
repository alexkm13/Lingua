use std::collections::HashMap;
use uuid::Uuid;   

enum Language { English, Korean }
enum BlockKind { Paragraph, Heading, List }

struct Document {
    blocks: HashMap<BlockId, Block>,          
    revisions: HashMap<RevisionId, Revision>, 
    order: Vec<BlockId>,                      
}

struct Block {
    id: BlockId,
    current_revision: RevisionId,  
    kind: BlockKind,
    deleted_by: Option<String>,    
}

struct Revision {
    id: RevisionId,
    block_id: BlockId,            
    contents: String,             
    language: Language,
    author: String,
    parent: Option<RevisionId>,   
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct BlockId(Uuid);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct RevisionId(Uuid);
    
enum CommitOutcome {
    Accepted { revision: RevisionId },
    SavedButBlockDeleted { revision: RevisionId, block: BlockId, deleted_by: String },
}
