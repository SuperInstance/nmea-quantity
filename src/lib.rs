//! Map one lifted NMEA integer onto an exact quantity record.
//!
//! The stored integer is left unchanged. The record carries a scale
//! numerator and denominator and a catalog unit symbol. The caller
//! converts with `exact-units` afterwards. This crate does not look up
//! NMEA letters in a unit catalog.
//!
//! ```
//! use nmea_quantity::map_quantity;
//!
//! let depth = map_quantity("depth_mm", 1500, None).unwrap();
//! assert_eq!(depth.stored, 1500);
//! assert_eq!(depth.scale_num, 1);
//! assert_eq!(depth.scale_den, 1);
//! assert_eq!(depth.unit_symbol, "mm");
//! ```

#![forbid(unsafe_code)]

/// Catalog unit symbol for the millimetre.
pub const UNIT_MM: &str = "mm";
/// Catalog unit symbol for the knot.
pub const UNIT_KN: &str = "kn";
/// Catalog unit symbol for the arcminute. Do not look up `min`.
pub const UNIT_ARCMIN: &str = "′";
/// Catalog unit name for the arcminute.
pub const UNIT_ARCMIN_NAME: &str = "arcmin";
/// Catalog unit symbol for the degree.
pub const UNIT_DEGREE: &str = "°";
/// Catalog unit name for the degree.
pub const UNIT_DEGREE_NAME: &str = "degree";

/// Named quantity record. `stored` is the lifted integer, unchanged.
///
/// The exact value in `unit_symbol` is `stored * scale_num / scale_den`.
/// `unit_name` is the catalog name. The caller converts with `exact-units`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quantity {
    pub pred: String,
    pub stored: i64,
    pub scale_num: i64,
    pub scale_den: i64,
    pub unit_symbol: &'static str,
    pub unit_name: &'static str,
}

impl Quantity {
    /// Rational numerator of the exact value: `stored * scale_num`.
    pub fn value_num(&self) -> i64 {
        self.stored
            .checked_mul(self.scale_num)
            .expect("stored * scale_num fits i64 for mapped NMEA integers")
    }

    /// Rational denominator of the exact value: `scale_den`.
    pub fn value_den(&self) -> i64 {
        self.scale_den
    }
}

/// Why a predicate, integer, and optional unit letter produced no quantity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MapError {
    /// The predicate is not a mapped NMEA integer quantity.
    UnknownPredicate(String),
    /// The predicate needs a unit letter and none was given.
    MissingUnitLetter { pred: String },
    /// A unit letter was given for a predicate that does not take one.
    UnexpectedUnitLetter { pred: String, letter: String },
    /// MWV letter `K` or `M`. `K` is not kelvin. `M` is not a catalog speed.
    UnsupportedUnitLetter { letter: String },
    /// The unit letter is not an NMEA speed letter this crate maps.
    UnknownUnitLetter { letter: String },
}

/// Map one lifted NMEA integer, its predicate, and an optional unit letter.
///
/// `unit_letter` is required for `wind_speed_e3`. Other mapped predicates
/// refuse a present letter. The stored integer is copied onto the record
/// unchanged.
pub fn map_quantity(
    pred: &str,
    stored: i64,
    unit_letter: Option<&str>,
) -> Result<Quantity, MapError> {
    let letter = unit_letter.filter(|text| !text.is_empty());
    match pred {
        "depth_mm" | "dpt_offset_mm" => millimetre(pred, stored, letter),
        "sog_milliknots" => scaled(pred, stored, letter, 1, 1000, UNIT_KN, "knot"),
        "lat_e4min" | "lon_e4min" => {
            scaled(pred, stored, letter, 1, 10_000, UNIT_ARCMIN, UNIT_ARCMIN_NAME)
        }
        "heading_e1deg" | "heading_mag_e1deg" | "cog_e1deg" | "wind_angle_e1deg" => {
            scaled(pred, stored, letter, 1, 10, UNIT_DEGREE, UNIT_DEGREE_NAME)
        }
        "wind_speed_e3" => wind_speed(stored, letter),
        other => Err(MapError::UnknownPredicate(other.to_string())),
    }
}

fn millimetre(pred: &str, stored: i64, letter: Option<&str>) -> Result<Quantity, MapError> {
    scaled(pred, stored, letter, 1, 1, UNIT_MM, "millimeter")
}

fn scaled(
    pred: &str,
    stored: i64,
    letter: Option<&str>,
    scale_num: i64,
    scale_den: i64,
    unit_symbol: &'static str,
    unit_name: &'static str,
) -> Result<Quantity, MapError> {
    if let Some(letter) = letter {
        return Err(MapError::UnexpectedUnitLetter {
            pred: pred.to_string(),
            letter: letter.to_string(),
        });
    }
    Ok(Quantity {
        pred: pred.to_string(),
        stored,
        scale_num,
        scale_den,
        unit_symbol,
        unit_name,
    })
}

