use crate::command::context::command_context::CommandContext;
use crate::command::context::command_source::CommandSource;

pub use ferrum_command::node::*;

pub mod attached {
    pub use ferrum_command::node::attached::*;
    pub type AttachedNode =
        ferrum_command::node::attached::AttachedNode<crate::command::CommandSource>;
    pub type RootAttachedNode =
        ferrum_command::node::attached::RootAttachedNode<crate::command::CommandSource>;
    pub type LiteralAttachedNode =
        ferrum_command::node::attached::LiteralAttachedNode<crate::command::CommandSource>;
    pub type CommandAttachedNode =
        ferrum_command::node::attached::CommandAttachedNode<crate::command::CommandSource>;
    pub type ArgumentAttachedNode =
        ferrum_command::node::attached::ArgumentAttachedNode<crate::command::CommandSource>;
}

pub mod detached {
    pub use ferrum_command::node::detached::*;
    pub type DetachedNode =
        ferrum_command::node::detached::DetachedNode<crate::command::CommandSource>;
    pub type LiteralDetachedNode =
        ferrum_command::node::detached::LiteralDetachedNode<crate::command::CommandSource>;
    pub type CommandDetachedNode =
        ferrum_command::node::detached::CommandDetachedNode<crate::command::CommandSource>;
    pub type ArgumentDetachedNode =
        ferrum_command::node::detached::ArgumentDetachedNode<crate::command::CommandSource>;
}

pub mod tree {
    pub use ferrum_command::node::tree::*;
    pub type Tree = ferrum_command::node::tree::Tree<crate::command::CommandSource>;
}

pub mod dispatcher {
    pub use ferrum_command::dispatcher::*;
    pub type CommandDispatcher =
        ferrum_command::dispatcher::CommandDispatcher<crate::command::CommandSource>;
}

pub type Command = ferrum_command::node::Command<CommandSource>;
pub type Requirement = ferrum_command::node::Requirement<CommandSource>;
pub type Requirements = ferrum_command::node::Requirements<CommandSource>;
pub type RedirectModifier = ferrum_command::node::RedirectModifier<CommandSource>;
pub type RedirectModifierResult = ferrum_command::node::RedirectModifierResult<CommandSource>;
pub type RedirectModifierExecutor = ferrum_command::node::RedirectModifierExecutor<CommandSource>;

/// A struct implementing this trait is able to run with a given context.
pub trait CommandExecutor: Sync + Send {
    /// Executes this executor for a command.
    fn execute(&self, context: &CommandContext) -> ferrum_command::node::CommandExecutorResult;
}

pub struct CommandExecutorAdapter<T>(pub T);

impl<T: CommandExecutor> ferrum_command::node::CommandExecutor<CommandSource>
    for CommandExecutorAdapter<T>
{
    fn execute(
        &self,
        context: &ferrum_command::context::command_context::CommandContext<'_, CommandSource>,
    ) -> ferrum_command::node::CommandExecutorResult {
        self.0.execute(context)
    }
}

pub struct ArcCommandExecutorAdapter(pub std::sync::Arc<dyn CommandExecutor>);

impl ferrum_command::node::CommandExecutor<CommandSource> for ArcCommandExecutorAdapter {
    fn execute(
        &self,
        context: &ferrum_command::context::command_context::CommandContext<'_, CommandSource>,
    ) -> ferrum_command::node::CommandExecutorResult {
        self.0.execute(context)
    }
}
