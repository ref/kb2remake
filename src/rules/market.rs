//! `GoodsMarket` of TOWN.INC: buy goods in one town, sell them in another.

use super::*;

/// Prices and stock are set anew after this many moves away from the market.
const PRICES_LAST: u8 = 40;

impl Game {
    pub async fn visit_market<U: Ui>(&mut self, ui: &mut U, town: usize) {
        let place = (self.island, town);
        if self.session.market.town != Some(place) || self.session.market.age > PRICES_LAST {
            self.restock_market(town);
        }
        let mut buying = true;
        loop {
            let window = self.market_window(buying);
            let Some(n) = ui.ask(self, window).await else { break };
            if n == GOODS {
                buying = !buying;
            } else if !buying {
                self.sell_goods(ui, n).await;
            } else if !self.buy_goods(ui, n).await {
                break;
            }
        }
        self.session.market.age = 0;
        self.session.market.town = Some(place);
    }

    fn restock_market(&mut self, town: usize) {
        // The table is meant to be by goods, but the original takes the number
        // of the town: all goods of a town vary alike.
        let variation = GOODS_VARIATIONS[self.island][town];
        for (n, base) in GOODS_BASE_PRICES.into_iter().enumerate() {
            let stock = self.rng.next(100);
            self.session.market.stock[n] = if stock < 20 { 0 } else { stock as u8 };
            let sell = base - self.rng.next(variation);
            self.session.market.sell[n] = sell;
            self.session.market.buy[n] = sell + self.rng.next(variation);
        }
    }

    fn market_window(&self, buying: bool) -> Window {
        let market = &self.session.market;
        let mut window = Window::new(if buying { t!("market.buying") } else { t!("market.selling") })
            .scene(Scene::Town)
            .line(t!("common.gold", gold = self.gold));
        let count = if buying { t!("market.in_stock") } else { t!("market.owned") };
        window.columns = vec![t!("market.goods"), count, t!("market.buy_price"), t!("market.sell_price")];
        for n in 0..GOODS {
            let count = if buying { market.stock[n].to_string() } else { self.cargo[n].to_string() };
            let (buy, sell) = (format!("${}", market.buy[n]), format!("${}", market.sell[n]));
            let key = (b'1' + n as u8) as char;
            window = window.row(key, None, vec![goods_name(n).into(), count, buy, sell], false);
        }
        window.keyed('\t', if buying { t!("market.to_selling") } else { t!("market.to_buying") })
    }

    fn quantity_window(&self, n: usize, buying: bool, price: i32) -> Window {
        let goods = goods_name(n).to_lowercase();
        let title =
            if buying { t!("market.buy", goods = goods) } else { t!("market.sell", goods = goods) };
        Window::new(title)
            .line(t!("market.price", price = price, gold = self.gold))
            .line(t!("market.how_many"))
    }

    /// False throws the hero out of the market: the original does so both on
    /// Esc at the question and when the money does not suffice.
    async fn buy_goods<U: Ui>(&mut self, ui: &mut U, n: usize) -> bool {
        let stock = self.session.market.stock[n] as u16;
        let price = self.session.market.buy[n] as u16;
        let mut window = self.quantity_window(n, true, price as i32);
        window.price = ui.shows_hints().then_some(price as i32);
        // Enter with nothing typed buys 0, as in 1993.
        let Some(typed) = ui.number(self, window).await else { return false };
        let Some(bought) = self.take(ui, typed.unwrap_or(0), stock, price, stock).await else {
            return false;
        };
        self.cargo[n] = self.cargo[n].wrapping_add(bought);
        self.session.market.stock[n] = (stock.wrapping_sub(bought)) as u8;
        // Noted even if nothing was bought just now.
        if self.cargo[n] > 0 && self.cargo_max_prices[n] < price as i32 {
            self.cargo_max_prices[n] = price as i32;
        }
        true
    }

    async fn sell_goods<U: Ui>(&mut self, ui: &mut U, n: usize) {
        let price = self.session.market.sell[n];
        let window = self.quantity_window(n, false, price);
        if let Some(typed) = ui.number(self, window).await {
            let quantity = typed.unwrap_or(0);
            if (0..=self.cargo[n] as i32).contains(&quantity) {
                self.gold = self.gold.wrapping_add(price.wrapping_mul(quantity));
                self.cargo[n] -= quantity as u16;
                let stock = &mut self.session.market.stock[n];
                *stock = stock.wrapping_add(quantity as u8);
            }
        }
        if self.cargo[n] == 0 {
            self.cargo_max_prices[n] = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testing::{NOTHING_TYPED, Script, run};
    use super::*;

    fn trader() -> Game {
        let mut game = Game::new(0, 7);
        game.gold = 1_000_000;
        game.cargo = [0; GOODS];
        game
    }

    #[test]
    fn enter_on_an_empty_quantity_stays_in_the_market() {
        for setup in Setup::READY {
            let mut game = trader();
            game.setup = setup;
            // Nothing typed at buying and at selling, and still at the counter.
            let mut script = Script::keys("1\t1\t");
            script.numbers = [NOTHING_TYPED, NOTHING_TYPED].into();
            run(game.visit_market(&mut script, 0));
            assert!(script.keys.is_empty());
            assert_eq!((game.gold, game.cargo), (1_000_000, [0; GOODS]));
        }
    }

    #[test]
    fn goods_are_bought_and_sold_at_prices_that_stay() {
        let mut game = trader();
        run(game.visit_market(&mut Script::keys(""), 0));
        let market = game.session.market.clone();
        for n in 0..GOODS {
            assert!((0..20).contains(&(GOODS_BASE_PRICES[n] - market.sell[n])));
            assert!((0..20).contains(&(market.buy[n] - market.sell[n])));
        }
        let n = (0..GOODS).find(|&n| market.stock[n] > 0).expect("something for sale");
        let key = (b'1' + n as u8) as char;
        let mut script = Script::keys(&format!("{key}\t{key}"));
        script.numbers = [market.stock[n] as i32, 1].into();
        game.session.market.age = 40;
        run(game.visit_market(&mut script, 0));
        let count = market.stock[n] as i32;
        assert_eq!(game.cargo[n] as i32, count - 1);
        assert_eq!(game.session.market.stock[n], 1);
        assert_eq!(game.cargo_max_prices[n], market.buy[n]);
        assert_eq!(game.gold, 1_000_000 - count * market.buy[n] + market.sell[n]);
        assert_eq!(game.session.market.age, 0);
    }

    #[test]
    fn leaving_the_question_about_buying_leaves_the_market() {
        let mut game = trader();
        let mut script = Script::keys("12");
        run(game.visit_market(&mut script, 0));
        assert_eq!(script.keys.len(), 1);
    }
}
