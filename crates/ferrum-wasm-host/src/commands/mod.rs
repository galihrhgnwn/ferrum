use wasmtime::component::{Accessor, HasSelf, Resource};

use super::{AccessorExt, run_blocking};
use crate::state::{PluginHostState, WasmCommand, WasmCommandNode};
use crate::{
    commands::executor::{WasmCommandExecutor, WasmCommandSuggestionProvider},
    ferrum::{
        self,
        plugin::{
            command::{
                Arg, ArgumentType, Command, CommandNode, CommandSender, CommandSenderType,
                ConsumedArgs, PermissionLevel, StringType,
            },
            common::{BlockPos as WitBlockPos, Locale, Position},
            player::Player,
            text::TextComponent,
            world::World,
        },
    },
};
use ferrum_core::command::{
    argument_builder::{argument, literal},
    argument_types::{
        block::BlockArgumentType,
        block_predicate::BlockPredicateArgumentType,
        component::ComponentArgumentType,
        coordinates::{
            block_pos::BlockPosArgumentType, rotation::RotationArgumentType,
            vec2::Vec2ArgumentType, vec3::Vec3ArgumentType,
        },
        core::{
            bool::BoolArgumentType, double::DoubleArgumentType, float::FloatArgumentType,
            integer::IntegerArgumentType, long::LongArgumentType, string::StringArgumentType,
        },
        entity::EntityArgumentType,
        entity_anchor::EntityAnchorArgumentType,
        game_profile::GameProfileArgumentType,
        gamemode::GameModeArgumentType,
        identifier::IdentifierArgumentType,
        item::ItemStackArgumentType,
        item_predicate::ItemPredicateArgumentType,
        time::TimeArgumentType,
    },
};

pub mod executor;

impl ferrum::plugin::command::Host for PluginHostState {}

