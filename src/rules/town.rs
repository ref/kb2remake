//! Towns: contracts, ships, scrolls, the siege engine and workers for hire.
//! `TownVisit` of TOWN.INC; the market is in `market.rs`.

use super::*;

const SIEGE_ENGINE_PRICE: i32 = 3000;
/// Price of one worker, in the order of `worker_name`.
const WORKER_PRICES: [u16; 4] = [500, 500, 800, 800];
/// The order of the hiring menu differs from the order of the tables.
const HIRING_ORDER: [usize; 4] = [CARPENTERS, WOODCUTTERS, DIGGERS, STONECUTTERS];

impl Game {
    /// The hero stays where he was, the town is only looked into.
    pub async fn visit_town<U: Ui>(&mut self, ui: &mut U, at: Pos) {
        let Some(town) = self.map().towns.iter().position(|t| t.at == at) else {
            // The original never stops looking for a town that is not there.
            return;
        };
        let place = (self.island, town);
        if !self.visited_towns.contains(&place) {
            self.visited_towns.push(place);
        }
        loop {
            let window = self.town_window(town, ui.hides_spent_rows());
            let keys: Vec<char> = window.choices.iter().map(|c| c.key).collect();
            let Some(n) = ui.ask(self, window).await else { return };
            match keys[n] {
                '1' => self.offer_contract(ui).await,
                '2' => self.trade_ship(ui, at).await,
                '3' => self.report_castle(ui, town).await,
                '4' => self.buy_scroll(ui, town).await,
                '5' if self.setup.rules.honest_prices && self.siege_engine => {
                    ui.notice(self, t!("town.engine_owned")).await;
                }
                '5' => {
                    if self.pay(ui, SIEGE_ENGINE_PRICE).await {
                        self.siege_engine = true;
                    }
                }
                '6' => self.hire_workers(ui, town).await,
                '7' => self.visit_market(ui, town).await,
                _ => self.find_relic(ui).await,
            }
        }
    }

    fn town_window(&self, town: usize, hide_spent: bool) -> Window {
        let here = &self.map().towns[town];
        let ship = if self.ship_owned {
            t!("town.give_up_ship").to_string()
        } else {
            t!("town.buy_ship", price = SHIP_PRICE)
        };
        let mut window = Window::new(t!("town.title", name = town_name(here.name)))
            .scene(Scene::Town)
            .line(t!("common.gold", gold = self.gold));
        if self.siege_engine {
            window = window.line(t!("town.engine_owned"));
        }
        let scroll = here.scroll;
        window = window
            .choice(t!("town.contract"))
            .choice(ship)
            .choice(t!("town.ask_castle"))
            .choice(t!("town.scroll", name = scroll_name(scroll), price = SCROLL_PRICES[scroll]))
            .choice(t!("town.engine", price = SIEGE_ENGINE_PRICE))
            .choice(t!("town.workers"))
            .choice(t!("town.goods"));
        // The first town of every island but the first hides an eighth key.
        // In 1993 it stays after the relic is taken and does nothing.
        if self.island > 0 && town == 0 && !(hide_spent && self.relics[self.island]) {
            window = window.choice(t!("town.something"));
        }
        window
    }

    /// `OfferContract`: the offers of the island come in turn.
    async fn offer_contract<U: Ui>(&mut self, ui: &mut U) {
        let island = self.island;
        let open = self.contracts[island]
            .map(|c| c.filter(|&(i, slot)| !self.islands[i].castles[slot].owned));
        if open.iter().all(Option::is_none) {
            ui.notice(self, t!("town.no_contracts")).await;
            self.quests[island] = 100;
            return;
        }
        let (offer, castle) = loop {
            let next = &mut self.session.contract_offer;
            *next = if *next >= 4 { 0 } else { *next + 1 };
            if let Some(castle) = open[*next] {
                break (*next, castle);
            }
        };
        let window = self.describe_contract(castle).line(t!("town.sign"));
        if ui.confirm(self, window).await {
            self.contract = Some((island, offer));
            ui.notice(self, t!("town.signed")).await;
        }
    }

