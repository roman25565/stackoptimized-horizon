//! StackOptimized 2.2 for Horizon 11cd443 (new mod format): per-item max stack sizes.
//!
//! `modify_default_components` sets `minecraft:max_stack_size` from `config/stackoptimized.toml`
//! once per item at load (the rules and safety checks live in `engine`). `/stackgui`,
//! `/setmaxstacksize <n>` and `/name` (operators) edit the config file; the next start reads it.
//! The mod runs on both sides: the clients need the same sizes to show and move stacks right.

mod engine;
mod guard;

use engine::{
    TR,
    gui::{self, Cell, Target},
    i18n,
};
use mod_api::text::TextStyle;
use mod_api::{
    AnvilUpdateEvent, ClientInformationUpdatedEvent, Command, CommandSource, DataLoadContext, DefaultComponentsBoundEvent, Flow, Hand, Hooks, HostSide,
    InteractionResult, ItemDurabilityCancelEvent, ItemStackedOnOtherEvent, LoopContext, RightClickBlockEvent,
    RightClickItemEvent, TriState, ItemStack,
    MenuClickedEvent, MenuClosedEvent, MenuReplace, ModifyDefaultComponentsEvent, RegisterCommandsEvent,
    RunModCommandEvent, ServerHost, ServerTickEvent, Text,
};
use std::{
    collections::HashMap,
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
};

/// The operator level the commands need (the old plugin checked "op").
const LEVEL: u8 = 2;
const WORDS: [&str; 3] = ["setmaxstacksize", "stackgui", "name"];

struct View {
    window: Option<i32>,
    targets: Vec<Target>,
}

#[derive(Default)]
struct State {
    views: HashMap<u128, View>,
    /// Asked in a command, opened at the next tick.
    pending: Vec<u128>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);
static ACTIVE: AtomicBool = AtomicBool::new(false);

fn with_state<T>(f: impl FnOnce(&mut State) -> T) -> T {
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let out = f(s.get_or_insert_with(State::default));
    let s = s.as_ref().expect("made");
    ACTIVE.store(!s.views.is_empty() || !s.pending.is_empty(), Relaxed);
    out
}

fn styled(text: &str, color: &str) -> Text {
    let mut style = TextStyle::default();
    style.color = Some(color.to_owned());
    style.italic = Some(false);
    Text::literal(text.to_owned()).with_style(style)
}

fn feedback(host: &mut dyn ServerHost, lang: i18n::Lang, line: &str, color: &str) {
    let line = TR.tr(lang, line);
    let _ = host.commands().feedback(styled(&line, color));
}

fn tell(host: &mut dyn ServerHost, uuid: u128, line: &str, color: &str) {
    let line = TR.tr(i18n::lang_of(uuid), line);
    if let Some(p) = host.player(uuid) {
        let _ = p.tell(host, styled(&line, color));
    }
}

fn stack(host: &dyn ServerHost, lang: i18n::Lang, cell: &Cell) -> Option<ItemStack> {
    let id = mod_api::Identifier::parse(&cell.icon).ok()?;
    let max = host.max_stack_size(host.item_key(&id)?).unwrap_or(64).max(1);
    let mut s = ItemStack::new(host.item_key(&id)?, cell.count.clamp(1, max))?;
    let lore: Vec<Text> = cell.lore.iter().map(|(t, c)| styled(&TR.tr(lang, t), c)).collect();
    let _ = s.set_display(host, Some(&styled(&TR.tr(lang, &cell.title), "gold")), &lore);
    Some(s)
}

/// The menu's items and what each slot stands for, from the file.
fn layout(host: &dyn ServerHost, lang: i18n::Lang) -> Result<(Vec<Option<ItemStack>>, Vec<Target>), String> {
    let m = engine::get();
    let cells = m.cells(&m.pending()?);
    let items = cells.iter().map(|c| stack(host, lang, c)).collect();
    Ok((items, cells.into_iter().map(|c| c.target).collect()))
}

/// The item id in the player's main hand.
fn held(host: &dyn ServerHost, player: mod_api::PlayerRef) -> Option<String> {
    let living = host.living(player.entity())?;
    let s = living.hand_item(host, Hand::Main)?;
    Some(s.item().id(host))
}

