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
/// Catalog unit symbol for the second.
pub const UNIT_SECOND: &str = "s";
/// Catalog unit symbol for the millisecond.
pub const UNIT_MS: &str = "ms";
/// Catalog unit name for the millisecond.
pub const UNIT_MS_NAME: &str = "millisecond";
/// Catalog unit symbol for the hour.
pub const UNIT_HOUR: &str = "h";
/// Catalog unit symbol for the time minute. This is not arcminute.
pub const UNIT_MINUTE: &str = "min";
/// Catalog unit name for the time minute.
pub const UNIT_MINUTE_NAME: &str = "minute";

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
    ///
    /// # Panics
    ///
    /// If the product does not fit `i64`. Only MWV letter `M` has a `scale_num`
    /// above 1 (it is 9), so that needs a stored speed above 10^18.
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
    /// No longer returned. Before 0.1.3, MWV letters `K` and `M` gave this.
    UnsupportedUnitLetter { letter: String },
    /// The unit letter is not an NMEA speed letter this crate maps.
    UnknownUnitLetter { letter: String },
}

/// Map one lifted NMEA integer, its predicate, and an optional unit letter.
///
/// `unit_letter` is required for `wind_speed_e3`. Other mapped predicates
/// refuse a present letter. The stored integer is copied onto the record
/// unchanged.
///
/// Wind speed comes out in knots for all three MWV letters. The scale carries
/// the exact conversion: 1 knot is 1.852 km/h, so thousandths of a km/h are
/// `1/1852` knot each and thousandths of a m/s are `9/4630` knot each.
pub fn map_quantity(
    pred: &str,
    stored: i64,
    unit_letter: Option<&str>,
) -> Result<Quantity, MapError> {
    let letter = unit_letter.filter(|text| !text.is_empty());
    match pred {
        "depth_mm" | "dpt_offset_mm" | "gst_rms_mm" | "gst_major_mm" | "gst_minor_mm"
        | "gst_lat_mm" | "gst_lon_mm" | "gst_alt_mm" => millimetre(pred, stored, letter),
        "sog_milliknots"
        | "water_kn_e3"
        | "vbw_water_long_e3"
        | "vbw_water_trans_e3"
        | "vbw_ground_long_e3"
        | "vbw_ground_trans_e3" => scaled(pred, stored, letter, 1, 1000, UNIT_KN, "knot"),
        "lat_e4min" | "lon_e4min" => scaled(
            pred,
            stored,
            letter,
            1,
            10_000,
            UNIT_ARCMIN,
            UNIT_ARCMIN_NAME,
        ),
        "lat_e7deg" | "lon_e7deg" => scaled(
            pred,
            stored,
            letter,
            1,
            10_000_000,
            UNIT_DEGREE,
            UNIT_DEGREE_NAME,
        ),
        "lat_e6deg" | "lon_e6deg" => scaled(
            pred,
            stored,
            letter,
            1,
            1_000_000,
            UNIT_DEGREE,
            UNIT_DEGREE_NAME,
        ),
        "heading_e1deg"
        | "heading_mag_e1deg"
        | "cog_e1deg"
        | "wind_angle_e1deg"
        | "deviation_e1deg"
        | "variation_e1deg"
        | "gst_orient_e1deg"
        | "rsa_starboard_e1deg"
        | "rsa_port_e1deg" => scaled(pred, stored, letter, 1, 10, UNIT_DEGREE, UNIT_DEGREE_NAME),
        "gsv_elev" | "gsv_az" => scaled(pred, stored, letter, 1, 1, UNIT_DEGREE, UNIT_DEGREE_NAME),
        "utc_cs" => scaled(pred, stored, letter, 1, 100, UNIT_SECOND, "second"),
        "utc_ms" => scaled(pred, stored, letter, 1, 1, UNIT_MS, UNIT_MS_NAME),
        "zone_hours" => scaled(pred, stored, letter, 1, 1, UNIT_HOUR, "hour"),
        "zone_minutes" => scaled(pred, stored, letter, 1, 1, UNIT_MINUTE, UNIT_MINUTE_NAME),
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
    // One knot is 1852 m in 3600 s.
    let (scale_num, scale_den) = match letter {
        "N" => (1, 1000),
        "K" => (1, 1852),
        "M" => (9, 4630),
        other => {
            return Err(MapError::UnknownUnitLetter {
                letter: other.to_string(),
            })
        }
    };
    scaled(
        "wind_speed_e3",
        stored,
        None,
        scale_num,
        scale_den,
        UNIT_KN,
        "knot",
    )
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
    fn water_kn_e3_stays_thousandths_of_a_knot_and_is_not_sog() {
        let q = map_quantity("water_kn_e3", 10_500, None).unwrap();
        assert_eq!(q.stored, 10_500);
        assert_eq!(q.scale_num, 1);
        assert_eq!(q.scale_den, 1000);
        assert_eq!(q.unit_symbol, "kn");
        assert_eq!(q.pred, "water_kn_e3");
        let sog = map_quantity("sog_milliknots", 10_500, None).unwrap();
        assert_eq!(sog.stored, q.stored);
        assert_ne!(sog.pred, q.pred);
        assert_ne!(q.unit_symbol, "N");
        assert_ne!(q.unit_name, "newton");
    }

    #[test]
    fn gst_rms_mm_keeps_the_stored_millimetre() {
        let q = map_quantity("gst_rms_mm", 15_500, None).unwrap();
        assert_eq!(q.stored, 15_500);
        assert_eq!(q.scale_num, 1);
        assert_eq!(q.scale_den, 1);
        assert_eq!(q.unit_symbol, "mm");
        let depth = map_quantity("depth_mm", 15_500, None).unwrap();
        assert_ne!(depth.pred, q.pred);
    }

    #[test]
    fn deviation_and_variation_are_tenths_and_stay_separate_from_heading() {
        let deviation = map_quantity("deviation_e1deg", 12, None).unwrap();
        assert_eq!(deviation.stored, 12);
        assert_eq!(deviation.scale_den, 10);
        assert_eq!(deviation.unit_symbol, "°");
        let variation = map_quantity("variation_e1deg", 23, None).unwrap();
        assert_eq!(variation.stored, 23);
        assert_eq!(variation.scale_den, 10);
        let mag = map_quantity("heading_mag_e1deg", 12, None).unwrap();
        assert_eq!(mag.stored, deviation.stored);
        assert_ne!(mag.pred, deviation.pred);
        assert_ne!(deviation.pred, variation.pred);
    }

    #[test]
    fn still_unknown_predicates_without_a_catalog_unit_are_refused() {
        for pred in [
            "temp_c_e1",
            "water_kmh_e3",
            "pdop_e2",
            "hdop_e2",
            "vdop_e2",
            "gsv_snr",
            "rot_e1deg_min",
            "utc_hms",
            "gsa_fix",
        ] {
            match map_quantity(pred, 1, None) {
                Err(MapError::UnknownPredicate(found)) => assert_eq!(found, pred),
                other => panic!("expected UnknownPredicate for {pred}, got {other:?}"),
            }
        }
        match map_quantity("temp_c_e1", 179, Some("C")) {
            Err(MapError::UnknownPredicate(pred)) => assert_eq!(pred, "temp_c_e1"),
            other => panic!("expected UnknownPredicate for temp_c_e1, got {other:?}"),
        }
    }

    #[test]
    fn present_zero_is_kept_and_is_not_a_missing_field() {
        let zero = map_quantity("water_kn_e3", 0, None).unwrap();
        assert_eq!(zero.stored, 0);
        assert_eq!(zero.unit_symbol, "kn");
        match map_quantity("water_kn_e3_missing", 0, None) {
            Err(MapError::UnknownPredicate(pred)) => assert_eq!(pred, "water_kn_e3_missing"),
            other => panic!("expected UnknownPredicate, got {other:?}"),
        }
    }

    #[test]
    fn later_lifter_quantity_arms_keep_the_stored_integer() {
        let vbw = map_quantity("vbw_water_long_e3", 10_000, None).unwrap();
        assert_eq!(vbw.stored, 10_000);
        assert_eq!(vbw.scale_den, 1000);
        assert_eq!(vbw.unit_symbol, "kn");
        assert_ne!(vbw.pred, "water_kn_e3");
        assert_ne!(vbw.pred, "sog_milliknots");

        let rsa = map_quantity("rsa_starboard_e1deg", 105, None).unwrap();
        assert_eq!(rsa.stored, 105);
        assert_eq!(rsa.scale_den, 10);
        assert_eq!(rsa.unit_symbol, "°");

        let elev = map_quantity("gsv_elev", 3, None).unwrap();
        assert_eq!(elev.stored, 3);
        assert_eq!(elev.scale_den, 1);
        assert_eq!(elev.unit_symbol, "°");

        let cs = map_quantity("utc_cs", 45, None).unwrap();
        assert_eq!(cs.stored, 45);
        assert_eq!(cs.scale_den, 100);
        assert_eq!(cs.unit_symbol, "s");

        let hours = map_quantity("zone_hours", -5, None).unwrap();
        assert_eq!(hours.stored, -5);
        assert_eq!(hours.unit_symbol, "h");

        let minutes = map_quantity("zone_minutes", -30, None).unwrap();
        assert_eq!(minutes.stored, -30);
        assert_eq!(minutes.unit_symbol, "min");
        assert_eq!(minutes.unit_name, "minute");
        assert_ne!(minutes.unit_symbol, "′");
    }

    #[test]
    fn utc_ms_is_milliseconds_and_stays_separate_from_utc_cs() {
        let ms = map_quantity("utc_ms", 0, None).unwrap();
        assert_eq!(ms.stored, 0);
        assert_eq!(ms.scale_num, 1);
        assert_eq!(ms.scale_den, 1);
        assert_eq!(ms.unit_symbol, "ms");
        assert_eq!(ms.unit_name, "millisecond");
        assert_ne!(ms.unit_symbol, "s");
        let later = map_quantity("utc_ms", 250, None).unwrap();
        assert_eq!(later.stored, 250);
        assert_eq!(later.unit_symbol, "ms");
        let cs = map_quantity("utc_cs", 25, None).unwrap();
        assert_eq!(cs.unit_symbol, "s");
        assert_eq!(cs.scale_den, 100);
        assert_ne!(cs.pred, later.pred);
        match map_quantity("utc_hms", 123519, None) {
            Err(MapError::UnknownPredicate(pred)) => assert_eq!(pred, "utc_hms"),
            other => panic!("expected UnknownPredicate for utc_hms, got {other:?}"),
        }
    }

    #[test]
    fn named_degree_dialects_map_to_catalog_degree_and_stay_separate_from_e4min() {
        let e7 = map_quantity("lat_e7deg", 480_117_300, None).unwrap();
        assert_eq!(e7.stored, 480_117_300);
        assert_eq!(e7.scale_num, 1);
        assert_eq!(e7.scale_den, 10_000_000);
        assert_eq!(e7.unit_symbol, "°");
        assert_eq!(e7.unit_name, "degree");
        let lon7 = map_quantity("lon_e7deg", -1_131_000_000, None).unwrap();
        assert_eq!(lon7.stored, -1_131_000_000);
        assert_eq!(lon7.scale_den, 10_000_000);
        assert_eq!(lon7.unit_symbol, "°");
        let e6 = map_quantity("lat_e6deg", 48_011_730, None).unwrap();
        assert_eq!(e6.stored, 48_011_730);
        assert_eq!(e6.scale_den, 1_000_000);
        assert_eq!(e6.unit_symbol, "°");
        let lon6 = map_quantity("lon_e6deg", -11_310_000, None).unwrap();
        assert_eq!(lon6.stored, -11_310_000);
        assert_eq!(lon6.scale_den, 1_000_000);
        let e4 = map_quantity("lat_e4min", 28_870_380, None).unwrap();
        assert_eq!(e4.unit_symbol, "′");
        assert_ne!(e4.pred, e7.pred);
        assert_ne!(e7.unit_symbol, e4.unit_symbol);
        match map_quantity("lat_e4deg", 1, None) {
            Err(MapError::UnknownPredicate(pred)) => assert_eq!(pred, "lat_e4deg"),
            other => panic!("expected UnknownPredicate for lat_e4deg, got {other:?}"),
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
