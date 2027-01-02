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
fn mwv_k_is_kilometres_per_hour_given_in_knots() {
    // 18.520 km/h is exactly 10 knots.
    let q = map_quantity("wind_speed_e3", 18_520, Some("K")).unwrap();
    assert_eq!(q.stored, 18_520);
    assert_eq!(q.value_num(), 10 * q.value_den());
    assert_eq!((q.unit_symbol, q.unit_name), ("kn", "knot"));
}

#[test]
fn mwv_m_is_metres_per_second_given_in_knots() {
    // 463.000 m/s is exactly 900 knots.
    let q = map_quantity("wind_speed_e3", 463_000, Some("M")).unwrap();
    assert_eq!(q.stored, 463_000);
    assert_eq!(q.value_num(), 900 * q.value_den());
    assert_eq!((q.unit_symbol, q.unit_name), ("kn", "knot"));
}

/// 3.6 km/h is 1 m/s, so the two letters must agree exactly at every speed.
#[test]
fn mwv_k_and_m_agree_on_the_same_wind() {
    for mps in 0..=200 {
        let m = map_quantity("wind_speed_e3", mps * 1000, Some("M")).unwrap();
        let k = map_quantity("wind_speed_e3", mps * 3600, Some("K")).unwrap();
        assert_eq!(
            m.value_num() * k.value_den(),
            k.value_num() * m.value_den(),
            "{mps} m/s"
        );
    }
}