fn wind_speed(stored: i64, letter: Option<&str>) -> Result<Quantity, MapError> {
    let Some(letter) = letter else {
        return Err(MapError::MissingUnitLetter {
            pred: "wind_speed_e3".to_string(),
        });
    };
    match letter {
        "N" => Ok(Quantity {
            pred: "wind_speed_e3".to_string(),
            stored,
            scale_num: 1,
            scale_den: 1000,
            unit_symbol: UNIT_KN,
            unit_name: "knot",
        }),
        "K" | "M" => Err(MapError::UnsupportedUnitLetter {
            letter: letter.to_string(),
        }),
        other => Err(MapError::UnknownUnitLetter {
            letter: other.to_string(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depth_mm_1500_is_1500_mm() {
        let q = map_quantity("depth_mm", 1500, None).unwrap();
        assert_eq!(q.stored, 1500);
        assert_eq!(q.scale_num, 1);
        assert_eq!(q.scale_den, 1);
        assert_eq!(q.value_num(), 1500);
        assert_eq!(q.value_den(), 1);
        assert_eq!(q.unit_symbol, "mm");
        assert_eq!(q.unit_name, "millimeter");
    }

    #[test]
    fn dpt_offset_mm_stays_signed_millimetres() {
        let q = map_quantity("dpt_offset_mm", -1200, None).unwrap();
        assert_eq!(q.stored, -1200);
        assert_eq!(q.unit_symbol, "mm");
        assert_eq!(q.scale_den, 1);
        let depth = map_quantity("depth_mm", 8000, None).unwrap();
        assert_eq!(depth.stored, 8000);
        assert_ne!(depth.pred, q.pred);
    }

    #[test]
    fn sog_milliknots_22400_is_22400_over_1000_kn() {
        let q = map_quantity("sog_milliknots", 22400, None).unwrap();
        assert_eq!(q.stored, 22400);
        assert_eq!(q.value_num(), 22400);
        assert_eq!(q.value_den(), 1000);
        assert_eq!(q.unit_symbol, "kn");
        assert_ne!(q.unit_symbol, "milliknot");
    }

    #[test]
    fn lat_lon_e4min_are_ten_thousandths_of_arcmin() {
        let lat = map_quantity("lat_e4min", 28_870_380, None).unwrap();
        assert_eq!(lat.stored, 28_870_380);
        assert_eq!(lat.value_num(), 28_870_380);
        assert_eq!(lat.value_den(), 10_000);
        assert_eq!(lat.unit_symbol, "′");
        assert_eq!(lat.unit_name, "arcmin");
        assert_ne!(lat.unit_symbol, "min");
        assert_ne!(lat.unit_name, "min");

        let lon = map_quantity("lon_e4min", -6_910_000, None).unwrap();
        assert_eq!(lon.stored, -6_910_000);
        assert_eq!(lon.unit_symbol, "′");
        assert_eq!(lon.value_den(), 10_000);
    }

    #[test]
    fn heading_course_and_wind_angle_are_tenths_of_a_degree() {
        for pred in [
            "heading_e1deg",
            "heading_mag_e1deg",
            "cog_e1deg",
            "wind_angle_e1deg",
        ] {
            let q = map_quantity(pred, 844, None).unwrap();
            assert_eq!(q.stored, 844);
            assert_eq!(q.value_num(), 844);
            assert_eq!(q.value_den(), 10);
            assert_eq!(q.unit_symbol, "°");
            assert_eq!(q.unit_name, "degree");
        }
    }

    #[test]
    fn mwv_letter_n_is_thousandths_of_a_knot() {
        let q = map_quantity("wind_speed_e3", 100, Some("N")).unwrap();
        assert_eq!(q.stored, 100);
        assert_eq!(q.value_num(), 100);
        assert_eq!(q.value_den(), 1000);
        assert_eq!(q.unit_symbol, "kn");
        assert_ne!(q.unit_symbol, "N");
        assert_ne!(q.unit_name, "newton");
    }

    #[test]
    fn unknown_predicate_is_refused() {
        match map_quantity("fix_quality", 1, None) {
            Err(MapError::UnknownPredicate(pred)) => assert_eq!(pred, "fix_quality"),
            other => panic!("expected UnknownPredicate, got {other:?}"),
        }
        match map_quantity("sentence", 0, None) {
            Err(MapError::UnknownPredicate(pred)) => assert_eq!(pred, "sentence"),
            other => panic!("expected UnknownPredicate, got {other:?}"),
        }
    }

    #[test]
    fn missing_required_unit_letter_is_refused() {
        match map_quantity("wind_speed_e3", 100, None) {
            Err(MapError::MissingUnitLetter { pred }) => assert_eq!(pred, "wind_speed_e3"),
            other => panic!("expected MissingUnitLetter, got {other:?}"),
        }
        match map_quantity("wind_speed_e3", 100, Some("")) {
            Err(MapError::MissingUnitLetter { pred }) => assert_eq!(pred, "wind_speed_e3"),
            other => panic!("expected MissingUnitLetter, got {other:?}"),
        }
    }
}
