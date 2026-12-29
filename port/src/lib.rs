//! Native fake-player lifecycle commands for Starling 0.9.3 / Sunrise.
//!
//! This first port milestone creates and removes real Sunrise fake players.
//! It does not yet implement the original datapack's combat behaviour.

use mod_api::{
    self, Command, CommandArgumentValue, CommandSource, Hooks, LevelRef, PlayerRef,
    RegisterCommandsEvent, ServerHost, Text,
};
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicU64, Ordering};

const MAX_BOTS: usize = 32;
const MAX_SPAWN_PER_COMMAND: i32 = 8;
const UUID_PREFIX: u128 = 0x5350_4d50_4250_0000_0000_0000_0000_0000;
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone)]
struct Bot {
    player: PlayerRef,
    name: String,
}

#[derive(Default)]
struct PvPBotMod {
    bots: Arc<Mutex<Vec<Bot>>>,
}

fn issuer(host: &dyn ServerHost, source: &CommandSource) -> Result<(PlayerRef, LevelRef), Box<Text>> {
    let CommandSource::Player { player, .. } = source else {
        return Err(Text::literal("Run this command as a player inside a world.").into());
    };
    let level = player.entity().level(host)
        .ok_or_else(|| Box::new(Text::literal("Your current world is unavailable.")))?;
    Ok((*player, level))
}

fn feedback(host: &mut dyn ServerHost, message: impl Into<String>) -> Result<i32, Box<Text>> {
    match host.commands().feedback(Text::literal(message.into()), false) {
        Ok(()) => Ok(1),
        Err(_) => Err(Text::literal("Could not send command feedback.").into()),
    }
}

fn spawn(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    registry: &Arc<Mutex<Vec<Bot>>>,
    count: i32,
) -> Result<i32, Box<Text>> {
    if !(1..=MAX_SPAWN_PER_COMMAND).contains(&count) {
        return Err(Text::literal("Spawn count must be between 1 and 8.").into());
    }
    let (issuer, level) = issuer(host, source)?;
    let origin = issuer.entity().position(host)
        .ok_or_else(|| Box::new(Text::literal("Your position is unavailable.")))?;
    let rotation = issuer.entity().rotation(host).unwrap_or([0.0, 0.0]);

    let existing = registry.lock()
        .map_err(|_| Box::new(Text::literal("Bot registry is unavailable.")))?
        .len();
    let allowed = count.min((MAX_BOTS.saturating_sub(existing)) as i32);
    if allowed == 0 {
        return Err(Text::literal("The bot limit of 32 has been reached.").into());
    }

    let mut created = Vec::new();
    for _ in 0..allowed {
        let serial = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let uuid = UUID_PREFIX | u128::from(serial);
        let name = format!("SmpBot{:09}", serial % 1_000_000_000);

        let Some(bot) = host.fake_player(level, uuid, &name) else {
            break;
        };

        // Put each fake player beside the command issuer, not at the level origin.
        let offset = created.len() as f64;
        let position = [origin[0] + 1.5 + offset, origin[1], origin[2] + 1.5];
        if !bot.entity().teleport_to(host, position, Some(rotation)) {
            let _ = bot.remove_fake(host);
            break;
        }

        created.push(Bot { player: bot, name });
    }

    if created.is_empty() {
        return Err(Text::literal("No fake player could be created.").into());
    }

    let names = created.iter().map(|b| b.name.as_str()).collect::<Vec<_>>().join(", ");
    let created_count = created.len();
    registry.lock()
        .map_err(|_| Box::new(Text::literal("Bot registry is unavailable.")))?
        .extend(created);

    feedback(host, format!("Created {created_count} fake player(s): {names}"))
}

fn list(host: &mut dyn ServerHost, registry: &Arc<Mutex<Vec<Bot>>>) -> Result<i32, Box<Text>> {
    let records = registry.lock()
        .map_err(|_| Box::new(Text::literal("Bot registry is unavailable.")))?;
    if records.is_empty() {
        return feedback(host, "No PvP bots are tracked.");
    }
    let names = records.iter()
        .map(|bot| format!("{} [{}]", bot.name,
            if bot.player.is_fake(host).unwrap_or(false) { "active" } else { "stale" }))
        .collect::<Vec<_>>()
        .join(", ");
    feedback(host, format!("Tracked bots ({}): {names}", records.len()))
}

fn remove_one(host: &mut dyn ServerHost, registry: &Arc<Mutex<Vec<Bot>>>) -> Result<i32, Box<Text>> {
    let bot = registry.lock()
        .map_err(|_| Box::new(Text::literal("Bot registry is unavailable.")))?
        .pop();
    let Some(bot) = bot else {
        return Err(Text::literal("There are no tracked PvP bots to remove.").into());
    };
    let removed = bot.player.remove_fake(host);
    feedback(host, if removed {
        format!("Removed {}.", bot.name)
    } else {
        format!("{} was already gone; cleared its registry entry.", bot.name)
    })
}

fn remove_all(host: &mut dyn ServerHost, registry: &Arc<Mutex<Vec<Bot>>>) -> Result<i32, Box<Text>> {
    let bots = {
        let mut records = registry.lock()
            .map_err(|_| Box::new(Text::literal("Bot registry is unavailable.")))?;
        std::mem::take(&mut *records)
    };
    let removed = bots.iter().filter(|bot| bot.player.remove_fake(host)).count();
    feedback(host, format!("Removed {removed} fake player(s)."))
}

#[mod_api::sunrise_mod]
impl Hooks for PvPBotMod {
    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        let spawn_one = self.bots.clone();
        let spawn_many = self.bots.clone();
        let list_bots = self.bots.clone();
        let remove_bot = self.bots.clone();
        let remove_every_bot = self.bots.clone();

        event.commands.extend([
            Command::op("pvpbot spawn", 2)
                .executes(move |host, source, _| spawn(host, source, &spawn_one, 1)),
            Command::op("pvpbot spawn <count:integer(1,8)>", 2)
                .executes(move |host, source, command| {
                    let Some(CommandArgumentValue::Integer(count)) = command.argument("count") else {
                        return Err(Text::literal("Expected a bot count from 1 to 8.").into());
                    };
                    spawn(host, source, &spawn_many, *count)
                }),
            Command::op("pvpbot list", 2)
                .executes(move |host, _, _| list(host, &list_bots)),
            Command::op("pvpbot remove", 2)
                .executes(move |host, _, _| remove_one(host, &remove_bot)),
            Command::op("pvpbot remove all", 2)
                .executes(move |host, _, _| remove_all(host, &remove_every_bot)),
        ]);
    }
}
