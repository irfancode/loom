use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SyncOp {
    Insert {
        id: String,
        parent_id: Option<String>,
        position: usize,
        content: String,
        block_type: String,
    },
    Update {
        id: String,
        content: String,
        block_type: String,
    },
    Delete {
        id: String,
    },
    Move {
        id: String,
        new_parent: Option<String>,
        new_position: usize,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncDocument {
    pub page_id: String,
    pub ops: Vec<SyncOp>,
    pub version: u64,
    pub last_modified: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncState {
    pub blocks: HashMap<String, SyncBlock>,
    pub version: u64,
    pub site_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncBlock {
    pub id: String,
    pub parent_id: Option<String>,
    pub position: usize,
    pub content: String,
    pub block_type: String,
    pub deleted: bool,
    pub last_modified: u64,
}

impl SyncState {
    pub fn new(site_id: &str) -> Self {
        Self {
            blocks: HashMap::new(),
            version: 0,
            site_id: site_id.to_string(),
        }
    }

    pub fn apply_op(&mut self, op: &SyncOp) {
        self.version += 1;
        match op {
            SyncOp::Insert {
                id,
                parent_id,
                position,
                content,
                block_type,
            } => {
                let block = SyncBlock {
                    id: id.clone(),
                    parent_id: parent_id.clone(),
                    position: *position,
                    content: content.clone(),
                    block_type: block_type.clone(),
                    deleted: false,
                    last_modified: self.version,
                };
                self.blocks.insert(id.clone(), block);
            }
            SyncOp::Update {
                id,
                content,
                block_type,
            } => {
                if let Some(block) = self.blocks.get_mut(id) {
                    block.content = content.clone();
                    block.block_type = block_type.clone();
                    block.last_modified = self.version;
                }
            }
            SyncOp::Delete { id } => {
                if let Some(block) = self.blocks.get_mut(id) {
                    block.deleted = true;
                    block.last_modified = self.version;
                }
            }
            SyncOp::Move {
                id,
                new_parent,
                new_position,
            } => {
                if let Some(block) = self.blocks.get_mut(id) {
                    block.parent_id = new_parent.clone();
                    block.position = *new_position;
                    block.last_modified = self.version;
                }
            }
        }
    }

    pub fn apply_remote_ops(&mut self, ops: &[SyncOp]) -> Vec<SyncOp> {
        let mut new_ops = Vec::new();
        for op in ops {
            match op {
                SyncOp::Insert {
                    id,
                    parent_id,
                    position,
                    content,
                    block_type,
                } => {
                    if !self.blocks.contains_key(id) {
                        self.apply_op(op);
                        new_ops.push(SyncOp::Insert {
                            id: id.clone(),
                            parent_id: parent_id.clone(),
                            position: *position,
                            content: content.clone(),
                            block_type: block_type.clone(),
                        });
                    }
                }
                SyncOp::Update {
                    id,
                    content,
                    block_type,
                } => {
                    if let Some(existing) = self.blocks.get(id) {
                        if !existing.deleted {
                            self.apply_op(op);
                            new_ops.push(SyncOp::Update {
                                id: id.clone(),
                                content: content.clone(),
                                block_type: block_type.clone(),
                            });
                        }
                    }
                }
                SyncOp::Delete { id } => {
                    if self.blocks.contains_key(id) {
                        self.apply_op(op);
                        new_ops.push(SyncOp::Delete { id: id.clone() });
                    }
                }
                SyncOp::Move {
                    id,
                    new_parent,
                    new_position,
                } => {
                    if self.blocks.contains_key(id) {
                        self.apply_op(op);
                        new_ops.push(SyncOp::Move {
                            id: id.clone(),
                            new_parent: new_parent.clone(),
                            new_position: *new_position,
                        });
                    }
                }
            }
        }
        new_ops
    }

    pub fn get_active_blocks(&self) -> Vec<&SyncBlock> {
        let mut blocks: Vec<&SyncBlock> = self
            .blocks
            .values()
            .filter(|b| !b.deleted)
            .collect();
        blocks.sort_by(|a, b| a.position.cmp(&b.position));
        blocks
    }

    pub fn serialize(&self) -> Result<Vec<u8>> {
        Ok(serde_json::to_vec(self)?)
    }

    pub fn deserialize(data: &[u8]) -> Result<Self> {
        Ok(serde_json::from_slice(data)?)
    }
}

pub fn merge_changes(local: &mut SyncState, remote: &SyncState) -> Vec<SyncOp> {
    let mut merged = Vec::new();

    for (id, remote_block) in &remote.blocks {
        match local.blocks.get(id) {
            Some(local_block) => {
                if remote_block.last_modified > local_block.last_modified {
                    if remote_block.deleted {
                        merged.push(SyncOp::Delete { id: id.clone() });
                    } else {
                        merged.push(SyncOp::Update {
                            id: id.clone(),
                            content: remote_block.content.clone(),
                            block_type: remote_block.block_type.clone(),
                        });
                    }
                }
            }
            None => {
                if !remote_block.deleted {
                    merged.push(SyncOp::Insert {
                        id: id.clone(),
                        parent_id: remote_block.parent_id.clone(),
                        position: remote_block.position,
                        content: remote_block.content.clone(),
                        block_type: remote_block.block_type.clone(),
                    });
                }
            }
        }
    }

    for op in &merged {
        local.apply_op(op);
    }

    merged
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insert_and_get() {
        let mut state = SyncState::new("site-1");
        state.apply_op(&SyncOp::Insert {
            id: "block-1".to_string(),
            parent_id: None,
            position: 0,
            content: "Hello".to_string(),
            block_type: "text".to_string(),
        });

        let active = state.get_active_blocks();
        assert_eq!(active.len(), 1);
        assert_eq!(active[0].content, "Hello");
    }

    #[test]
    fn test_update_block() {
        let mut state = SyncState::new("site-1");
        state.apply_op(&SyncOp::Insert {
            id: "block-1".to_string(),
            parent_id: None,
            position: 0,
            content: "Hello".to_string(),
            block_type: "text".to_string(),
        });

        state.apply_op(&SyncOp::Update {
            id: "block-1".to_string(),
            content: "Updated".to_string(),
            block_type: "heading1".to_string(),
        });

        let active = state.get_active_blocks();
        assert_eq!(active[0].content, "Updated");
        assert_eq!(active[0].block_type, "heading1");
    }

    #[test]
    fn test_delete_block() {
        let mut state = SyncState::new("site-1");
        state.apply_op(&SyncOp::Insert {
            id: "block-1".to_string(),
            parent_id: None,
            position: 0,
            content: "Hello".to_string(),
            block_type: "text".to_string(),
        });

        state.apply_op(&SyncOp::Delete {
            id: "block-1".to_string(),
        });

        assert!(state.get_active_blocks().is_empty());
    }

    #[test]
    fn test_merge() {
        let mut local = SyncState::new("site-a");
        local.apply_op(&SyncOp::Insert {
            id: "block-1".to_string(),
            parent_id: None,
            position: 0,
            content: "Local".to_string(),
            block_type: "text".to_string(),
        });

        let mut remote = SyncState::new("site-b");
        remote.apply_op(&SyncOp::Insert {
            id: "block-1".to_string(),
            parent_id: None,
            position: 0,
            content: "Remote".to_string(),
            block_type: "text".to_string(),
        });
        remote.apply_op(&SyncOp::Insert {
            id: "block-2".to_string(),
            parent_id: None,
            position: 1,
            content: "Remote only".to_string(),
            block_type: "text".to_string(),
        });

        let merged = merge_changes(&mut local, &remote);
        assert!(merged.len() >= 1);
        assert_eq!(local.blocks.len(), 2);
    }

    #[test]
    fn test_serialize_deserialize() {
        let mut state = SyncState::new("test-site");
        state.apply_op(&SyncOp::Insert {
            id: "b1".to_string(),
            parent_id: None,
            position: 0,
            content: "test".to_string(),
            block_type: "text".to_string(),
        });

        let data = state.serialize().unwrap();
        let restored = SyncState::deserialize(&data).unwrap();
        assert_eq!(restored.blocks.len(), 1);
        assert_eq!(restored.blocks["b1"].content, "test");
    }
}