#[test]
fn other_wind_letters_are_still_refused() {
    for letter in ["S", "k", "m", "n", "KM"] {
        match map_quantity("wind_speed_e3", 100, Some(letter)) {
            Err(MapError::UnknownUnitLetter { letter: found }) => assert_eq!(found, letter),
            other => panic!("expected UnknownUnitLetter for {letter}, got {other:?}"),
        }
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
fn later_lifter_maps_keep_the_stored_integer_and_exact_scale() {
    let water = mapped("water_kn_e3", 10_500, None);
    assert_eq!(water.stored, 10_500);
    assert_eq!((water.value_num(), water.value_den()), (10_500, 1000));
    assert_eq!(water.unit_symbol, "kn");
    assert_ne!(water.pred, "sog_milliknots");

    let vbw = mapped("vbw_ground_trans_e3", -600, None);
    assert_eq!(vbw.stored, -600);
    assert_eq!((vbw.value_num(), vbw.value_den()), (-600, 1000));
    assert_eq!(vbw.unit_symbol, "kn");
    assert_ne!(vbw.pred, "water_kn_e3");

    for pred in [
        "gst_rms_mm",
        "gst_major_mm",
        "gst_minor_mm",
        "gst_lat_mm",
        "gst_lon_mm",
        "gst_alt_mm",
    ] {
        let q = mapped(pred, 15_500, None);
        assert_eq!(q.stored, 15_500);
        assert_eq!((q.value_num(), q.value_den()), (15_500, 1));
        assert_eq!(q.unit_symbol, "mm");
    }

    let deviation = mapped("deviation_e1deg", 12, None);
    assert_eq!(deviation.stored, 12);
    assert_eq!((deviation.value_num(), deviation.value_den()), (12, 10));
    assert_eq!(deviation.unit_symbol, "°");

    let variation = mapped("variation_e1deg", 23, None);
    assert_eq!(variation.stored, 23);
    assert_eq!(variation.scale_den, 10);
    assert_ne!(variation.pred, "heading_mag_e1deg");
    assert_ne!(variation.pred, deviation.pred);

    let orient = mapped("gst_orient_e1deg", 218, None);
    assert_eq!(orient.stored, 218);
    assert_eq!(orient.scale_den, 10);

    let rsa = mapped("rsa_port_e1deg", -23, None);
    assert_eq!(rsa.stored, -23);
    assert_eq!((rsa.value_num(), rsa.value_den()), (-23, 10));

    let elev = mapped("gsv_elev", 42, None);
    assert_eq!(elev.stored, 42);
    assert_eq!((elev.value_num(), elev.value_den()), (42, 1));
    assert_eq!(elev.unit_symbol, "°");

    let az = mapped("gsv_az", 111, None);
    assert_eq!(az.stored, 111);
    assert_eq!(az.scale_den, 1);

    let cs = mapped("utc_cs", 45, None);
    assert_eq!(cs.stored, 45);
    assert_eq!((cs.value_num(), cs.value_den()), (45, 100));
    assert_eq!(cs.unit_symbol, "s");

    let hours = mapped("zone_hours", 0, None);
    assert_eq!(hours.stored, 0);
    assert_eq!(hours.unit_symbol, "h");

    let minutes = mapped("zone_minutes", 0, None);
    assert_eq!(minutes.stored, 0);
    assert_eq!(minutes.unit_symbol, "min");
    assert_eq!(minutes.unit_name, "minute");
}

#[test]
fn catalog_row_predicates_utc_ms_and_degree_dialects_map() {
    let ms = mapped("utc_ms", 0, None);
    assert_eq!(ms.stored, 0);
    assert_eq!((ms.value_num(), ms.value_den()), (0, 1));
    assert_eq!(ms.unit_symbol, "ms");
    assert_eq!(ms.unit_name, "millisecond");
    assert_ne!(ms.unit_symbol, "s");

    let later = mapped("utc_ms", 250, None);
    assert_eq!(later.stored, 250);
    assert_eq!(later.unit_symbol, "ms");
    let cs = mapped("utc_cs", 25, None);
    assert_eq!(cs.unit_symbol, "s");
    assert_ne!(cs.pred, later.pred);

    let lat7 = mapped("lat_e7deg", 480_117_300, None);
    assert_eq!(lat7.stored, 480_117_300);
    assert_eq!(
        (lat7.value_num(), lat7.value_den()),
        (480_117_300, 10_000_000)
    );
    assert_eq!(lat7.unit_symbol, "°");
    assert_eq!(lat7.unit_name, "degree");

    let lon7 = mapped("lon_e7deg", -1_131_000_000, None);
    assert_eq!(lon7.stored, -1_131_000_000);
    assert_eq!(lon7.scale_den, 10_000_000);
    assert_eq!(lon7.unit_symbol, "°");

    let lat6 = mapped("lat_e6deg", 48_011_730, None);
    assert_eq!(lat6.stored, 48_011_730);
    assert_eq!(
        (lat6.value_num(), lat6.value_den()),
        (48_011_730, 1_000_000)
    );
    assert_eq!(lat6.unit_symbol, "°");

    let lon6 = mapped("lon_e6deg", 0, None);
    assert_eq!(lon6.stored, 0);
    assert_eq!(lon6.scale_den, 1_000_000);

    let e4 = mapped("lat_e4min", 28_870_380, None);
    assert_eq!(e4.unit_symbol, "′");
    assert_ne!(e4.pred, lat7.pred);
    assert_ne!(lat7.unit_symbol, e4.unit_symbol);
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
        "temp_c_e1",
        "water_kmh_e3",
        "pdop_e2",
        "hdop_e2",
        "vdop_e2",
        "gsv_snr",
        "rot_e1deg_min",
        "gsa_fix",
        "gsa_sat",
        "gsa_sel",
        "gsa_sys",
        "gsv_total",
        "gsv_index",
        "gsv_in_view",
        "gsv_sat",
        "gsv_signal",
        "zda_day",
        "zda_month",
        "zda_year",
        "lat_e4deg",
        "rmc_date",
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
    let water_zero = mapped("water_kn_e3", 0, None);
    assert_eq!(water_zero.stored, 0);
    let rms_zero = mapped("gst_rms_mm", 0, None);
    assert_eq!(rms_zero.stored, 0);
}

#[test]
fn water_kn_letter_n_is_not_required_and_is_not_newton() {
    let q = mapped("water_kn_e3", 10_500, None);
    assert_eq!(q.unit_symbol, "kn");
    assert_ne!(q.unit_symbol, "N");
    match map_quantity("water_kn_e3", 10_500, Some("N")) {
        Err(MapError::UnexpectedUnitLetter { pred, letter }) => {
            assert_eq!(pred, "water_kn_e3");
            assert_eq!(letter, "N");
        }
        other => panic!("expected UnexpectedUnitLetter, got {other:?}"),
    }
}

#[test]
fn heading_e1deg_stays_separate_from_heading_mag_e1deg() {
    let truth = mapped("heading_e1deg", 1005, None);
    let mag = mapped("heading_mag_e1deg", 1005, None);
    assert_eq!(truth.stored, mag.stored);
    assert_ne!(truth.pred, mag.pred);
    assert_eq!(truth.unit_symbol, mag.unit_symbol);
}
