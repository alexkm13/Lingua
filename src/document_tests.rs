#[cfg(test)]
mod tests {
    use crate::types::{BlockId, BlockType, Document, Language};
    use crate::document::MoveError;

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

    // ==================== move_block tests ====================

    #[test]
    fn move_block_to_beginning() {
        let mut doc = Document::new();
        let first = doc.insert_block(0, BlockType::Paragraph, "First".to_string(), Language::English, "alex".to_string()).unwrap();
        let second = doc.insert_block(1, BlockType::Paragraph, "Second".to_string(), Language::English, "alex".to_string()).unwrap();
        let third = doc.insert_block(2, BlockType::Paragraph, "Third".to_string(), Language::English, "alex".to_string()).unwrap();

        let result = doc.move_block(0, third);

        assert!(result.is_ok());
        assert_eq!(doc.order[0], third);
        assert_eq!(doc.order[1], first);
        assert_eq!(doc.order[2], second);
    }

    #[test]
    fn move_block_to_end() {
        let mut doc = Document::new();
        let first = doc.insert_block(0, BlockType::Paragraph, "First".to_string(), Language::English, "alex".to_string()).unwrap();
        let second = doc.insert_block(1, BlockType::Paragraph, "Second".to_string(), Language::English, "alex".to_string()).unwrap();
        let third = doc.insert_block(2, BlockType::Paragraph, "Third".to_string(), Language::English, "alex".to_string()).unwrap();

        // Move first block to position 2 (last valid position after removal)
        let result = doc.move_block(2, first);

        assert!(result.is_ok());
        assert_eq!(doc.order[0], second);
        assert_eq!(doc.order[1], third);
        assert_eq!(doc.order[2], first);
    }

    #[test]
    fn move_block_to_middle() {
        let mut doc = Document::new();
        let first = doc.insert_block(0, BlockType::Paragraph, "First".to_string(), Language::English, "alex".to_string()).unwrap();
        let second = doc.insert_block(1, BlockType::Paragraph, "Second".to_string(), Language::English, "alex".to_string()).unwrap();
        let third = doc.insert_block(2, BlockType::Paragraph, "Third".to_string(), Language::English, "alex".to_string()).unwrap();
        let fourth = doc.insert_block(3, BlockType::Paragraph, "Fourth".to_string(), Language::English, "alex".to_string()).unwrap();

        // Move fourth to position 1
        let result = doc.move_block(1, fourth);

        assert!(result.is_ok());
        assert_eq!(doc.order[0], first);
        assert_eq!(doc.order[1], fourth);
        assert_eq!(doc.order[2], second);
        assert_eq!(doc.order[3], third);
    }

    #[test]
    fn move_block_to_same_position() {
        let mut doc = Document::new();
        let first = doc.insert_block(0, BlockType::Paragraph, "First".to_string(), Language::English, "alex".to_string()).unwrap();
        let second = doc.insert_block(1, BlockType::Paragraph, "Second".to_string(), Language::English, "alex".to_string()).unwrap();
        let third = doc.insert_block(2, BlockType::Paragraph, "Third".to_string(), Language::English, "alex".to_string()).unwrap();

        // Move second to position 1 (its current position)
        let result = doc.move_block(1, second);

        assert!(result.is_ok());
        assert_eq!(doc.order[0], first);
        assert_eq!(doc.order[1], second);
        assert_eq!(doc.order[2], third);
    }

    #[test]
    fn move_block_out_of_bounds_position_equals_size() {
        let mut doc = Document::new();
        let first = doc.insert_block(0, BlockType::Paragraph, "First".to_string(), Language::English, "alex".to_string()).unwrap();
        let second = doc.insert_block(1, BlockType::Paragraph, "Second".to_string(), Language::English, "alex".to_string()).unwrap();

        // Position 2 == old_size, should fail
        let result = doc.move_block(2, first);

        assert_eq!(result, Err(MoveError::OutOfBounds { position: 2 }));
        // Order should be unchanged
        assert_eq!(doc.order[0], first);
        assert_eq!(doc.order[1], second);
    }

    #[test]
    fn move_block_out_of_bounds_position_greater_than_size() {
        let mut doc = Document::new();
        let first = doc.insert_block(0, BlockType::Paragraph, "First".to_string(), Language::English, "alex".to_string()).unwrap();
        doc.insert_block(1, BlockType::Paragraph, "Second".to_string(), Language::English, "alex".to_string()).unwrap();

        // Position 10 is way out of bounds
        let result = doc.move_block(10, first);

        assert_eq!(result, Err(MoveError::OutOfBounds { position: 10 }));
    }

    #[test]
    fn move_block_invalid_key_nonexistent_block() {
        let mut doc = Document::new();
        doc.insert_block(0, BlockType::Paragraph, "First".to_string(), Language::English, "alex".to_string()).unwrap();

        let fake_block_id = BlockId::new();
        let result = doc.move_block(0, fake_block_id);

        assert_eq!(result, Err(MoveError::InvalidKey { block: fake_block_id }));
    }

    #[test]
    fn move_block_deleted_block() {
        let mut doc = Document::new();
        let first = doc.insert_block(0, BlockType::Paragraph, "First".to_string(), Language::English, "alex".to_string()).unwrap();
        doc.insert_block(1, BlockType::Paragraph, "Second".to_string(), Language::English, "alex".to_string()).unwrap();

        // Mark the block as deleted
        doc.blocks.get_mut(&first).unwrap().deleted_by = Some("alex".to_string());

        let result = doc.move_block(0, first);

        assert_eq!(result, Err(MoveError::DeadBlock { block: first }));
    }

