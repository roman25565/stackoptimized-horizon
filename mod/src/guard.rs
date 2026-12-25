//! Keeps stacks of things vanilla never stacks honest: nothing is doubled, nothing is lost.
//!
//! The game's own code takes a filled bucket, a bundle or a sword for the only one in its slot:
//! emptying one bucket of five leaves one empty bucket, an item put into one of five bundles is
//! in all five, one hit wears five swords. So, on the server:
//!
//! * an item that is replaced or changed by its use is split off its stack right before the use
//!   ([`before_use`]); the rest waits in a free inventory slot and comes back at the end of the
//!   tick ([`tick`]) or once a drink is finished. Every state in between is an ordinary
//!   inventory, so a crash or a quit there loses and doubles nothing;
//! * wear goes to one item: the worn one leaves the stack, the others keep the wear they had
//!   ([`wearing`], [`tick`]);
//! * a stack of bundles isn't filled or emptied by a click ([`bundle_click`], both sides);
//! * the anvil uses up one enchanted book (or one tool), not the stack ([`anvil`]).
//!
//! Costs nothing while nobody uses such a stack: each hook ends at `count() < 2`.

use mod_api::item::menu::{AnvilUpdate, StackedOnOther};
use mod_api::{Flow, Hand, Host, ItemKey, ItemStack, PlayerRef, ServerHost};
use std::sync::{
    Mutex, RwLock,
    atomic::{AtomicBool, Ordering::Relaxed},
};

const OFF_HAND: u32 = 40;
/// The main inventory, back rows first: the free slot a rest waits in should not be the hotbar's.
const REST_SLOTS: [std::ops::Range<u32>; 2] = [9..36, 0..9];

/// What becomes of the hand once the item split off was used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum After {
    /// The rest of the stack goes back to the hand, what the use left goes to the inventory
    /// (an empty bucket), as vanilla does for a stack of empty buckets.
    Refill,
    /// The hand keeps what was used (a loaded crossbow).
    Keep,
}

/// How a stack of `id` must be used, if one at a time.
pub fn one_at_a_time(id: &str, damageable: bool) -> Option<After> {
    let path = id.split_once(':').map_or(id, |(_, path)| path);
    if path.ends_with("_bucket") {
        return Some(After::Refill);
    }
    if path == "bundle"
        || path.ends_with("_bundle")
        || matches!(id, "minecraft:crossbow" | "minecraft:carrot_on_a_stick" | "minecraft:warped_fungus_on_a_stick")
        // Create wears its tools itself, the whole stack at once.
        || (damageable && !id.starts_with("minecraft:"))
    {
        return Some(After::Keep);
    }
    None
}

struct Split {
    player: u128,
    slot: u32,
    rest_slot: u32,
    one: ItemStack,
    rest: ItemStack,
    after: After,
}

struct Worn {
    player: u128,
    before: ItemStack,
}

#[derive(Default)]
struct Waiting {
    splits: Vec<Split>,
    worn: Vec<Worn>,
}

static WAITING: Mutex<Waiting> = Mutex::new(Waiting { splits: Vec::new(), worn: Vec::new() });
static ACTIVE: AtomicBool = AtomicBool::new(false);

fn waiting<T>(f: impl FnOnce(&mut Waiting) -> T) -> T {
    let mut w = WAITING.lock().unwrap_or_else(|e| e.into_inner());
    let out = f(&mut w);
    ACTIVE.store(!w.splits.is_empty() || !w.worn.is_empty(), Relaxed);
    out
}

fn damageable(host: &dyn Host, stack: &ItemStack) -> bool {
    host.item_default_component(stack.item(), "minecraft:max_damage").is_some()
}

fn with_count(stack: &ItemStack, count: u32) -> Option<ItemStack> {
    let mut s = stack.clone();
    s.set_count(count).ok()?;
    Some(s)
}

fn at(slots: &[(u32, ItemStack)], slot: u32) -> Option<&ItemStack> {
    slots.iter().find(|(n, _)| *n == slot).map(|(_, s)| s)
}