impl ferrum::plugin::command::HostConsumedArgs for PluginHostState {
    #[expect(clippy::too_many_lines)]
    fn get_value(
        &mut self,
        consumed_args: Resource<ConsumedArgs>,
        key: String,
    ) -> wasmtime::Result<Arg> {
        use crate::args::OwnedArg;

        let resource = self.get(&consumed_args)?;

        let Some(owned_arg) = resource.get(&key).cloned() else {
            return Ok(Arg::Simple(String::new()));
        };

        Ok(match owned_arg {
            OwnedArg::Simple(s) => Arg::Simple(s),
            OwnedArg::Msg(s) => Arg::Msg(s),
            OwnedArg::Bool(b) => Arg::Bool(b),
            OwnedArg::Item(s) => Arg::Item(s),
            OwnedArg::ItemPredicate(s) => Arg::ItemPredicate(s),
            OwnedArg::ResourceLocation(s) => Arg::ResourceLocation(s),
            OwnedArg::Block(s) => Arg::Block(s),
            OwnedArg::BlockPredicate(s) => Arg::BlockPredicate(s),
            OwnedArg::Time(t) => Arg::Time(t),
            OwnedArg::Num(n) => {
                use crate::args::{NotInBounds, Number};
                let convert_num = |n: Number| match n {
                    Number::F64(v) => ferrum::plugin::command::Number::Float64(v),
                    Number::F32(v) => ferrum::plugin::command::Number::Float32(v),
                    Number::I32(v) => ferrum::plugin::command::Number::Int32(v),
                    Number::I64(v) => ferrum::plugin::command::Number::Int64(v),
                };
                Arg::Num(n.map(convert_num).map_err(|e| match e {
                    NotInBounds::LowerBound(a, b) => {
                        ferrum::plugin::command::NotInBounds::LowerBound((
                            convert_num(a),
                            convert_num(b),
                        ))
                    }
                    NotInBounds::UpperBound(a, b) => {
                        ferrum::plugin::command::NotInBounds::UpperBound((
                            convert_num(a),
                            convert_num(b),
                        ))
                    }
                }))
            }
            OwnedArg::BlockPos(p) => Arg::BlockPos(WitBlockPos {
                x: p.0.x,
                y: p.0.y,
                z: p.0.z,
            }),
            OwnedArg::Pos3D(v) => Arg::Pos3d((v.x, v.y, v.z)),
            OwnedArg::Pos2D(v) => Arg::Pos2d((v.x, v.y)),
            OwnedArg::Rotation(a, b, c, d) => Arg::Rotation((a, b, c, d)),
            OwnedArg::GameMode(g) => Arg::Gamemode(match g {
                ferrum_util::GameMode::Survival => ferrum::plugin::common::GameMode::Survival,
                ferrum_util::GameMode::Creative => ferrum::plugin::common::GameMode::Creative,
                ferrum_util::GameMode::Adventure => ferrum::plugin::common::GameMode::Adventure,
                ferrum_util::GameMode::Spectator => ferrum::plugin::common::GameMode::Spectator,
            }),
            OwnedArg::Difficulty(d) => Arg::Difficulty(match d {
                ferrum_util::Difficulty::Peaceful => ferrum::plugin::server::Difficulty::Peaceful,
                ferrum_util::Difficulty::Easy => ferrum::plugin::server::Difficulty::Easy,
                ferrum_util::Difficulty::Normal => ferrum::plugin::server::Difficulty::Normal,
                ferrum_util::Difficulty::Hard => ferrum::plugin::server::Difficulty::Hard,
            }),
            OwnedArg::Players(players) => {
                let mut resources = Vec::new();
                for p in players {
                    if let Ok(r) = self.add(p) {
                        resources.push(r);
                    }
                }
                Arg::Players(resources)
            }
            OwnedArg::Particle(p) => Arg::Particle(format!("{p:?}")),
            OwnedArg::TextComponent(t) => Arg::TextComponent(self.add(t)?),
            OwnedArg::BossbarColor(c) => Arg::BossbarColor(match c {
                ferrum_core::world::bossbar::BossbarColor::Pink => {
                    ferrum::plugin::command::BossbarColor::Pink
                }
                ferrum_core::world::bossbar::BossbarColor::Blue => {
                    ferrum::plugin::command::BossbarColor::Blue
                }
                ferrum_core::world::bossbar::BossbarColor::Red => {
                    ferrum::plugin::command::BossbarColor::Red
                }
                ferrum_core::world::bossbar::BossbarColor::Green => {
                    ferrum::plugin::command::BossbarColor::Green
                }
                ferrum_core::world::bossbar::BossbarColor::Yellow => {
                    ferrum::plugin::command::BossbarColor::Yellow
                }
                ferrum_core::world::bossbar::BossbarColor::Purple => {
                    ferrum::plugin::command::BossbarColor::Purple
                }
                ferrum_core::world::bossbar::BossbarColor::White => {
                    ferrum::plugin::command::BossbarColor::White
                }
            }),
            OwnedArg::BossbarStyle(s) => Arg::BossbarStyle(match s {
                ferrum_core::world::bossbar::BossbarDivisions::NoDivision => {
                    ferrum::plugin::command::BossbarStyle::NoDivision
                }
                ferrum_core::world::bossbar::BossbarDivisions::Notches6 => {
                    ferrum::plugin::command::BossbarStyle::Notches6
                }
                ferrum_core::world::bossbar::BossbarDivisions::Notches10 => {
                    ferrum::plugin::command::BossbarStyle::Notches10
                }
                ferrum_core::world::bossbar::BossbarDivisions::Notches12 => {
                    ferrum::plugin::command::BossbarStyle::Notches12
                }
                ferrum_core::world::bossbar::BossbarDivisions::Notches20 => {
                    ferrum::plugin::command::BossbarStyle::Notches20
                }
            }),
            OwnedArg::SoundCategory(s) => Arg::SoundCategory(match s {
                ferrum_data::sound::SoundCategory::Master
                | ferrum_data::sound::SoundCategory::Ui => {
                    ferrum::plugin::command::SoundCategory::Master
                }
                ferrum_data::sound::SoundCategory::Music => {
                    ferrum::plugin::command::SoundCategory::Music
                }
                ferrum_data::sound::SoundCategory::Records => {
                    ferrum::plugin::command::SoundCategory::Records
                }
                ferrum_data::sound::SoundCategory::Weather => {
                    ferrum::plugin::command::SoundCategory::Weather
                }
                ferrum_data::sound::SoundCategory::Blocks => {
                    ferrum::plugin::command::SoundCategory::Blocks
                }
                ferrum_data::sound::SoundCategory::Hostile => {
                    ferrum::plugin::command::SoundCategory::Hostile
                }
                ferrum_data::sound::SoundCategory::Neutral => {
                    ferrum::plugin::command::SoundCategory::Neutral
                }
                ferrum_data::sound::SoundCategory::Players => {
                    ferrum::plugin::command::SoundCategory::Players
                }
                ferrum_data::sound::SoundCategory::Ambient => {
                    ferrum::plugin::command::SoundCategory::Ambient
                }
                ferrum_data::sound::SoundCategory::Voice => {
                    ferrum::plugin::command::SoundCategory::Voice
                }
            }),
            OwnedArg::DamageType(d) => Arg::DamageType(d.message_id.to_string()),
            OwnedArg::Effect(e) => Arg::Effect(e.minecraft_name.to_string()),
            OwnedArg::Enchantment(e) => Arg::Enchantment(e.name.to_string()),
            OwnedArg::Advancement(a) => Arg::Advancement(a.to_string()),
            OwnedArg::EntityAnchor(a) => Arg::EntityAnchor(match a {
                ferrum_core::command::argument_types::entity_anchor::EntityAnchor::Eyes => {
                    ferrum::plugin::command::EntityAnchor::Eyes
                }
                ferrum_core::command::argument_types::entity_anchor::EntityAnchor::Feet => {
                    ferrum::plugin::command::EntityAnchor::Feet
                }
            }),
            // These types don't have direct WIT resource mappings yet
            OwnedArg::Entities(_) | OwnedArg::Entity(_) | OwnedArg::GameProfiles(_) => {
                Arg::Simple(String::new())
            }
        })
    }