    /// `BuyShip`: a ship at sea is kept, a moored one is given up for nothing.
    async fn trade_ship<U: Ui>(&mut self, ui: &mut U, town: Pos) {
        if self.ship_owned {
            if !self.aboard {
                self.abandon_ship();
            }
            return;
        }
        if !self.pay(ui, SHIP_PRICE).await {
            return;
        }
        // Water first, then a bridge, else the ship lands below and right.
        let at = around(town, 1)
            .find(|&p| (WATER..FOREST).contains(&self.tile(p)))
            .or_else(|| around(town, 1).find(|&p| self.tile(p) == ROAD))
            .unwrap_or((town.0 + 1, town.1 + 1));
        self.moor_ship(at);
        self.ship_owned = true;
    }

    /// Each town tells about the castle with the same number.
    async fn report_castle<U: Ui>(&mut self, ui: &mut U, town: usize) {
        let castle = &mut self.map_mut().castles[town];
        castle.reported = true;
        let mut window = Window::new(t!("common.castle_title", name = castle_name(castle.name)))
            .scene(Scene::Castle);
        window.lines = army::describe_guard(&castle.stacks);
        ui.tell(self, window).await;
    }

    /// `BuyScroll`.
    async fn buy_scroll<U: Ui>(&mut self, ui: &mut U, town: usize) {
        let scroll = self.map().towns[town].scroll;
        // The original counts the scrolls in a byte.
        let held = self.scrolls_held() as u8;
        if held >= self.scroll_capacity {
            ui.notice(self, t!("town.scrolls_full")).await;
            return;
        }
        if !self.pay(ui, SCROLL_PRICES[scroll]).await {
            return;
        }
        self.scrolls[scroll] = self.scrolls[scroll].wrapping_add(1);
        let left = self.scroll_capacity.wrapping_sub(held.wrapping_add(1));
        ui.notice(self, &t!("town.scrolls_left", n = left)).await;
    }

    /// `WorkerMarket`.
    async fn hire_workers<U: Ui>(&mut self, ui: &mut U, town: usize) {
        let mut marked = 0;
        loop {
            let mut window = Window::new(t!("town.hire_title"))
                .scene(Scene::Town)
                .line(t!("common.gold", gold = self.gold));
            window.columns = vec![
                t!("town.column_workers"),
                t!("town.column_price"),
                t!("town.column_stock"),
                t!("town.column_owned"),
            ];
            window.marked = marked;
            let offers = HIRING_ORDER.map(|kind| Offer {
                price: WORKER_PRICES[kind] as i32,
                stock: self.map().towns[town].workers[kind] as u16,
                whole: false,
            });
            for ((key, kind), offer) in ('1'..).zip(HIRING_ORDER).zip(&offers) {
                let cells = vec![
                    worker_name(kind).to_string(),
                    format!("${}", offer.price),
                    offer.stock.to_string(),
                    self.workers[kind].to_string(),
                ];
                window = window.row(key, None, cells, false);
            }
            let mut offers = offers.to_vec();
            let everybody: u16 = offers.iter().map(|o| o.stock).sum();
            if self.setup.rules.hire_all {
                let price = offers.iter().map(|o| o.price * o.stock as i32).sum();
                let cells =
                    vec![t!("town.everybody").into(), format!("${price}"), everybody.to_string(), String::new()];
                window = window.row('5', None, cells, false);
                offers.push(Offer { price, stock: (everybody > 0) as u16, whole: true });
            }
            let Some((n, quantity)) = ui.amount(self, window, &offers).await else { return };
            marked = n;
            let Offer { price, stock, whole } = offers[n];
            if whole {
                if quantity > 0 {
                    self.hire_everybody(ui, town).await;
                }
                continue;
            }
            let kind = HIRING_ORDER[n];
            let hired = self.take(ui, quantity, stock, price as u16, stock).await.unwrap_or(0);
            self.workers[kind] = self.workers[kind].wrapping_add(hired);
            let left = &mut self.map_mut().towns[town].workers[kind];
            *left = left.wrapping_sub(hired as u8);
        }
    }

    /// All or nobody. A poor hero is asked for a random part of each price, as if
    /// the workers were hired one kind after another.
    async fn hire_everybody<U: Ui>(&mut self, ui: &mut U, town: usize) {
        let stock = self.map().towns[town].workers;
        let mut cost = 0;
        for kind in HIRING_ORDER {
            cost += self.asked_price(WORKER_PRICES[kind] as i32 * stock[kind] as i32);
        }
        if !self.pay(ui, cost).await {
            return;
        }
        ui.cue(Cue::Purchase((cost / 10) as u16));
        for kind in HIRING_ORDER {
            self.workers[kind] = self.workers[kind].saturating_add(stock[kind] as u16);
        }
        self.map_mut().towns[town].workers = [0; 4];
    }

