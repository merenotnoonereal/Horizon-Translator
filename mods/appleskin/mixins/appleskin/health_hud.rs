// The hunger bar, as AppleSkin draws it. Horizon lays out the health, armour and hunger rows as it always does
// (its own layout keeps the rows' heights and the hearts' blinking), then the exhaustion bar goes under the shanks
// and the saturation frames and the held food's flashing preview go over them. API 27.
fn appleskin_health_hud(
    game: &mut crate::game::Game<'_>,
    inputs: &horizon_client::hud_layout::HealthInputs,
    wi: i32,
    hi: i32,
    draws: &mut Option<Vec<horizon_client::hud_layout::GuiDraw>>,
) {
    use crate::game::kit_appleskin as m;
    use horizon_client::hud_layout::{Blend, GuiDraw};
    // Another mod drew the rows already, or this one is turned off.
    if draws.is_some() || !game.native_on(m::ID) {
        return;
    }
    let shown = m::Shown::read(|k| game.native_setting(m::ID, k));
    if !shown.any() {
        return;
    }
    let exhaustion = game.player.as_ref().map_or(0.0, |p| p.health.food.exhaustion);
    // The main hand's food if it can be eaten now, else the off hand's (as the original does).
    let food = |s: Option<&horizon_client::items::ItemStack>| {
        s.and_then(|s| game.items().get(&s.item))
            .filter(|i| i.food.is_some() && m::can_eat(inputs.food, i.can_always_eat))
            .and_then(|i| i.food)
    };
    let held = m::held_food(food(game.stack_in(game.selected)), food(game.offhand.as_ref()), shown.offhand);
    let mut out = game.health_hud.layout(inputs, wi, hi);
    let is_shank = |d: &GuiDraw| matches!(d, GuiDraw::Sprite { sprite, .. } if sprite.starts_with("hud/food_empty"));
    let icons: Vec<(i32, i32)> = out
        .iter()
        .filter(|d| is_shank(d))
        .filter_map(|d| match d {
            GuiDraw::Sprite { x, y, .. } => Some((*x, *y)),
            _ => None,
        })
        .collect();
    // The heart containers, as the layout drew them (rightmost first): health order is left to right, and the
    // absorption hearts come first, so only the last `containers` are the player's own.
    let is_heart = |d: &GuiDraw| {
        matches!(d, GuiDraw::Sprite { sprite, .. } if sprite.starts_with("hud/heart/") && sprite.contains("container") && !sprite.contains("vehicle"))
    };
    let mut hearts: Vec<(i32, i32)> = out
        .iter()
        .filter(|d| is_heart(d))
        .filter_map(|d| match d {
            GuiDraw::Sprite { x, y, .. } => Some((*x, *y)),
            _ => None,
        })
        .collect();
    let containers = ((inputs.max_health / 2.0).ceil() as usize).min(hearts.len());
    hearts.drain(..hearts.len() - containers);
    hearts.reverse();
    let bar = m::Bar {
        food: inputs.food,
        saturation: inputs.saturation,
        exhaustion,
        held,
        hunger_effect: inputs.hunger,
        tick: inputs.tick,
    };
    let (under, over) = m::bar(&icons, &bar, shown);
    let mut restored: Vec<m::Draw> = Vec::new();
    let kind = match inputs.kind {
        horizon_client::hud_layout::HeartKind::Normal => "normal",
        horizon_client::hud_layout::HeartKind::Poisoned => "poisoned",
        horizon_client::hud_layout::HeartKind::Withered => "withered",
        horizon_client::hud_layout::HeartKind::Frozen => "frozen",
    };
    // As the original: no estimate in peaceful, from 18 hunger up, or with poison, wither or Regeneration.
    let peaceful = game.level.difficulty_id() == 0;
    if shown.health && m::shows_health_estimate(inputs.food, kind, inputs.regeneration, peaceful) {
        let increment = held.map_or(0.0, |(nutrition, saturation)| {
            m::estimated_health(inputs.food, inputs.saturation, exhaustion, (nutrition, saturation), inputs.health < inputs.max_health)
        });
        restored = m::health_preview(&hearts, inputs.health, inputs.max_health, increment, kind, inputs.hardcore, inputs.tick);
    }
    let gui = |d: m::Draw| match d {
        m::Draw::Sprite { name, x, y, color } => GuiDraw::Sprite {
            sprite: std::borrow::Cow::Borrowed(name),
            x,
            y,
            w: 9,
            h: 9,
            region: None,
            color,
            blend: Blend::Textured,
        },
        m::Draw::Fill { x0, y0, x1, y1, color } => GuiDraw::Fill { x0, y0, x1, y1, color },
        m::Draw::Text { text, x, y, color } => GuiDraw::Text {
            text: horizon_client::text::Text::literal(&text),
            x,
            y,
            color,
            shadow: true,
        },
    };
    let at = out.iter().position(is_shank).unwrap_or(out.len());
    out.splice(at..at, under.into_iter().map(gui));
    out.extend(over.into_iter().chain(restored).map(gui));
    *draws = Some(out);
}
