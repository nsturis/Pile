// Index module for search functionality
use tantivy::schema::*;
use tantivy::{Index, IndexWriter};

pub struct SearchIndex {
    index: Index,
    writer: Option<IndexWriter>,
}

impl SearchIndex {
    pub fn new(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let mut schema_builder = Schema::builder();
        
        schema_builder.add_text_field("path", TEXT | STORED);
        schema_builder.add_text_field("title", TEXT | STORED);
        schema_builder.add_text_field("content", TEXT | STORED);
        schema_builder.add_date_field("modified", STORED | FAST);
        
        let schema = schema_builder.build();
        
        let index = Index::create_in_dir(path, schema)?;
        
        Ok(SearchIndex {
            index,
            writer: None,
        })
    }
}