/// Puts `stack` in a free slot of the main inventory and names the slot.
fn stow(host: &mut dyn ServerHost, player: PlayerRef, slots: &[(u32, ItemStack)], stack: &ItemStack) -> Option<u32> {
    let free: Vec<u32> = REST_SLOTS.into_iter().flatten().filter(|n| at(slots, *n).is_none()).collect();
    free.into_iter().find(|n| player.set_inventory_slot(host, *n, Some(stack.clone())).is_ok())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Use {
    /// Nothing to do, or done: the use goes on.
    Go,
    /// One must be split off and there is no free slot for the rest.
    NoRoom,
}

/// Right before the item in `hand` is used.
pub fn before_use(host: &mut dyn ServerHost, uuid: u128, hand: Hand, stack: &ItemStack) -> Use {
    if stack.count() < 2 {
        return Use::Go;
    }
    let id = stack.item().id(&*host).to_string();
    let Some(after) = one_at_a_time(&id, damageable(&*host, stack)) else {
        return Use::Go;
    };
    // A second click of the same tick: the first one's rest comes back first.
    settle(host, Some(uuid));
    let Some(player) = host.player(uuid) else { return Use::Go };
    if player.is_creative(&*host).unwrap_or(false) {
        return Use::Go;
    }
    let slot = match hand {
        Hand::Main => player.selected_slot(&*host).unwrap_or(0) as u32,
        _ => OFF_HAND,
    };
    let slots = player.inventory_slots(&*host).unwrap_or_default();
    let Some(held) = at(&slots, slot).filter(|s| s.count() > 1 && s.item() == stack.item()).cloned() else {
        return Use::Go;
    };
    let (Some(one), Some(rest)) = (with_count(&held, 1), with_count(&held, held.count() - 1)) else {
        return Use::Go;
    };
    let Some(rest_slot) = stow(host, player, &slots, &rest) else {
        return Use::NoRoom;
    };
    if player.set_inventory_slot(host, slot, Some(one.clone())).is_err() {
        let _ = player.set_inventory_slot(host, rest_slot, None);
        return Use::NoRoom;
    }
    waiting(|w| w.splits.push(Split { player: uuid, slot, rest_slot, one, rest, after }));
    Use::Go
}

/// Gives the rests back: of `only` one player, or of everybody who isn't in the middle of a use.
fn settle(host: &mut dyn ServerHost, only: Option<u128>) {
    let splits = waiting(|w| {
        let (now, later) = std::mem::take(&mut w.splits).into_iter().partition(|s| only.is_none_or(|p| p == s.player));
        w.splits = later;
        now
    });
    for s in splits {
        let s: Split = s;
        let Some(player) = host.player(s.player) else { continue };
        let using = host.living(player.entity()).and_then(|l| l.used_item_hand(&*host)).is_some();
        if using {
            // Still drinking the milk, or loading the crossbow.
            waiting(|w| w.splits.push(s));
            continue;
        }
        let slots = player.inventory_slots(&*host).unwrap_or_default();
        // The player moved the rest meanwhile: it is theirs, wherever it is.
        if at(&slots, s.rest_slot) != Some(&s.rest) {
            continue;
        }
        let hand = at(&slots, s.slot).cloned();
        if hand.as_ref() == Some(&s.one) {
            // The use changed nothing: one stack again.
            let Some(whole) = with_count(&s.one, s.rest.count() + 1) else { continue };
            if player.set_inventory_slot(host, s.rest_slot, None).is_ok()
                && player.set_inventory_slot(host, s.slot, Some(whole)).is_err()
            {
                let _ = player.set_inventory_slot(host, s.rest_slot, Some(s.rest));
            }
        } else if s.after == After::Refill {
            if player.set_inventory_slot(host, s.rest_slot, None).is_err() {
                continue;
            }
            if player.set_inventory_slot(host, s.slot, Some(s.rest.clone())).is_err() {
                let _ = player.set_inventory_slot(host, s.rest_slot, Some(s.rest));
            } else if let Some(left) = hand {
                let _ = player.give_stack(host, left);
            }
        }
    }
}

/// `stack`, a player's, is about to wear.
pub fn wearing(uuid: u128, stack: &ItemStack) {
    if stack.count() < 2 {
        return;
    }
    waiting(|w| {
        if !w.worn.iter().any(|x| x.player == uuid && x.before.item() == stack.item()) {
            w.worn.push(Worn { player: uuid, before: stack.clone() });
        }
    });
}

/// The end of the tick a stack was worn in: the wear stays on one item.
fn unshare_wear(host: &mut dyn ServerHost, worn: Worn) {
    let Some(player) = host.player(worn.player) else { return };
    let before = worn.before;
    let slots = player.inventory_slots(&*host).unwrap_or_default();
    let selected = player.selected_slot(&*host).unwrap_or(0) as u32;
    for slot in [selected, OFF_HAND, 36, 37, 38, 39] {
        let Some(now) = at(&slots, slot).filter(|s| s.same_item(&before)) else { continue };
        if now.count() == before.count() && now.damage() > before.damage() {
            let (Some(one), Some(rest)) = (with_count(now, 1), with_count(&before, before.count() - 1)) else { return };
            if player.update_inventory_slot(host, slot, one).is_ok() && stow(host, player, &slots, &rest).is_none() {
                // No free slot: at the player's feet, theirs to pick up.
                let _ = player.give_stack(host, rest);
            }
            return;
        }
        if now.count() + 1 == before.count() && now.damage() < before.damage() {
            // One broke, and the game made the others new: they keep the wear they had.
            if let Some(rest) = with_count(&before, now.count()) {
                let _ = player.update_inventory_slot(host, slot, rest);
            }
            return;
        }
    }
}

/// Each tick: one atomic load while nothing waits.
pub fn tick(host: &mut dyn ServerHost) {
    if !ACTIVE.load(Relaxed) {
        return;
    }
    for worn in waiting(|w| std::mem::take(&mut w.worn)) {
        unshare_wear(host, worn);
    }
    settle(host, None);
}

/// The bundle items, known once the item defaults are bound: a menu click has no item names.
static BUNDLES: RwLock<Vec<ItemKey>> = RwLock::new(Vec::new());

pub fn learn_bundles(host: &dyn Host) {
    let colors = crate::engine::COLORS.iter().map(|c| format!("minecraft:{c}_bundle"));
    let keys = std::iter::once("minecraft:bundle".to_owned())
        .chain(colors)
        .filter_map(|id| host.item_key(&mod_api::Identifier::parse(&id).ok()?))
        .collect();
    *BUNDLES.write().unwrap_or_else(|e| e.into_inner()) = keys;
}

/// A click with a stack of bundles moves the stack, as any other item's, and never what is in it.
pub fn bundle_click(event: &mut StackedOnOther<'_>) -> Flow {
    let clicked = event.clicked.item();
    let carried = event.carried.get().cloned();
    let many = |s: &Option<ItemStack>| {
        s.as_ref().is_some_and(|s| s.count() > 1 && BUNDLES.read().unwrap_or_else(|e| e.into_inner()).contains(&s.item()))
    };
    if !many(&clicked) && !many(&carried) {
        return Flow::Continue;
    }
    match (carried, clicked) {
        // Put down: all, or one with the right button.
        (Some(c), None) => {
            let n = if event.primary { c.count() } else { 1 };
            let left = event.clicked.safe_insert(Some(c), n);
            event.carried.set(left);
        }
        // Pick up: all, or half with the right button.
        (None, Some(s)) => {
            let n = if event.primary { s.count() } else { s.count().div_ceil(2) };
            let taken = event.clicked.safe_take(n, u32::MAX);
            event.carried.set(taken);
        }
        (Some(c), Some(s)) if c.is_stackable_with(&s) => {
            let n = if event.primary { c.count() } else { 1 };
            let left = event.clicked.safe_insert(Some(c), n);
            event.carried.set(left);
        }
        _ => {}
    }
    event.cancellation_result = true;
    Flow::Cancel
}

/// The anvil takes one book or tool off the right stack, and works on one item at a time.
pub fn anvil(update: &mut AnvilUpdate) {
    let Some(right) = &update.right else { return };
    if update.output.is_none() {
        return;
    }
    if update.left.count() > 1 {
        // One price would do the work on the whole stack.
        update.output = None;
        update.xp_cost = 0;
    } else if right.count() > 1 && update.material_cost == 0 {
        update.material_cost = 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_used_one_at_a_time() {
        for (id, damageable, want) in [
            ("minecraft:water_bucket", false, Some(After::Refill)),
            ("minecraft:milk_bucket", false, Some(After::Refill)),
            ("create:honey_bucket", false, Some(After::Refill)),
            ("minecraft:bucket", false, None),
            ("minecraft:red_bundle", false, Some(After::Keep)),
            ("minecraft:crossbow", true, Some(After::Keep)),
            ("minecraft:diamond_sword", true, None),
            ("create:sand_paper", true, Some(After::Keep)),
            ("create:wrench", false, None),
            ("minecraft:potion", false, None),
        ] {
            assert_eq!(one_at_a_time(id, damageable), want, "{id}");
        }
    }
}
