use serde::{Deserialize, Serialize};

use crate::forking::{BranchID, ForkID, LoopID};

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ForkChoice {
    pub fork: ForkID,
    pub branch: BranchID,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LoopOrder {
    #[serde(rename = "loop")]
    pub loop_id: LoopID,
    pub branches: Vec<BranchID>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Variation {
    pub choices: Vec<ForkChoice>,
    pub loop_orders: Vec<LoopOrder>,
}

impl Variation {
    pub fn branch_of(&self, fork: &ForkID) -> Option<&BranchID> {
        self.choices.iter().find(|choice| &choice.fork == fork).map(|choice| &choice.branch)
    }

    pub fn order_of(&self, loop_id: &LoopID) -> Option<&[BranchID]> {
        self.loop_orders.iter().find(|order| &order.loop_id == loop_id).map(|order| order.branches.as_slice())
    }
}
