#[cfg(test)]
mod tests {
    use crate::types::{BlockType, Document, Language};

    #[test]
    fn insert_block_at_start() {
        let mut doc = Document::new();
        let block_id = doc.insert_block(0, BlockType::Paragraph, "Hello".to_string(), Language::English, "alex".to_string()).unwrap();

        assert_eq!(doc.order.len(), 1);
        assert_eq!(doc.order[0], block_id);
        assert!(doc.blocks.contains_key(&block_id));
    }

    #[test]
    fn insert_block_creates_revision() {
        let mut doc = Document::new();
        let block_id = doc.insert_block(0, BlockType::Heading, "Title".to_string(), Language::Korean, "alex".to_string()).unwrap();

        let block = doc.blocks.get(&block_id).unwrap();
        let revision = doc.revisions.get(&block.curr_revision).unwrap();

        assert_eq!(revision.content, "Title");
        assert_eq!(revision.author, "alex");
        assert_eq!(revision.block_id, block_id);
    }

    #[test]
    fn insert_multiple_blocks_in_order() {
        let mut doc = Document::new();
        let first = doc.insert_block(0, BlockType::Paragraph, "First".to_string(), Language::English, "alex".to_string()).unwrap();
        let second = doc.insert_block(1, BlockType::Paragraph, "Second".to_string(), Language::English, "alex".to_string()).unwrap();
        let third = doc.insert_block(2, BlockType::Paragraph, "Third".to_string(), Language::English, "alex".to_string()).unwrap();

        assert_eq!(doc.order.len(), 3);
        assert_eq!(doc.order[0], first);
        assert_eq!(doc.order[1], second);
        assert_eq!(doc.order[2], third);
    }

    #[test]
    fn insert_block_in_middle() {
        let mut doc = Document::new();
        let first = doc.insert_block(0, BlockType::Paragraph, "First".to_string(), Language::English, "alex".to_string()).unwrap();
        let third = doc.insert_block(1, BlockType::Paragraph, "Third".to_string(), Language::English, "alex".to_string()).unwrap();
        let second = doc.insert_block(1, BlockType::Paragraph, "Second".to_string(), Language::English, "alex".to_string()).unwrap();

        assert_eq!(doc.order[0], first);
        assert_eq!(doc.order[1], second);
        assert_eq!(doc.order[2], third);
    }

    #[test]
    fn insert_block_out_of_bounds_fails() {
        let mut doc = Document::new();
        let result = doc.insert_block(5, BlockType::Paragraph, "Bad".to_string(), Language::English, "alex".to_string());

        assert!(result.is_err());
    }

    #[test]
    fn insert_block_at_position_zero_on_empty_doc() {
        let mut doc = Document::new();
        let result = doc.insert_block(0, BlockType::Paragraph, "First".to_string(), Language::English, "alex".to_string());

        assert!(result.is_ok());
        assert_eq!(doc.order.len(), 1);
    }
}