    async fn find_relic<U: Ui>(&mut self, ui: &mut U) {
        let island = self.island;
        if island == 0 || self.relics[island] {
            return;
        }
        let window = Window::new(t!("town.relic_title"))
            .scene(Scene::Tile(RELIC_TILES[island]))
            .line(t!("town.relic"));
        ui.tell(self, window).await;
        self.relics[island] = true;
    }
}

#[cfg(test)]
mod tests {
    use super::testing::{run, Script};
    use super::*;

    fn visit(game: &mut Game, script: &mut Script, town: usize) {
        let at = game.map().towns[town].at;
        run(game.visit_town(script, at));
    }

    #[test]
    fn contracts_come_in_turn_and_run_out() {
        let mut game = Game::new(0, 7);
        let mut script = Script::keys("1y1n");
        visit(&mut game, &mut script, 2);
        assert_eq!(game.contract, Some((0, 1)));
        assert_eq!(game.session.contract_offer, 2);
        assert_eq!(game.visited_towns, [(0, 2)]);
        for (i, slot) in game.contracts[0].into_iter().flatten() {
            game.islands[i].castles[slot].owned = true;
        }
        visit(&mut game, &mut Script::keys("1"), 2);
        assert_eq!(game.quests[0], 100);
        assert_eq!(game.visited_towns.len(), 1);
    }

    #[test]
    fn a_relic_is_found_once_and_its_row_goes_away() {
        let mut game = Game::new(0, 7);
        game.enter_island(1);
        let mut script = Script::keys("8");
        visit(&mut game, &mut script, 0);
        assert!(game.relics[1]);
        let rows: Vec<usize> = script.seen.iter().map(|w| w.choices.len()).collect();
        assert_eq!(rows, [8, 0, 7]);
    }

    #[test]
    fn a_ship_is_moored_by_the_town_and_given_up() {
        let mut game = Game::new(0, 7);
        game.gold = 10_000;
        let hero = game.hero;
        visit(&mut game, &mut Script::keys("2"), 0);
        let at = game.map().towns[0].at;
        assert!(game.ship_owned && game.tile(game.ship) == SHIP);
        assert!((game.ship.0 - at.0).abs() <= 1 && (game.ship.1 - at.1).abs() <= 1);
        assert_eq!((game.gold, game.hero), (10_000 - SHIP_PRICE, hero));
        let under = game.ship_background;
        visit(&mut game, &mut Script::keys("2"), 0);
        assert!(!game.ship_owned);
        assert_eq!(game.tile(game.ship), under);
    }

    #[test]
    fn workers_and_scrolls_are_sold_while_there_is_room() {
        let mut game = Game::new(0, 7);
        game.gold = 100_000;
        game.scrolls = [0; SCROLLS];
        game.scroll_capacity = 1;
        game.workers = [0; 4];
        let mut script = Script::keys("63\u{1b}44");
        script.numbers = [1].into();
        visit(&mut game, &mut script, 0);
        assert_eq!(game.workers, [0, 0, 0, 1]);
        assert_eq!(game.map().towns[0].workers[DIGGERS], WORKER_CAPACITIES[0][0][DIGGERS] - 1);
        assert_eq!(game.scrolls_held(), 1);
        let price = SCROLL_PRICES[game.map().towns[0].scroll];
        assert_eq!(game.gold, 100_000 - 800 - price);
        assert!(script.text().contains("You cannot take any more scrolls."));
    }

    #[test]
    fn everybody_is_hired_at_once_or_nobody() {
        let hire = |gold| {
            let mut game = Game::new(0, 3);
            game.gold = gold;
            game.map_mut().towns[0].workers = [1, 2, 3, 4];
            game.workers = [10; 4];
            let mut ui = Script { numbers: [1].into(), ..Script::keys("5") };
            run(game.hire_workers(&mut ui, 0));
            (game.gold, game.workers, game.map().towns[0].workers)
        };
        let full: i32 = [1, 2, 3, 4].iter().zip(WORKER_PRICES).map(|(n, p)| n * p as i32).sum();
        assert_eq!(hire(10_000), (10_000 - full, [11, 12, 13, 14], [0; 4]));
        assert_eq!(hire(5_001), (5_001, [10; 4], [1, 2, 3, 4]));
    }
}
