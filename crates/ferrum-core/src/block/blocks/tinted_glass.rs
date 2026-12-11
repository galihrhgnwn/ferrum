use ferrum_macros::ferrum_block;

use crate::block::BlockBehaviour;

#[ferrum_block("minecraft:tinted_glass")]
pub struct TintedGlassBlock;

impl BlockBehaviour for TintedGlassBlock {}
