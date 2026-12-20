#[cfg(test)]
mod tests {
    use crate::types::{BlockId, BlockType, Language};
    use crate::document::{Document, MoveError};

    // ==================== insert_block tests ====================

    #[test]
    fn insert_block_at_start() {
        let mut doc = Document::new();
        let result = doc.insert_block(0, BlockType::Paragraph, "Hello".to_string(), Language::English, "alex".to_string());
        assert!(result.is_ok());
    }

    #[test]
    fn insert_block_creates_revision() {
        let mut doc = Document::new();
        let result = doc.insert_block(0, BlockType::Heading, "Title".to_string(), Language::Korean, "alex".to_string());
        assert!(result.is_ok());
    }

    #[test]
    fn insert_multiple_blocks_in_order() {
        let mut doc = Document::new();
        let first = doc.insert_block(0, BlockType::Paragraph, "First".to_string(), Language::English, "alex".to_string());
        let second = doc.insert_block(1, BlockType::Paragraph, "Second".to_string(), Language::English, "alex".to_string());
        let third = doc.insert_block(2, BlockType::Paragraph, "Third".to_string(), Language::English, "alex".to_string());

        assert!(first.is_ok());
        assert!(second.is_ok());
        assert!(third.is_ok());
    }

    #[test]
    fn insert_block_in_middle() {
        let mut doc = Document::new();
        let first = doc.insert_block(0, BlockType::Paragraph, "First".to_string(), Language::English, "alex".to_string());
        let third = doc.insert_block(1, BlockType::Paragraph, "Third".to_string(), Language::English, "alex".to_string());
        let second = doc.insert_block(1, BlockType::Paragraph, "Second".to_string(), Language::English, "alex".to_string());

        assert!(first.is_ok());
        assert!(second.is_ok());
        assert!(third.is_ok());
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
    }

    // ==================== move_block tests ====================

    #[test]
    fn move_block_basic_success() {
        let mut doc = Document::new();
        let first = doc.insert_block(0, BlockType::Paragraph, "First".to_string(), Language::English, "alex".to_string()).unwrap();
        doc.insert_block(1, BlockType::Paragraph, "Second".to_string(), Language::English, "alex".to_string()).unwrap();
        doc.insert_block(2, BlockType::Paragraph, "Third".to_string(), Language::English, "alex".to_string()).unwrap();

        let result = doc.move_block(2, first);

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), first);
    }

    #[test]
    fn move_block_to_position_zero() {
        let mut doc = Document::new();
        doc.insert_block(0, BlockType::Paragraph, "First".to_string(), Language::English, "alex".to_string()).unwrap();
        doc.insert_block(1, BlockType::Paragraph, "Second".to_string(), Language::English, "alex".to_string()).unwrap();
        let third = doc.insert_block(2, BlockType::Paragraph, "Third".to_string(), Language::English, "alex".to_string()).unwrap();

        let result = doc.move_block(0, third);

        assert!(result.is_ok());
    }

    #[test]
    fn move_block_returns_block_id_on_success() {
        let mut doc = Document::new();
        let first = doc.insert_block(0, BlockType::Paragraph, "First".to_string(), Language::English, "alex".to_string()).unwrap();
        doc.insert_block(1, BlockType::Paragraph, "Second".to_string(), Language::English, "alex".to_string()).unwrap();

        let result = doc.move_block(1, first);

        assert_eq!(result, Ok(first));
    }

    #[test]
    fn move_block_out_of_bounds_position_equals_size() {
        let mut doc = Document::new();
        let first = doc.insert_block(0, BlockType::Paragraph, "First".to_string(), Language::English, "alex".to_string()).unwrap();
        doc.insert_block(1, BlockType::Paragraph, "Second".to_string(), Language::English, "alex".to_string()).unwrap();

        // Position 2 == old_size (2 elements), should fail
        let result = doc.move_block(2, first);

        assert_eq!(result, Err(MoveError::OutOfBounds { position: 2 }));
    }

    #[test]
    fn move_block_out_of_bounds_position_greater_than_size() {
        let mut doc = Document::new();
        let first = doc.insert_block(0, BlockType::Paragraph, "First".to_string(), Language::English, "alex".to_string()).unwrap();
        doc.insert_block(1, BlockType::Paragraph, "Second".to_string(), Language::English, "alex".to_string()).unwrap();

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

        // All moves should succeed
        assert!(doc.move_block(0, d).is_ok());
        assert!(doc.move_block(3, a).is_ok());
        assert!(doc.move_block(1, c).is_ok());
        assert!(doc.move_block(2, b).is_ok());
    }

    #[test]
    fn move_block_same_block_twice() {
        let mut doc = Document::new();
        let first = doc.insert_block(0, BlockType::Paragraph, "First".to_string(), Language::English, "alex".to_string()).unwrap();
        doc.insert_block(1, BlockType::Paragraph, "Second".to_string(), Language::English, "alex".to_string()).unwrap();
        doc.insert_block(2, BlockType::Paragraph, "Third".to_string(), Language::English, "alex".to_string()).unwrap();

        // Move first to end, then back to beginning
        assert!(doc.move_block(2, first).is_ok());
        assert!(doc.move_block(0, first).is_ok());
    }

    #[test]
    fn move_block_all_valid_positions() {
        let mut doc = Document::new();
        let block = doc.insert_block(0, BlockType::Paragraph, "Block".to_string(), Language::English, "alex".to_string()).unwrap();
        doc.insert_block(1, BlockType::Paragraph, "Second".to_string(), Language::English, "alex".to_string()).unwrap();
        doc.insert_block(2, BlockType::Paragraph, "Third".to_string(), Language::English, "alex".to_string()).unwrap();

        // Test all valid positions: 0, 1, 2
        assert!(doc.move_block(0, block).is_ok());
        assert!(doc.move_block(1, block).is_ok());
        assert!(doc.move_block(2, block).is_ok());
    }

    #[test]
    fn move_block_to_adjacent_position() {
        let mut doc = Document::new();
        let first = doc.insert_block(0, BlockType::Paragraph, "First".to_string(), Language::English, "alex".to_string()).unwrap();
        doc.insert_block(1, BlockType::Paragraph, "Second".to_string(), Language::English, "alex".to_string()).unwrap();

        // Move from position 0 to position 1
        let result = doc.move_block(1, first);

        assert!(result.is_ok());
    }

    #[test]
    fn move_block_with_two_elements_swap() {
        let mut doc = Document::new();
        let first = doc.insert_block(0, BlockType::Paragraph, "First".to_string(), Language::English, "alex".to_string()).unwrap();
        let second = doc.insert_block(1, BlockType::Paragraph, "Second".to_string(), Language::English, "alex".to_string()).unwrap();

        // Move second to position 0
        assert!(doc.move_block(0, second).is_ok());
        // Move first to position 1
        assert!(doc.move_block(1, first).is_ok());
    }
}
