pub const PRICE: u32 = 250;

#[derive(Clone, Copy, Default)]
pub struct Garage {
    pub wallet: u32,
    pub owned: bool,
    pub equipped: bool,
}

impl Garage {
    pub fn load() -> Self {
        let data = crate::platform::load_garage();
        Self {
            wallet: data >> 2,
            owned: data & 1 != 0,
            equipped: data & 3 == 3,
        }
    }

    pub fn save(self) {
        crate::platform::save_garage(
            (self.wallet.min(u32::MAX >> 2) << 2)
                | self.owned as u32
                | ((self.equipped as u32) << 1),
        );
    }

    pub fn select(&mut self, apex: bool) -> bool {
        if (apex && !self.owned) || self.equipped == apex {
            return false;
        }
        self.equipped = apex;
        true
    }

    pub fn buy_apex(&mut self) -> bool {
        if self.owned || self.wallet < PRICE {
            return false;
        }
        self.wallet -= PRICE;
        self.owned = true;
        self.equipped = true;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn purchase_only_charges_once() {
        let mut garage = Garage {
            wallet: PRICE - 1,
            ..Garage::default()
        };
        assert!(!garage.select(true));
        assert!(!garage.buy_apex());
        assert!(!garage.owned);
        garage.wallet += 1;
        assert!(garage.buy_apex() && garage.equipped);
        assert!(!garage.buy_apex());
        assert!(garage.select(false) && !garage.equipped);
        assert!(garage.select(true) && garage.equipped);
        assert_eq!(garage.wallet, 0);
    }
}