/// A menu slot below the menu's own `size` slots: the player's inventory index (9..36 the
/// inventory rows, then 0..9 the hotbar).
fn inventory_slot(size: usize, slot: i32) -> Option<usize> {
    let s = usize::try_from(slot).ok()?.checked_sub(size)?;
    match s {
        0..27 => Some(s + 9),
        27..36 => Some(s - 27),
        _ => None,
    }
}

fn no_room(host: &mut dyn ServerHost, uuid: u128) {
    let line = TR.tr(i18n::lang_of(uuid), "Free an inventory slot: this item is used one at a time");
    if let Some(p) = host.player(uuid) {
        let _ = p.action_bar(host, styled(&line, "yellow"));
    }
}

/// Items split before a click on a block; every other one is split before its use in the air,
/// which comes after the block's.
fn acts_on_blocks(id: &str) -> bool {
    id == "minecraft:powder_snow_bucket" || (id.starts_with("create:") && !id.ends_with("_bucket"))
}

#[derive(Default)]
struct StackOptimized;

#[mod_api::horizon_mod]
impl Hooks for StackOptimized {
    fn modify_default_components(&self, _: &dyn DataLoadContext, event: &mut ModifyDefaultComponentsEvent<'_>) {
        engine::modify_default_components(event.item, event.components);
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        // Horizon allows only lowercase command words, so no `setMaxStackSize`.
        for usage in ["setmaxstacksize <size:integer>", "stackgui", "name"] {
            event.commands.push(Command::op(usage, LEVEL));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> mod_api::Flow {
        let Some(word) = event.command.literals.first().cloned() else {
            return mod_api::Flow::Continue;
        };
        if !WORDS.contains(&word.as_str()) {
            return mod_api::Flow::Continue;
        }
        let CommandSource::Player { player, .. } = event.source else {
            feedback(host, i18n::Lang::En, "Only players can use this command.", "red");
            return mod_api::Flow::Cancel;
        };
        let player = *player;
        let uuid = player.uuid();
        let lang = i18n::lang_of(uuid);
        if event.source.permission().level() < LEVEL {
            feedback(host, lang, "You don't have permission to use this command.", "red");
            return mod_api::Flow::Cancel;
        }
        let m = engine::get();
        match word.as_str() {
            "stackgui" => with_state(|s| {
                s.pending.retain(|p| *p != uuid);
                s.pending.push(uuid);
            }),
            "name" => match held(&*host, player) {
                Some(item) => {
                    let line = match m.pending() {
                        Ok(rules) => m.describe(&rules, &item),
                        Err(e) => e,
                    };
                    feedback(host, lang, &line, "green");
                }
                None => feedback(host, lang, "Hold an item in your hand.", "red"),
            },
            _ => {
                let Some(item) = held(&*host, player) else {
                    feedback(host, lang, "Hold an item in your hand.", "red");
                    return mod_api::Flow::Cancel;
                };
                let size = match event.command.argument("size") {
                    Some(mod_api::CommandArgumentValue::Integer(n)) => i64::from(*n),
                    _ => {
                        feedback(host, lang, "Usage: /setmaxstacksize <1..99>", "red");
                        return mod_api::Flow::Cancel;
                    }
                };
                match m.set_item(&item, Some(size)) {
                    Ok(line) => feedback(host, lang, &line, "green"),
                    Err(e) => feedback(host, lang, &e, "red"),
                }
            }
        }
        mod_api::Flow::Cancel
    }

    fn default_components_bound(&self, host: HostSide, _: &mut DefaultComponentsBoundEvent) {
        match host {
            HostSide::Server(host) => guard::learn_bundles(&*host),
            HostSide::Client(host) => guard::learn_bundles(&*host),
        }
    }

    /// After every gate (AuthMe, the perks): a refused use must not touch the stack.
    #[listener(priority = -100)]
    fn right_click_item(&self, host: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
        let HostSide::Server(host) = host else { return Flow::Continue };
        if guard::before_use(host, event.click.player, event.click.hand, event.click.stack) == guard::Use::Go {
            return Flow::Continue;
        }
        no_room(host, event.click.player);
        *event.cancellation_result = InteractionResult::Fail;
        Flow::Cancel
    }

    /// A powder snow bucket and Create's tools act on the block clicked.
    #[listener(priority = -100)]
    fn right_click_block(&self, host: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        let HostSide::Server(host) = host else { return Flow::Continue };
        let Some(stack) = event.click.stack else { return Flow::Continue };
        if stack.count() < 2 || !acts_on_blocks(&stack.item().id(&*host).to_string()) {
            return Flow::Continue;
        }
        if guard::before_use(host, event.click.player, event.click.hand, stack) == guard::Use::NoRoom {
            no_room(host, event.click.player);
            *event.use_item = TriState::False;
        }
        Flow::Continue
    }

    fn item_durability_cancel(&self, _: &mut dyn ServerHost, event: &mut ItemDurabilityCancelEvent<'_>) -> Flow {
        if let Some(uuid) = event.player {
            guard::wearing(uuid, event.stack);
        }
        Flow::Continue
    }

    fn item_stacked_on_other(&self, _: &dyn LoopContext, event: &mut ItemStackedOnOtherEvent<'_, '_>) -> Flow {
        guard::bundle_click(event.event)
    }

    fn anvil_update(&self, _: HostSide, event: &mut AnvilUpdateEvent<'_>) -> Flow {
        guard::anvil(event.update);
        Flow::Continue
    }

    /// Each tick: two atomic loads while no menu is asked for and no stack was used.
    fn server_tick(&self, host: &mut dyn ServerHost, _event: &mut ServerTickEvent<'_>) {
        guard::tick(host);
        if !ACTIVE.load(Relaxed) {
            return;
        }
        let pending = with_state(|s| std::mem::take(&mut s.pending));
        for uuid in pending {
            let lang = i18n::lang_of(uuid);
            match layout(&*host, lang) {
                Ok((items, targets)) => {
                    let title = Text::literal(TR.tr(lang, gui::TITLE));
                    match host.open_menu(uuid, gui::ROWS, title, items, MenuReplace::CloseFirst) {
                        Ok(Some(window)) => with_state(|s| {
                            s.views.insert(uuid, View { window: Some(window), targets });
                        }),
                        Ok(None) => {}
                        Err(e) => eprintln!("[StackOptimized] the menu could not open: {e:?}"),
                    }
                }
                Err(e) => tell(host, uuid, &e, "red"),
            }
        }
    }

    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut MenuClickedEvent) {
        let (uuid, window, slot, button, mode) = (event.uuid, event.window, event.slot, event.button, event.mode);
        let target = with_state(|s| {
            let view = s.views.get(&uuid).filter(|v| v.window == Some(window))?;
            Some(usize::try_from(slot).ok().and_then(|i| view.targets.get(i).cloned()))
        });
        let Some(target) = target else {
            return;
        };
        let m = engine::get();
        let result = match target {
            Some(target) => m.click_cell(&target, gui::click(mode, button)),
            // The player's own items below the menu: add the clicked one.
            None => {
                let item = inventory_slot(gui::SIZE, slot).and_then(|i| {
                    let p = host.player(uuid)?;
                    let slots = p.inventory_slots(&*host)?;
                    slots.into_iter().find(|(n, _)| *n as usize == i).map(|(_, s)| s.item().id(&*host))
                });
                match item {
                    Some(item) if matches!(mode, 0 | 1) => m.add_item(&item),
                    _ => Ok(None),
                }
            }
        };
        match result {
            Ok(Some(line)) => tell(host, uuid, &line, "green"),
            Ok(None) => {}
            Err(e) => tell(host, uuid, &e, "red"),
        }
        if let Ok((items, targets)) = layout(&*host, i18n::lang_of(uuid)) {
            with_state(|s| {
                if let Some(v) = s.views.get_mut(&uuid) {
                    v.targets = targets;
                }
            });
            let _ = host.menu_set_items(uuid, window, items);
        }
    }

    fn menu_closed(&self, _host: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        with_state(|s| {
            if s.views.get(&event.uuid).is_some_and(|v| v.window == Some(event.window)) {
                s.views.remove(&event.uuid);
            }
        });
    }

    fn client_information_updated(&self, _host: &mut dyn ServerHost, event: &mut ClientInformationUpdatedEvent<'_>) {
        i18n::set_lang(event.player, &event.new.language);
    }
}
