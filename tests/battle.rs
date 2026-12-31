use nmea_quantity::{map_quantity, MapError, Quantity};

fn mapped(pred: &str, stored: i64, letter: Option<&str>) -> Quantity {
    map_quantity(pred, stored, letter).unwrap_or_else(|err| panic!("{pred}: {err:?}"))
}

#[test]
fn required_maps_keep_the_stored_integer() {
    let depth = mapped("depth_mm", 1500, None);
    assert_eq!(depth.stored, 1500);
    assert_eq!((depth.value_num(), depth.value_den()), (1500, 1));
    assert_eq!(depth.unit_symbol, "mm");

    let offset = mapped("dpt_offset_mm", -1200, None);
    assert_eq!(offset.stored, -1200);
    assert_eq!(offset.unit_symbol, "mm");
    assert_eq!(offset.pred, "dpt_offset_mm");
    assert_ne!(offset.pred, depth.pred);

    let sog = mapped("sog_milliknots", 22400, None);
    assert_eq!(sog.stored, 22400);
    assert_eq!((sog.value_num(), sog.value_den()), (22400, 1000));
    assert_eq!(sog.unit_symbol, "kn");

    let lat = mapped("lat_e4min", 28_870_380, None);
    assert_eq!(lat.stored, 28_870_380);
    assert_eq!((lat.value_num(), lat.value_den()), (28_870_380, 10_000));
    assert_eq!(lat.unit_symbol, "′");
    assert_eq!(lat.unit_name, "arcmin");

    let lon = mapped("lon_e4min", 6_910_000, None);
    assert_eq!(lon.stored, 6_910_000);
    assert_eq!(lon.unit_name, "arcmin");

    let heading = mapped("heading_e1deg", 2740, None);
    assert_eq!(heading.stored, 2740);
    assert_eq!((heading.value_num(), heading.value_den()), (2740, 10));
    assert_eq!(heading.unit_symbol, "°");

    let mag = mapped("heading_mag_e1deg", 435, None);
    assert_eq!(mag.stored, 435);
    assert_eq!(mag.unit_name, "degree");

    let cog = mapped("cog_e1deg", 844, None);
    assert_eq!(cog.stored, 844);
    assert_eq!(cog.unit_symbol, "°");

    let wind = mapped("wind_speed_e3", 12_500, Some("N"));
    assert_eq!(wind.stored, 12_500);
    assert_eq!((wind.value_num(), wind.value_den()), (12_500, 1000));
    assert_eq!(wind.unit_symbol, "kn");
}

#[test]
fn mwv_k_is_refused_and_is_not_kelvin() {
    match map_quantity("wind_speed_e3", 100, Some("K")) {
        Err(MapError::UnsupportedUnitLetter { letter }) => assert_eq!(letter, "K"),
        other => panic!("expected UnsupportedUnitLetter for K, got {other:?}"),
    }
}

#[test]
fn mwv_m_is_refused() {
    match map_quantity("wind_speed_e3", 100, Some("M")) {
        Err(MapError::UnsupportedUnitLetter { letter }) => assert_eq!(letter, "M"),
        other => panic!("expected UnsupportedUnitLetter for M, got {other:?}"),
    }
}

#[test]
fn mwv_n_is_not_newton() {
    let q = mapped("wind_speed_e3", 100, Some("N"));
    assert_eq!(q.unit_symbol, "kn");
    assert_ne!(q.unit_symbol, "N");
}

#[test]
fn lat_e4min_does_not_use_min() {
    let q = mapped("lat_e4min", 10000, None);
    assert_eq!(q.unit_symbol, "′");
    assert_eq!(q.unit_name, "arcmin");
    assert_ne!(q.unit_symbol, "min");
    assert_ne!(q.unit_name, "minute");
}

#[test]
fn milliknot_is_not_the_catalog_symbol() {
    let q = mapped("sog_milliknots", 22400, None);
    assert_eq!(q.unit_symbol, "kn");
    assert_ne!(q.unit_symbol, "milliknot");
    assert_ne!(q.unit_name, "milliknot");
}

#[test]
fn unknown_predicates_are_refused() {
    for pred in [
        "sentence",
        "fix_quality",
        "lifted_from",
        "no_fix",
        "utc_hms",
        "rmc_status",
        "wind_speed_unit",
        "wind_ref",
        "vtg_mode",
        "min",
        "depth",
        "",
    ] {
        match map_quantity(pred, 1, None) {
            Err(MapError::UnknownPredicate(found)) => assert_eq!(found, pred),
            other => panic!("expected UnknownPredicate for {pred:?}, got {other:?}"),
        }
    }
}

#[test]
fn missing_wind_speed_letter_is_refused() {
    match map_quantity("wind_speed_e3", 100, None) {
        Err(MapError::MissingUnitLetter { pred }) => assert_eq!(pred, "wind_speed_e3"),
        other => panic!("expected MissingUnitLetter, got {other:?}"),
    }
}

#[test]
fn unknown_wind_speed_letter_is_refused() {
    match map_quantity("wind_speed_e3", 100, Some("X")) {
        Err(MapError::UnknownUnitLetter { letter }) => assert_eq!(letter, "X"),
        other => panic!("expected UnknownUnitLetter, got {other:?}"),
    }
}

#[test]
fn unexpected_unit_letter_is_refused() {
    match map_quantity("depth_mm", 1500, Some("M")) {
        Err(MapError::UnexpectedUnitLetter { pred, letter }) => {
            assert_eq!(pred, "depth_mm");
            assert_eq!(letter, "M");
        }
        other => panic!("expected UnexpectedUnitLetter, got {other:?}"),
    }
    match map_quantity("sog_milliknots", 22400, Some("N")) {
        Err(MapError::UnexpectedUnitLetter { pred, letter }) => {
            assert_eq!(pred, "sog_milliknots");
            assert_eq!(letter, "N");
        }
        other => panic!("expected UnexpectedUnitLetter, got {other:?}"),
    }
}

#[test]
fn stored_integer_is_not_replaced_by_a_float_display() {
    let sog = mapped("sog_milliknots", 22400, None);
    assert_eq!(sog.stored, 22400);
    let display = (sog.stored as f64) / (sog.scale_den as f64);
    assert_eq!(display, 22.4);
    assert_ne!(sog.stored, 22);
    assert_eq!(sog.stored, 22400);

    let lat = mapped("lat_e4min", 28_870_380, None);
    assert_eq!(lat.stored, 28_870_380);
}

#[test]
fn zero_and_signed_values_keep_the_integer() {
    let zero = mapped("dpt_offset_mm", 0, None);
    assert_eq!(zero.stored, 0);
    let south = mapped("lat_e4min", -54_000_000, None);
    assert_eq!(south.stored, -54_000_000);
    assert_eq!(south.value_num(), -54_000_000);
    assert_eq!(south.unit_symbol, "′");
}
