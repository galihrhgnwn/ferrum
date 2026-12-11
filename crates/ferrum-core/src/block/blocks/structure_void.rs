use ferrum_macros::ferrum_block;

use crate::block::BlockBehaviour;

#[ferrum_block("minecraft:structure_void")]
pub struct StructureVoidBlock;

impl BlockBehaviour for StructureVoidBlock {}
