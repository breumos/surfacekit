//! Every change to a page is one of these operations. The editor, the API and an agent's tools all
//! send them here, so there is one set of rules, one history and one undo.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use surfacekit::{Block, PatchError};

use super::blueprint::Blueprint;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Operation {
    Insert { at: usize, block: Block },
    Set { block: String, settings: Map<String, Value> },
    Remove { block: String },
    Publish,
}

/// Who is asking. An agent is an actor with fewer rights, not a separate way in.
#[derive(Clone, Debug, Serialize)]
pub struct Actor {
    pub name: String,
    pub may_publish: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum Refusal {
    #[error("{0} may not publish; ask a person to review the draft")]
    NotAllowed(String),
    #[error("there is no component `{kind}`; use one of: {known}")]
    UnknownComponent { kind: String, known: String },
    #[error("there is no block `{0}`")]
    UnknownBlock(String),
    #[error(transparent)]
    Settings(#[from] PatchError),
}

#[derive(Default)]
pub struct Page {
    pub draft: Vec<Block>,
    pub published: Vec<Block>,
    pub history: Vec<Change>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Change {
    pub by: Actor,
    pub operation: Operation,
    /// The operation that takes this one back.
    pub undo: Option<Operation>,
}

impl Page {
    pub fn apply(&mut self, blueprint: &Blueprint, by: &Actor, operation: Operation) -> Result<&Change, Refusal> {
        let schema = |kind: &str| {
            blueprint.components.get(kind).map(|component| component.schema).ok_or_else(|| Refusal::UnknownComponent {
                kind: kind.into(),
                known: blueprint.components.keys().copied().collect::<Vec<_>>().join(", "),
            })
        };
        let position = |id: &str, blocks: &[Block]| {
            blocks.iter().position(|block| block.id == id).ok_or_else(|| Refusal::UnknownBlock(id.into()))
        };

        let undo = match operation.clone() {
            Operation::Insert { at, mut block } => {
                let settings = block.settings.as_object().cloned().unwrap_or_default();
                let schema = schema(&block.kind)?;
                block.settings = schema.patch(&(schema.default)(), settings)?;

                let undo = Operation::Remove { block: block.id.clone() };
                self.draft.insert(at.min(self.draft.len()), block);
                Some(undo)
            }
            Operation::Set { block, settings } => {
                let target = position(&block, &self.draft)?;
                let target = &mut self.draft[target];
                let before = settings.keys().map(|name| (name.clone(), target.settings[name].clone())).collect();

                target.settings = schema(&target.kind)?.patch(&target.settings, settings)?;
                Some(Operation::Set { block, settings: before })
            }
            Operation::Remove { block } => {
                let at = position(&block, &self.draft)?;
                Some(Operation::Insert { at, block: self.draft.remove(at) })
            }
            Operation::Publish => {
                if !by.may_publish {
                    return Err(Refusal::NotAllowed(by.name.clone()));
                }
                self.published.clone_from(&self.draft);
                None
            }
        };

        self.history.push(Change { by: by.clone(), operation, undo });
        Ok(&self.history[self.history.len() - 1])
    }
}