    fn drop(&mut self, rep: Resource<ConsumedArgs>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl ferrum::plugin::command::HostCommand for PluginHostState {
    fn new(
        &mut self,
        names: Vec<String>,
        description: String,
    ) -> wasmtime::Result<Resource<Command>> {
        self.add(WasmCommand::new(names, description))
            .map_err(|_| wasmtime::Error::msg("Failed to add command resource"))
    }

    fn then(
        &mut self,
        command: Resource<Command>,
        node: Resource<CommandNode>,
    ) -> wasmtime::Result<()> {
        let node_data = self.take(node)?;
        let command_res = self.get_mut(&command)?;
        let cmd = std::mem::replace(command_res, WasmCommand::new(Vec::new(), String::new()));
        *command_res = cmd.then(node_data);
        Ok(())
    }

    fn execute_with_handler_id(
        &mut self,
        command: Resource<Command>,
        handler_id: u32,
    ) -> wasmtime::Result<()> {
        let plugin = self
            .plugin
            .as_ref()
            .and_then(std::sync::Weak::upgrade)
            .ok_or_else(|| wasmtime::Error::msg("Plugin dropped"))?;
        let server = self
            .server
            .clone()
            .ok_or_else(|| wasmtime::Error::msg("Server not initialized"))?;

        let executor = WasmCommandExecutor {
            handler_id,
            plugin,
            server,
        };
        let command_res = self.get_mut(&command)?;
        let cmd = std::mem::replace(command_res, WasmCommand::new(Vec::new(), String::new()));
        *command_res = cmd.executes(executor);
        Ok(())
    }

    fn drop(&mut self, rep: Resource<Command>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl ferrum::plugin::command::HostCommandSender for PluginHostState {
    fn get_command_sender_type(
        &mut self,
        res: Resource<CommandSender>,
    ) -> wasmtime::Result<CommandSenderType> {
        let sender = self.get(&res)?.clone();
        match sender {
            ferrum_core::command::CommandSender::Console => Ok(CommandSenderType::Console),
            ferrum_core::command::CommandSender::Player(player) => {
                Ok(CommandSenderType::Player(self.add(player)?))
            }
            ferrum_core::command::CommandSender::CommandBlock(block_entity, world) => Ok(
                CommandSenderType::CommandBlock((self.add(block_entity)?, self.add(world)?)),
            ),
            ferrum_core::command::CommandSender::Dummy => Ok(CommandSenderType::Dummy),
        }
    }

    fn get_name(&mut self, sender: Resource<CommandSender>) -> wasmtime::Result<String> {
        Ok(self.get(&sender)?.to_string())
    }

    fn send_message(
        &mut self,
        sender: Resource<CommandSender>,
        text: Resource<TextComponent>,
    ) -> wasmtime::Result<()> {
        let component = self.take(text)?;
        self.get(&sender)?.send_message(component);
        Ok(())
    }

    fn send_system_message(
        &mut self,
        sender: Resource<CommandSender>,
        text: Resource<TextComponent>,
    ) -> wasmtime::Result<()> {
        let component = self.take(text)?;
        self.get(&sender)?.send_message(component);
        Ok(())
    }

    fn send_error(
        &mut self,
        sender: Resource<CommandSender>,
        text: Resource<TextComponent>,
    ) -> wasmtime::Result<()> {
        let component = self.take(text)?;
        self.get(&sender)?
            .send_message(component.color(ferrum_util::text::color::Color::Named(
                ferrum_util::text::color::NamedColor::Red,
            )));
        Ok(())
    }

    fn set_success_count(
        &mut self,
        sender: Resource<CommandSender>,
        count: i32,
    ) -> wasmtime::Result<()> {
        self.get_mut(&sender)?.set_success_count(count as u32);
        Ok(())
    }

    fn is_player(&mut self, sender: Resource<CommandSender>) -> wasmtime::Result<bool> {
        Ok(matches!(
            self.get(&sender)?,
            ferrum_core::command::CommandSender::Player(_)
        ))
    }

    fn is_console(&mut self, sender: Resource<CommandSender>) -> wasmtime::Result<bool> {
        Ok(matches!(
            self.get(&sender)?,
            ferrum_core::command::CommandSender::Console
        ))
    }

    fn as_player(
        &mut self,
        sender: Resource<CommandSender>,
    ) -> wasmtime::Result<Option<Resource<Player>>> {
        if let ferrum_core::command::CommandSender::Player(player) = &self.get(&sender)? {
            Ok(Some(self.add(player.clone()).map_err(|_| {
                wasmtime::Error::msg("Failed to add player resource")
            })?))
        } else {
            Ok(None)
        }
    }

    fn permission_level(
        &mut self,
        sender: Resource<CommandSender>,
    ) -> wasmtime::Result<PermissionLevel> {
        Ok(match self.get(&sender)?.permission_lvl() {
            ferrum_util::PermissionLvl::Zero => PermissionLevel::Zero,
            ferrum_util::PermissionLvl::One => PermissionLevel::One,
            ferrum_util::PermissionLvl::Two => PermissionLevel::Two,
            ferrum_util::PermissionLvl::Three => PermissionLevel::Three,
            ferrum_util::PermissionLvl::Four => PermissionLevel::Four,
        })
    }

    fn has_permission_level(
        &mut self,
        sender: Resource<CommandSender>,
        level: PermissionLevel,
    ) -> wasmtime::Result<bool> {
        let required = match level {
            PermissionLevel::Zero => ferrum_util::PermissionLvl::Zero,
            PermissionLevel::One => ferrum_util::PermissionLvl::One,
            PermissionLevel::Two => ferrum_util::PermissionLvl::Two,
            PermissionLevel::Three => ferrum_util::PermissionLvl::Three,
            PermissionLevel::Four => ferrum_util::PermissionLvl::Four,
        };
        Ok(self.get(&sender)?.permission_lvl() >= required)
    }

    fn position(&mut self, sender: Resource<CommandSender>) -> wasmtime::Result<Option<Position>> {
        Ok(self.get(&sender)?.position().map(|p| (p.x, p.y, p.z)))
    }

    fn world(
        &mut self,
        sender: Resource<CommandSender>,
    ) -> wasmtime::Result<Option<Resource<World>>> {
        if let Some(world) = self.get(&sender)?.world() {
            Ok(Some(self.add(world).map_err(|_| {
                wasmtime::Error::msg("Failed to add world resource")
            })?))
        } else {
            Ok(None)
        }
    }

    fn get_locale(&mut self, sender: Resource<CommandSender>) -> wasmtime::Result<Locale> {
        Ok(map_util_locale_to_wit(self.get(&sender)?.get_locale()))
    }

    fn should_receive_feedback(
        &mut self,
        sender: Resource<CommandSender>,
    ) -> wasmtime::Result<bool> {
        Ok(self.get(&sender)?.should_receive_feedback())
    }

    fn should_broadcast_console_to_ops(
        &mut self,
        sender: Resource<CommandSender>,
    ) -> wasmtime::Result<bool> {
        Ok(self.get(&sender)?.should_broadcast_console_to_ops())
    }

    fn should_track_output(&mut self, sender: Resource<CommandSender>) -> wasmtime::Result<bool> {
        Ok(self.get(&sender)?.should_track_output())
    }

    fn drop(&mut self, rep: Resource<CommandSender>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl ferrum::plugin::command::HostCommandSenderWithStore<PluginHostState>
    for HasSelf<PluginHostState>
{
    async fn has_permission(
        accessor: &Accessor<PluginHostState, Self>,
        sender: Resource<CommandSender>,
        node: String,
    ) -> wasmtime::Result<bool> {
        let sender = accessor.get_res(&sender)?;
        let server = accessor.server()?;

        run_blocking(accessor, move || sender.has_permission(&server, &node)).await
    }
}

impl ferrum::plugin::command::HostCommandNode for PluginHostState {
    fn literal(&mut self, name: String) -> wasmtime::Result<Resource<CommandNode>> {
        self.add(WasmCommandNode::Literal(literal(name)))
            .map_err(|_| wasmtime::Error::msg("Failed to add literal node"))
    }

    fn argument(
        &mut self,
        name: String,
        arg_type: ArgumentType,
    ) -> wasmtime::Result<Resource<CommandNode>> {
        let node = match arg_type {
            ArgumentType::Bool => WasmCommandNode::Argument(argument(name, BoolArgumentType)),
            ArgumentType::Float((min, max)) => WasmCommandNode::Argument(argument(
                name,
                FloatArgumentType::new(min.unwrap_or(f32::MIN), max.unwrap_or(f32::MAX)),
            )),
            ArgumentType::Double((min, max)) => WasmCommandNode::Argument(argument(
                name,
                DoubleArgumentType::new(min.unwrap_or(f64::MIN), max.unwrap_or(f64::MAX)),
            )),
            ArgumentType::Integer((min, max)) => WasmCommandNode::Argument(argument(
                name,
                IntegerArgumentType::new(min.unwrap_or(i32::MIN), max.unwrap_or(i32::MAX)),
            )),
            ArgumentType::Long((min, max)) => WasmCommandNode::Argument(argument(
                name,
                LongArgumentType::new(min.unwrap_or(i64::MIN), max.unwrap_or(i64::MAX)),
            )),
            ArgumentType::String(st) => match st {
                StringType::SingleWord => {
                    WasmCommandNode::Argument(argument(name, StringArgumentType::SingleWord))
                }
                StringType::Quotable => {
                    WasmCommandNode::Argument(argument(name, StringArgumentType::QuotablePhrase))
                }
                StringType::Greedy => {
                    WasmCommandNode::Argument(argument(name, StringArgumentType::GreedyPhrase))
                }
            },
            ArgumentType::Entities => {
                WasmCommandNode::Argument(argument(name, EntityArgumentType::Entities))
            }
            ArgumentType::Entity => {
                WasmCommandNode::Argument(argument(name, EntityArgumentType::Entity))
            }
            ArgumentType::Players => {
                WasmCommandNode::Argument(argument(name, EntityArgumentType::Players))
            }
            ArgumentType::GameProfile => {
                WasmCommandNode::Argument(argument(name, GameProfileArgumentType))
            }
            ArgumentType::BlockPos => {
                WasmCommandNode::Argument(argument(name, BlockPosArgumentType))
            }
            ArgumentType::Position3d => {
                WasmCommandNode::Argument(argument(name, Vec3ArgumentType::Default))
            }
            ArgumentType::Position2d => {
                WasmCommandNode::Argument(argument(name, Vec2ArgumentType::Default))
            }
            ArgumentType::BlockState => {
                WasmCommandNode::Argument(argument(name, BlockArgumentType))
            }
            ArgumentType::BlockPredicate => {
                WasmCommandNode::Argument(argument(name, BlockPredicateArgumentType))
            }
            ArgumentType::Item => WasmCommandNode::Argument(argument(name, ItemStackArgumentType)),
            ArgumentType::ItemPredicate => {
                WasmCommandNode::Argument(argument(name, ItemPredicateArgumentType))
            }
            ArgumentType::Component => {
                WasmCommandNode::Argument(argument(name, ComponentArgumentType))
            }
            ArgumentType::Rotation => {
                WasmCommandNode::Argument(argument(name, RotationArgumentType))
            }
            ArgumentType::ResourceLocation | ArgumentType::Resource(_) => {
                WasmCommandNode::Argument(argument(name, IdentifierArgumentType))
            }
            ArgumentType::EntityAnchor => {
                WasmCommandNode::Argument(argument(name, EntityAnchorArgumentType))
            }
            ArgumentType::Gamemode => {
                WasmCommandNode::Argument(argument(name, GameModeArgumentType))
            }
            ArgumentType::Difficulty => {
                WasmCommandNode::Argument(argument(name, StringArgumentType::SingleWord))
            }
            ArgumentType::Time(min) => {
                WasmCommandNode::Argument(argument(name, TimeArgumentType::new(min.unwrap_or(0))))
            }
            _ => {
                return Err(wasmtime::Error::msg(format!(
                    "Unimplemented argument type: {arg_type:?}"
                )));
            }
        };
        self.add(node)
            .map_err(|_| wasmtime::Error::msg("Failed to add argument node"))
    }

    fn then(
        &mut self,
        self_node: Resource<CommandNode>,
        node: Resource<CommandNode>,
    ) -> wasmtime::Result<()> {
        let child = self.take(node)?;
        let parent = self.get_mut(&self_node)?;
        let builder = std::mem::replace(parent, WasmCommandNode::Literal(literal("")));
        *parent = builder.then(child);
        Ok(())
    }

    fn execute_with_handler_id(
        &mut self,
        node: Resource<CommandNode>,
        handler_id: u32,
    ) -> wasmtime::Result<()> {
        let plugin = self
            .plugin
            .as_ref()
            .and_then(std::sync::Weak::upgrade)
            .ok_or_else(|| wasmtime::Error::msg("Plugin dropped"))?;
        let server = self
            .server
            .clone()
            .ok_or_else(|| wasmtime::Error::msg("Server not initialized"))?;

        let executor = WasmCommandExecutor {
            handler_id,
            plugin,
            server,
        };
        let resource = self.get_mut(&node)?;
        let builder = std::mem::replace(resource, WasmCommandNode::Literal(literal("")));
        *resource = builder.executes(executor);
        Ok(())
    }

    fn suggest_with_handler_id(
        &mut self,
        node: Resource<CommandNode>,
        handler_id: u32,
    ) -> wasmtime::Result<()> {
        let plugin = self
            .plugin
            .as_ref()
            .and_then(std::sync::Weak::upgrade)
            .ok_or_else(|| wasmtime::Error::msg("Plugin dropped"))?;
        let server = self
            .server
            .clone()
            .ok_or_else(|| wasmtime::Error::msg("Server not initialized"))?;

        let provider = WasmCommandSuggestionProvider {
            handler_id,
            plugin,
            server,
        };
        let resource = self.get_mut(&node)?;
        let builder = std::mem::replace(resource, WasmCommandNode::Literal(literal("")));
        *resource = builder.suggests(provider);
        Ok(())
    }

    fn require_with_handler_id(
        &mut self,
        _node: Resource<CommandNode>,
        _handler_id: u32,
    ) -> wasmtime::Result<()> {
        Err(wasmtime::Error::msg(
            "require_with_handler_id not implemented",
        ))
    }

    fn drop(&mut self, rep: Resource<CommandNode>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

#[expect(clippy::too_many_lines)]
const fn map_util_locale_to_wit(locale: ferrum_util::translation::Locale) -> Locale {
    match locale {
        ferrum_util::translation::Locale::AfZa => Locale::AfZa,
        ferrum_util::translation::Locale::ArSa => Locale::ArSa,
        ferrum_util::translation::Locale::AstEs => Locale::AstEs,
        ferrum_util::translation::Locale::AzAz => Locale::AzAz,
        ferrum_util::translation::Locale::BaRu => Locale::BaRu,
        ferrum_util::translation::Locale::Bar => Locale::Bar,
        ferrum_util::translation::Locale::BeBy => Locale::BeBy,
        ferrum_util::translation::Locale::BgBg => Locale::BgBg,
        ferrum_util::translation::Locale::BrFr => Locale::BrFr,
        ferrum_util::translation::Locale::Brb => Locale::Brb,
        ferrum_util::translation::Locale::BsBa => Locale::BsBa,
        ferrum_util::translation::Locale::CaEs => Locale::CaEs,
        ferrum_util::translation::Locale::CsCz => Locale::CsCz,
        ferrum_util::translation::Locale::CyGb => Locale::CyGb,
        ferrum_util::translation::Locale::DaDk => Locale::DaDk,
        ferrum_util::translation::Locale::DeAt => Locale::DeAt,
        ferrum_util::translation::Locale::DeCh => Locale::DeCh,
        ferrum_util::translation::Locale::DeDe => Locale::DeDe,
        ferrum_util::translation::Locale::ElGr => Locale::ElGr,
        ferrum_util::translation::Locale::EnAu => Locale::EnAu,
        ferrum_util::translation::Locale::EnCa => Locale::EnCa,
        ferrum_util::translation::Locale::EnGb => Locale::EnGb,
        ferrum_util::translation::Locale::EnNz => Locale::EnNz,
        ferrum_util::translation::Locale::EnPt => Locale::EnPt,
        ferrum_util::translation::Locale::EnUd => Locale::EnUd,
        ferrum_util::translation::Locale::EnUs => Locale::EnUs,
        ferrum_util::translation::Locale::Enp => Locale::Enp,
        ferrum_util::translation::Locale::Enws => Locale::Enws,
        ferrum_util::translation::Locale::EoUy => Locale::EoUy,
        ferrum_util::translation::Locale::EsAr => Locale::EsAr,
        ferrum_util::translation::Locale::EsCl => Locale::EsCl,
        ferrum_util::translation::Locale::EsEc => Locale::EsEc,
        ferrum_util::translation::Locale::EsEs => Locale::EsEs,
        ferrum_util::translation::Locale::EsMx => Locale::EsMx,
        ferrum_util::translation::Locale::EsUy => Locale::EsUy,
        ferrum_util::translation::Locale::EsVe => Locale::EsVe,
        ferrum_util::translation::Locale::Esan => Locale::Esan,
        ferrum_util::translation::Locale::EtEe => Locale::EtEe,
        ferrum_util::translation::Locale::EuEs => Locale::EuEs,
        ferrum_util::translation::Locale::FaIr => Locale::FaIr,
        ferrum_util::translation::Locale::FiFi => Locale::FiFi,
        ferrum_util::translation::Locale::FilPh => Locale::FilPh,
        ferrum_util::translation::Locale::FoFo => Locale::FoFo,
        ferrum_util::translation::Locale::FrCa => Locale::FrCa,
        ferrum_util::translation::Locale::FrFr => Locale::FrFr,
        ferrum_util::translation::Locale::FraDe => Locale::FraDe,
        ferrum_util::translation::Locale::FurIt => Locale::FurIt,
        ferrum_util::translation::Locale::FyNl => Locale::FyNl,
        ferrum_util::translation::Locale::GaIe => Locale::GaIe,
        ferrum_util::translation::Locale::GdGb => Locale::GdGb,
        ferrum_util::translation::Locale::GlEs => Locale::GlEs,
        ferrum_util::translation::Locale::HawUs => Locale::HawUs,
        ferrum_util::translation::Locale::HeIl => Locale::HeIl,
        ferrum_util::translation::Locale::HiIn => Locale::HiIn,
        ferrum_util::translation::Locale::HrHr => Locale::HrHr,
        ferrum_util::translation::Locale::HuHu => Locale::HuHu,
        ferrum_util::translation::Locale::HyAm => Locale::HyAm,
        ferrum_util::translation::Locale::IdId => Locale::IdId,
        ferrum_util::translation::Locale::IgNg => Locale::IgNg,
        ferrum_util::translation::Locale::IoEn => Locale::IoEn,
        ferrum_util::translation::Locale::IsIs => Locale::IsIs,
        ferrum_util::translation::Locale::Isv => Locale::Isv,
        ferrum_util::translation::Locale::ItIt => Locale::ItIt,
        ferrum_util::translation::Locale::JaJp => Locale::JaJp,
        ferrum_util::translation::Locale::JboEn => Locale::JboEn,
        ferrum_util::translation::Locale::KaGe => Locale::KaGe,
        ferrum_util::translation::Locale::KkKz => Locale::KkKz,
        ferrum_util::translation::Locale::KnIn => Locale::KnIn,
        ferrum_util::translation::Locale::KoKr => Locale::KoKr,
        ferrum_util::translation::Locale::Ksh => Locale::Ksh,
        ferrum_util::translation::Locale::KwGb => Locale::KwGb,
        ferrum_util::translation::Locale::LaLa => Locale::LaLa,
        ferrum_util::translation::Locale::LbLu => Locale::LbLu,
        ferrum_util::translation::Locale::LiLi => Locale::LiLi,
        ferrum_util::translation::Locale::Lmo => Locale::Lmo,
        ferrum_util::translation::Locale::LoLa => Locale::LoLa,
        ferrum_util::translation::Locale::LolUs => Locale::LolUs,
        ferrum_util::translation::Locale::LtLt => Locale::LtLt,
        ferrum_util::translation::Locale::LvLv => Locale::LvLv,
        ferrum_util::translation::Locale::Lzh => Locale::Lzh,
        ferrum_util::translation::Locale::MkMk => Locale::MkMk,
        ferrum_util::translation::Locale::MnMn => Locale::MnMn,
        ferrum_util::translation::Locale::MsMy => Locale::MsMy,
        ferrum_util::translation::Locale::MtMt => Locale::MtMt,
        ferrum_util::translation::Locale::Nah => Locale::Nah,
        ferrum_util::translation::Locale::NdsDe => Locale::NdsDe,
        ferrum_util::translation::Locale::NlBe => Locale::NlBe,
        ferrum_util::translation::Locale::NlNl => Locale::NlNl,
        ferrum_util::translation::Locale::NnNo => Locale::NnNo,
        ferrum_util::translation::Locale::NoNo => Locale::NoNo,
        ferrum_util::translation::Locale::OcFr => Locale::OcFr,
        ferrum_util::translation::Locale::Ovd => Locale::Ovd,
        ferrum_util::translation::Locale::PlPl => Locale::PlPl,
        ferrum_util::translation::Locale::PtBr => Locale::PtBr,
        ferrum_util::translation::Locale::PtPt => Locale::PtPt,
        ferrum_util::translation::Locale::QyaAa => Locale::QyaAa,
        ferrum_util::translation::Locale::RoRo => Locale::RoRo,
        ferrum_util::translation::Locale::Rpr => Locale::Rpr,
        ferrum_util::translation::Locale::RuRu => Locale::RuRu,
        ferrum_util::translation::Locale::RyUa => Locale::RyUa,
        ferrum_util::translation::Locale::SahSah => Locale::SahSah,
        ferrum_util::translation::Locale::SeNo => Locale::SeNo,
        ferrum_util::translation::Locale::SkSk => Locale::SkSk,
        ferrum_util::translation::Locale::SlSi => Locale::SlSi,
        ferrum_util::translation::Locale::SoSo => Locale::SoSo,
        ferrum_util::translation::Locale::SqAl => Locale::SqAl,
        ferrum_util::translation::Locale::SrCs => Locale::SrCs,
        ferrum_util::translation::Locale::SrSp => Locale::SrSp,
        ferrum_util::translation::Locale::SvSe => Locale::SvSe,
        ferrum_util::translation::Locale::Sxu => Locale::Sxu,
        ferrum_util::translation::Locale::Szl => Locale::Szl,
        ferrum_util::translation::Locale::TaIn => Locale::TaIn,
        ferrum_util::translation::Locale::ThTh => Locale::ThTh,
        ferrum_util::translation::Locale::TlPh => Locale::TlPh,
        ferrum_util::translation::Locale::TlhAa => Locale::TlhAa,
        ferrum_util::translation::Locale::Tok => Locale::Tok,
        ferrum_util::translation::Locale::TrTr => Locale::TrTr,
        ferrum_util::translation::Locale::TtRu => Locale::TtRu,
        ferrum_util::translation::Locale::UkUa => Locale::UkUa,
        ferrum_util::translation::Locale::ValEs => Locale::ValEs,
        ferrum_util::translation::Locale::VecIt => Locale::VecIt,
        ferrum_util::translation::Locale::ViVn => Locale::ViVn,
        ferrum_util::translation::Locale::YiDe => Locale::YiDe,
        ferrum_util::translation::Locale::YoNg => Locale::YoNg,
        ferrum_util::translation::Locale::ZhCn => Locale::ZhCn,
        ferrum_util::translation::Locale::ZhHk => Locale::ZhHk,
        ferrum_util::translation::Locale::ZhTw => Locale::ZhTw,
        ferrum_util::translation::Locale::ZlmArab => Locale::ZlmArab,
    }
}
