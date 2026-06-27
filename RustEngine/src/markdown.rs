use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};

#[derive(Debug, Clone)]
pub struct Block {
    pub block_type: BlockType,
    pub content: String,
    pub level: usize,
    pub children: Vec<Block>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BlockType {
    Text,
    Heading { level: HeadingLevel },
    BulletList,
    NumberedList,
    Todo { checked: bool },
    Code { language: Option<String> },
    Quote,
    Divider,
    Image { alt: String, url: String },
    Link { url: String },
    Callout { emoji: String },
    Toggle,
    Table,
    Column,
}

pub struct MarkdownParser;

impl MarkdownParser {
    pub fn parse_to_blocks(markdown: &str) -> Vec<Block> {
        let parser = Parser::new(markdown);
        let mut blocks = Vec::new();
        let mut current_block = None;
        let mut list_stack: Vec<Vec<Block>> = Vec::new();

        for event in parser {
            match event {
                Event::Start(tag) => match tag {
                    Tag::Heading { level, .. } => {
                        current_block = Some(Block {
                            block_type: BlockType::Heading { level },
                            content: String::new(),
                            level: level as usize,
                            children: Vec::new(),
                        });
                    }
                    Tag::Paragraph => {
                        current_block = Some(Block {
                            block_type: BlockType::Text,
                            content: String::new(),
                            level: 0,
                            children: Vec::new(),
                        });
                    }
                    Tag::List(_) => {
                        list_stack.push(Vec::new());
                    }
                    Tag::Item => {
                        current_block = Some(Block {
                            block_type: BlockType::BulletList,
                            content: String::new(),
                            level: list_stack.len(),
                            children: Vec::new(),
                        });
                    }
                    Tag::CodeBlock(kind) => {
                        let lang = match kind {
                            pulldown_cmark::CodeBlockKind::Fenced(lang) => {
                                let l = lang.to_string();
                                if l.is_empty() { None } else { Some(l) }
                            }
                            _ => None,
                        };
                        current_block = Some(Block {
                            block_type: BlockType::Code { language: lang },
                            content: String::new(),
                            level: 0,
                            children: Vec::new(),
                        });
                    }
                    Tag::BlockQuote(_) => {
                        current_block = Some(Block {
                            block_type: BlockType::Quote,
                            content: String::new(),
                            level: 0,
                            children: Vec::new(),
                        });
                    }
                    _ => {}
                },
                Event::End(tag) => match tag {
                    TagEnd::Heading(_) | TagEnd::Paragraph => {
                        if let Some(block) = current_block.take() {
                            blocks.push(block);
                        }
                    }
                    TagEnd::Item => {
                        if let Some(block) = current_block.take() {
                            if let Some(stack) = list_stack.last_mut() {
                                stack.push(block);
                            }
                        }
                    }
                    TagEnd::List(_) => {
                        if let Some(items) = list_stack.pop() {
                            if !items.is_empty() {
                                blocks.push(Block {
                                    block_type: BlockType::BulletList,
                                    content: String::new(),
                                    level: 0,
                                    children: items,
                                });
                            }
                        }
                    }
                    TagEnd::CodeBlock => {
                        if let Some(block) = current_block.take() {
                            blocks.push(block);
                        }
                    }
                    TagEnd::BlockQuote(_) => {
                        if let Some(block) = current_block.take() {
                            blocks.push(block);
                        }
                    }
                    _ => {}
                },
                Event::Text(text) | Event::Code(text) => {
                    if let Some(ref mut block) = current_block {
                        block.content.push_str(&text);
                    }
                }
                Event::SoftBreak | Event::HardBreak => {
                    if let Some(ref mut block) = current_block {
                        block.content.push('\n');
                    }
                }
                Event::Rule => {
                    blocks.push(Block {
                        block_type: BlockType::Divider,
                        content: String::new(),
                        level: 0,
                        children: Vec::new(),
                    });
                }
                _ => {}
            }
        }

        blocks
    }

    pub fn blocks_to_markdown(blocks: &[Block]) -> String {
        let mut md = String::new();
        Self::write_blocks(blocks, &mut md, 0);
        md
    }

    fn write_blocks(blocks: &[Block], md: &mut String, depth: usize) {
        let indent = "  ".repeat(depth);

        for block in blocks {
            match &block.block_type {
                BlockType::Heading { level } => {
                    let prefix = "#".repeat(*level as usize);
                    md.push_str(&format!("{indent}{prefix} {}\n\n", block.content));
                }
                BlockType::Text => {
                    md.push_str(&format!("{indent}{}\n\n", block.content));
                }
                BlockType::BulletList => {
                    if !block.content.is_empty() {
                        md.push_str(&format!("{indent}- {}\n", block.content));
                    }
                    if !block.children.is_empty() {
                        Self::write_blocks(&block.children, md, depth + 1);
                    }
                }
                BlockType::Code { language } => {
                    let lang = language.as_deref().unwrap_or("");
                    md.push_str(&format!("{indent}```{lang}\n{}```\n\n", block.content));
                }
                BlockType::Quote => {
                    for line in block.content.lines() {
                        md.push_str(&format!("{indent}> {line}\n"));
                    }
                    md.push('\n');
                }
                BlockType::Divider => {
                    md.push_str(&format!("{indent}---\n\n"));
                }
                BlockType::Todo { checked } => {
                    let check = if *checked { "x" } else { " " };
                    md.push_str(&format!("{indent}- [{check}] {}\n", block.content));
                }
                BlockType::NumberedList => {
                    md.push_str(&format!("{indent}1. {}\n", block.content));
                }
                _ => {
                    md.push_str(&format!("{indent}{}\n\n", block.content));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_headings() {
        let md = "# Title\n\n## Subtitle\n\n### Section\n";
        let blocks = MarkdownParser::parse_to_blocks(md);
        assert_eq!(blocks.len(), 3);
        assert!(matches!(blocks[0].block_type, BlockType::Heading { level: HeadingLevel::H1 }));
        assert_eq!(blocks[0].content, "Title");
        assert!(matches!(blocks[1].block_type, BlockType::Heading { level: HeadingLevel::H2 }));
    }

    #[test]
    fn test_parse_paragraphs() {
        let md = "First paragraph.\n\nSecond paragraph.";
        let blocks = MarkdownParser::parse_to_blocks(md);
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].content, "First paragraph.");
    }

    #[test]
    fn test_parse_code_block() {
        let md = "```rust\nfn main() {}\n```";
        let blocks = MarkdownParser::parse_to_blocks(md);
        assert_eq!(blocks.len(), 1);
        assert!(matches!(
            blocks[0].block_type,
            BlockType::Code { language: Some(ref l) } if l == "rust"
        ));
        assert!(blocks[0].content.contains("fn main()"));
    }

    #[test]
    fn test_roundtrip() {
        let original = "# Hello\n\nThis is a **test**.\n\n```python\nprint(\"hi\")\n```\n\n- item 1\n- item 2\n";
        let blocks = MarkdownParser::parse_to_blocks(original);
        let result = MarkdownParser::blocks_to_markdown(&blocks);
        assert!(result.contains("# Hello"));
        assert!(result.contains("```python"));
    }
}
