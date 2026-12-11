use ferrum_command::argument_types::FromStringReader;
use ferrum_command::argument_types::argument_type::{ArgumentType, JavaClientArgumentType};
use ferrum_command::context::command_context::CommandContext;
use ferrum_command::errors::command_syntax_error::CommandSyntaxError;
use ferrum_command::source::CommandSource;
use ferrum_command::string_reader::StringReader;
use ferrum_command::suggestion::suggestions::{Suggestions, SuggestionsBuilder};
use ferrum_protocol::java::client::play::SuggestionProviders;
use ferrum_util::identifier::Identifier;

pub struct TemplateNameArgumentType;

impl<S: CommandSource> ArgumentType<S> for TemplateNameArgumentType {
    type Item = String;

    fn parse(&self, reader: &mut StringReader) -> Result<Self::Item, CommandSyntaxError> {
        let identifier = Identifier::from_reader(reader)?;
        Ok(identifier.path().to_string())
    }

    fn list_suggestions(
        &self,
        _context: &CommandContext<S>,
        builder: SuggestionsBuilder,
    ) -> Suggestions {
        let names = ferrum_world::generation::structure::template::all_template_names();
        builder
            .filter_and_suggest_iter(names.iter().map(|n| format!("minecraft:{n}")))
            .build()
    }

    fn client_side_parser(&'_ self) -> JavaClientArgumentType {
        JavaClientArgumentType::ResourceLocation
    }

    fn override_suggestion_providers(&self) -> Option<SuggestionProviders> {
        Some(SuggestionProviders::AskServer)
    }

    fn examples(&self) -> Vec<String> {
        vec!["igloo/top".to_string()]
    }
}