    #[test]
    fn move_block_returns_block_id_on_success() {
        let mut doc = Document::new();
        let first = doc.insert_block(0, BlockType::Paragraph, "First".to_string(), Language::English, "alex".to_string()).unwrap();
        doc.insert_block(1, BlockType::Paragraph, "Second".to_string(), Language::English, "alex".to_string()).unwrap();

        let result = doc.move_block(0, first);

        assert_eq!(result, Ok(first));
    }

    #[test]
    fn move_block_on_empty_document() {
        let mut doc = Document::new();
        let fake_block_id = BlockId::new();

        // Position 0 on empty doc: 0 >= 0 (old_size), should be OutOfBounds
        let result = doc.move_block(0, fake_block_id);

        assert_eq!(result, Err(MoveError::OutOfBounds { position: 0 }));
    }

    #[test]
    fn move_block_single_element_to_position_zero() {
        let mut doc = Document::new();
        let only = doc.insert_block(0, BlockType::Paragraph, "Only".to_string(), Language::English, "alex".to_string()).unwrap();

        let result = doc.move_block(0, only);

        assert!(result.is_ok());
        assert_eq!(doc.order.len(), 1);
        assert_eq!(doc.order[0], only);
    }

    #[test]
    fn move_block_preserves_document_length() {
        let mut doc = Document::new();
        let first = doc.insert_block(0, BlockType::Paragraph, "First".to_string(), Language::English, "alex".to_string()).unwrap();
        doc.insert_block(1, BlockType::Paragraph, "Second".to_string(), Language::English, "alex".to_string()).unwrap();
        doc.insert_block(2, BlockType::Paragraph, "Third".to_string(), Language::English, "alex".to_string()).unwrap();

        let original_len = doc.order.len();
        doc.move_block(2, first).unwrap();

        assert_eq!(doc.order.len(), original_len);
    }

    #[test]
    fn move_block_does_not_duplicate_block_in_order() {
        let mut doc = Document::new();
        let first = doc.insert_block(0, BlockType::Paragraph, "First".to_string(), Language::English, "alex".to_string()).unwrap();
        doc.insert_block(1, BlockType::Paragraph, "Second".to_string(), Language::English, "alex".to_string()).unwrap();
        doc.insert_block(2, BlockType::Paragraph, "Third".to_string(), Language::English, "alex".to_string()).unwrap();

        doc.move_block(2, first).unwrap();

        // Count occurrences of first in order
        let count = doc.order.iter().filter(|&&id| id == first).count();
        assert_eq!(count, 1);
    }

    #[test]
    fn move_block_block_id_from_different_document() {
        let mut doc1 = Document::new();
        let mut doc2 = Document::new();

        doc1.insert_block(0, BlockType::Paragraph, "Doc1 Block".to_string(), Language::English, "alex".to_string()).unwrap();
        let doc2_block = doc2.insert_block(0, BlockType::Paragraph, "Doc2 Block".to_string(), Language::English, "alex".to_string()).unwrap();

        // Try to move a block from doc2 into doc1
        let result = doc1.move_block(0, doc2_block);

        assert_eq!(result, Err(MoveError::InvalidKey { block: doc2_block }));
    }

    #[test]
    fn move_block_multiple_moves_in_sequence() {
        let mut doc = Document::new();
        let a = doc.insert_block(0, BlockType::Paragraph, "A".to_string(), Language::English, "alex".to_string()).unwrap();
        let b = doc.insert_block(1, BlockType::Paragraph, "B".to_string(), Language::English, "alex".to_string()).unwrap();
        let c = doc.insert_block(2, BlockType::Paragraph, "C".to_string(), Language::English, "alex".to_string()).unwrap();
        let d = doc.insert_block(3, BlockType::Paragraph, "D".to_string(), Language::English, "alex".to_string()).unwrap();

        // Initial: [A, B, C, D]
        doc.move_block(0, d).unwrap(); // [D, A, B, C]
        doc.move_block(3, a).unwrap(); // [D, B, C, A]
        doc.move_block(1, c).unwrap(); // [D, C, B, A]

        assert_eq!(doc.order[0], d);
        assert_eq!(doc.order[1], c);
        assert_eq!(doc.order[2], b);
        assert_eq!(doc.order[3], a);
    }

    #[test]
    fn move_block_does_not_affect_blocks_hashmap() {
        let mut doc = Document::new();
        let first = doc.insert_block(0, BlockType::Paragraph, "First".to_string(), Language::English, "alex".to_string()).unwrap();
        let second = doc.insert_block(1, BlockType::Paragraph, "Second".to_string(), Language::English, "alex".to_string()).unwrap();

        let blocks_count_before = doc.blocks.len();
        doc.move_block(0, second).unwrap();

        assert_eq!(doc.blocks.len(), blocks_count_before);
        assert!(doc.blocks.contains_key(&first));
        assert!(doc.blocks.contains_key(&second));
    }

    #[test]
    fn move_block_does_not_affect_revisions_hashmap() {
        let mut doc = Document::new();
        let first = doc.insert_block(0, BlockType::Paragraph, "First".to_string(), Language::English, "alex".to_string()).unwrap();
        doc.insert_block(1, BlockType::Paragraph, "Second".to_string(), Language::English, "alex".to_string()).unwrap();

        let revisions_count_before = doc.revisions.len();
        doc.move_block(0, first).unwrap();

        assert_eq!(doc.revisions.len(), revisions_count_before);
    }
}
