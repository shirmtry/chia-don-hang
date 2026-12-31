#[cfg(target_arch = "wasm32")]
mod dom;
#[cfg(target_arch = "wasm32")]
mod web;

#[derive(Debug, PartialEq)]
pub struct Split {
    pub people: f64,
    pub tip: f64,
    pub extra: f64,
    pub total: f64,
    pub each: f64,
}

/// Apply the tip only to the bill, then add delivery and other shared charges.
pub fn split(bill: f64, people: f64, percent: f64, extra: f64, round_up: bool) -> Split {
    let people = people.floor().max(1.);
    let bill = bill.max(0.);
    let tip = bill * percent.max(0.) / 100.;
    let extra = extra.max(0.);
    let total = bill + tip + extra;
    let share = total / people;
    let each = if round_up {
        (share / 1000.).ceil() * 1000.
    } else {
        share
    };
    Split {
        people,
        tip,
        extra,
        total,
        each,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn delivery_is_excluded_from_tip() {
        assert_eq!(
            split(200_000., 3., 5., 30_000., false),
            Split {
                people: 3.,
                tip: 10_000.,
                extra: 30_000.,
                total: 240_000.,
                each: 80_000.
            }
        );
    }
    #[test]
    fn rounding_affects_shares_only() {
        let s = split(600_000., 4.8, 5., 0., true);
        assert_eq!((s.each, s.total), (158_000., 630_000.));
        assert_eq!(split(4000., 2., 0., 0., true).each, 2000.);
    }
    #[test]
    fn empty_or_negative_fields_are_safe() {
        assert_eq!(split(500., 0., -10., -50., false).each, 500.);
        assert_eq!(split(-20., -1., 20., 0., true).each, 0.);
    }
}
