use ferrum_macros::pumpkin_block;

use crate::block::{BlockBehaviour, PathComputationType};

#[pumpkin_block("minecraft:mud")]
pub struct MudBlock;

impl BlockBehaviour for MudBlock {
    fn is_pathfindable(
        &self,
        _state: &ferrum_data::BlockState,
        _computation_type: PathComputationType,
    ) -> bool {
        false
    }
}
