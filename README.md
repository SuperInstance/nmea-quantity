# nmea-quantity

[Source](https://github.com/SuperInstance/nmea-quantity) · [API docs](https://docs.rs/nmea-quantity) · [crates.io](https://crates.io/crates/nmea-quantity)

`nmea-quantity` maps one lifted NMEA integer, plus its predicate and optional unit letter, onto an exact quantity record. The stored integer is left unchanged. The record carries a scale numerator and denominator and a catalog unit symbol. The caller converts with `exact-units` afterwards.

This is a mapper. It does not lift sentences, open a serial port, or convert catalog units. `nmea-lift` stays sentence-in, facts-or-reject. `nmea-course` and `nmea-mwv` stay lifters. Unit conversion stays in `exact-units`.

## Install

```sh
cargo add nmea-quantity
```

Library name: `nmea_quantity`. This crate has no dependencies.

## Call

```rust
use nmea_quantity::map_quantity;

let depth = map_quantity("depth_mm", 1500, None).unwrap();
assert_eq!(depth.stored, 1500);
assert_eq!(depth.unit_symbol, "mm");

let sog = map_quantity("sog_milliknots", 22400, None).unwrap();
assert_eq!(sog.stored, 22400);
assert_eq!((sog.value_num(), sog.value_den()), (22400, 1000));
assert_eq!(sog.unit_symbol, "kn");
```

`map_quantity(pred, stored, unit_letter)` returns `Quantity` or `MapError`. Pass `None` when the predicate has no unit letter. For MWV `wind_speed_e3`, pass the letter the sentence carried: `Some("N")`, `Some("K")` or `Some("M")`.

The exact value is `stored * scale_num / scale_den` in `unit_symbol`. Keep `stored` for any later equality check. Do not round-trip it through `f64`.

## Mapping

| Predicate | Stored integer | Scale | Catalog unit |
|---|---|---|---|
| `depth_mm` | unchanged | `1/1` | `mm` |
| `dpt_offset_mm` | unchanged, signed | `1/1` | `mm` |
| `sog_milliknots` | unchanged | `1/1000` | `kn` |
| `lat_e4min` | unchanged | `1/10000` | `′` (`arcmin`) |
| `lon_e4min` | unchanged | `1/10000` | `′` (`arcmin`) |
| `heading_e1deg` | unchanged | `1/10` | `°` (`degree`) |
| `heading_mag_e1deg` | unchanged | `1/10` | `°` (`degree`) |
| `cog_e1deg` | unchanged | `1/10` | `°` (`degree`) |
| `wind_angle_e1deg` | unchanged | `1/10` | `°` (`degree`) |
| `wind_speed_e3` with letter `N` | unchanged | `1/1000` | `kn` |
| `wind_speed_e3` with letter `K` | unchanged | `1/1852` | `kn` |
| `wind_speed_e3` with letter `M` | unchanged | `9/4630` | `kn` |
| `water_kn_e3` | unchanged | `1/1000` | `kn` |
| `vbw_water_long_e3` | unchanged, signed | `1/1000` | `kn` |
| `vbw_water_trans_e3` | unchanged, signed | `1/1000` | `kn` |
| `vbw_ground_long_e3` | unchanged, signed | `1/1000` | `kn` |
| `vbw_ground_trans_e3` | unchanged, signed | `1/1000` | `kn` |
| `gst_rms_mm` | unchanged | `1/1` | `mm` |
| `gst_major_mm` | unchanged | `1/1` | `mm` |
| `gst_minor_mm` | unchanged | `1/1` | `mm` |
| `gst_lat_mm` | unchanged | `1/1` | `mm` |
| `gst_lon_mm` | unchanged | `1/1` | `mm` |
| `gst_alt_mm` | unchanged | `1/1` | `mm` |
| `deviation_e1deg` | unchanged | `1/10` | `°` (`degree`) |
| `variation_e1deg` | unchanged | `1/10` | `°` (`degree`) |
| `gst_orient_e1deg` | unchanged | `1/10` | `°` (`degree`) |
| `rsa_starboard_e1deg` | unchanged, signed | `1/10` | `°` (`degree`) |
| `rsa_port_e1deg` | unchanged, signed | `1/10` | `°` (`degree`) |
| `gsv_elev` | unchanged, signed | `1/1` | `°` (`degree`) |
| `gsv_az` | unchanged | `1/1` | `°` (`degree`) |
| `utc_cs` | unchanged | `1/100` | `s` |
| `utc_ms` | unchanged | `1/1` | `ms` (`millisecond`) |
| `lat_e7deg` | unchanged, signed | `1/10000000` | `°` (`degree`) |
| `lon_e7deg` | unchanged, signed | `1/10000000` | `°` (`degree`) |
| `lat_e6deg` | unchanged, signed | `1/1000000` | `°` (`degree`) |
| `lon_e6deg` | unchanged, signed | `1/1000000` | `°` (`degree`) |
| `zone_hours` | unchanged, signed | `1/1` | `h` |
| `zone_minutes` | unchanged, signed | `1/1` | `min` (`minute`) |

`depth_mm` 1500 is 1500 `mm`. `sog_milliknots` 22400 is the rational `22400/1000` `kn`. `lat_e4min` is ten-thousandths of an arcminute. The catalog unit is `′` or the name `arcmin`. Do not look up `min` for it. `min` is the time minute.

`dpt_offset_mm` stays a separate signed millimetre quantity. This crate does not add it to `depth_mm`. Surface depth stays a caller add.

MWV letter `N` is knots. Letter `N` is not newton. The mapped unit is `kn`.

`water_kn_e3` 10500 is the rational `10500/1000` `kn`. It stays a separate predicate from `sog_milliknots`. Equal integers do not make those two speeds the same fact. VBW knot speeds stay on their own `vbw_*_e3` predicates.

`heading_e1deg` stays separate from `heading_mag_e1deg`. `deviation_e1deg` and `variation_e1deg` store the HDG magnitude in tenths of a degree. This crate does not apply the hemisphere letter and does not add variation to heading.

`gsv_elev` and `gsv_az` are whole degrees, scale `1/1`. They are not tenths.

`utc_cs` is hundredths of a second. `utc_ms` is milliseconds, catalog `ms`. Those two UTC fractions stay separate predicates. `zone_hours` is hours. `zone_minutes` is the catalog time minute `min`. That `min` is not arcminute. `lat_e4min` still uses `′`.

`lat_e7deg` and `lon_e7deg` are signed 1e-7 degrees, scale `1/10000000`, catalog `°`. `lat_e6deg` and `lon_e6deg` are signed 1e-6 degrees, scale `1/1000000`, catalog `°`. They stay separate from `lat_e4min`. `lat_e4deg` is not a named dialect and stays `UnknownPredicate`.

A present stored `0` maps as zero. A missing field never reaches this mapper. This crate does not invent a missing integer as zero.

## Predicates left unmapped

These lifted integers have a documented scale and no catalog unit on `exact-units` 0.1.2, or they are not a catalog quantity:

| Predicate | Why it stays `UnknownPredicate` |
|---|---|
| `temp_c_e1` | tenths of a degree Celsius. Catalog `C` is coulomb. Celsius is not a catalog row. |
| `water_kmh_e3` | thousandths of a kilometre per hour. `km/h` is not a catalog row. Letter `K` is not kelvin. |
| `pdop_e2`, `hdop_e2`, `vdop_e2` | DOP hundredths. DOP is not a catalog unit. |
| `gsv_snr` | integer dB. `dB` is not a catalog row. |
| `rot_e1deg_min` | tenths of a degree per minute. This mapper does not invent `°/min`. |
| `utc_hms` | packed `HHMMSS`, not a second count |
| `gsa_fix`, `gsa_sel`, `gsa_sat`, `gsa_sys`, `gsv_total`, `gsv_index`, `gsv_in_view`, `gsv_sat`, `gsv_signal`, `fix_quality` | mode, id, or count |
| `zda_day`, `zda_month`, `zda_year`, `rmc_date` | calendar integer or calendar atom. Catalog `d` is a duration day of 86400 s, not a calendar day. |
| `lat_e4deg` | not a named latitude dialect |

Do not look up MTW letter `C` as coulomb. Do not look up VHW letter `K` as kelvin. Do not look up VHW letter `N` as newton.

## MWV letters `K` and `M`

Since 0.1.3 all three MWV letters map to `kn`, so wind speeds from different instruments can be compared. The stored integer is unchanged; the scale carries the exact conversion.

| Letter | On the wire | Scale to `kn` |
|---|---|---|
| `N` | thousandths of a knot | `1/1000` |
| `K` | thousandths of a km/h | `1/1852` |
| `M` | thousandths of a m/s | `9/4630` |

One knot is 1852 m per hour, so 18.520 km/h is exactly 10 knots. `K` is not kelvin: do not call `Unit::lookup("K")`. `km/h` and `m/s` are not catalog symbols, and the record never names them.

A missing letter returns `MissingUnitLetter`. Any other letter returns `UnknownUnitLetter`.

## Refusals

| `MapError` | Meaning |
|---|---|
| `UnknownPredicate` | the predicate is not a mapped NMEA integer quantity |
| `MissingUnitLetter` | `wind_speed_e3` was called with no unit letter |
| `UnexpectedUnitLetter` | a letter was given for a predicate that does not take one |
| `UnsupportedUnitLetter` | no longer returned; before 0.1.3, MWV `K` or `M` |
| `UnknownUnitLetter` | the letter is not `N`, `K`, or `M` |

Unknown predicates are refused. A missing required unit letter is refused. This crate does not invent a unit.

## Level 4 — what a successful map does not prove

A mapped quantity does not show that `nmea-lift` converted units. The lifter stored an integer. This crate named the scale and the catalog symbol. `min` is not arcmin. Milliknot is not a catalog unit. A float display such as `22.4` is not the stored integer `22400`. A mapped depth is not surface depth. A mapped wind speed in `kn` may have been sent in km/h or m/s: the scale says which. A mapped `water_kn_e3` is not `sog_milliknots`. A mapped `heading_e1deg` is not `heading_mag_e1deg`. An unmapped `temp_c_e1` is not coulomb. An unmapped `water_kmh_e3` is not kelvin. A present stored `0` is not proof that a missing field was zero.

The battle tests map the required predicates, keep signed DPT offset separate, convert MWV `K` and `M` exactly, refuse a missing wind-speed letter, refuse unknown predicates, keep the stored integer beside a float display that is not that integer, map later lifter quantities that have a catalog unit, map `utc_ms` and the named degree dialects, and refuse Celsius, `km/h`, DOP, dB, and degree-per-minute predicates.

## For agents

1. Lift first. Call `map_quantity` only with a lifted integer, its predicate, and the unit letter when the predicate needs one.
2. Keep `stored` unchanged. Use `value_num` and `value_den` when a later check needs the rational.
3. Convert with `exact-units` only after this map, and only with the catalog symbol on the record. Do not look up `K` or `N`, and use `min` only where the record itself says `min` (`zone_minutes`).
4. Do not add `depth_mm` and `dpt_offset_mm` inside this crate.
5. Read [docs/guide.md](docs/guide.md) for the traps and [docs/agents.md](docs/agents.md) for the call contract.

## Related crates

- [`exact-units`](https://crates.io/crates/exact-units): converts the unit this crate names
- [`nmea-lift`](https://crates.io/crates/nmea-lift): lifts depth, position and speed
- [`nmea-course`](https://crates.io/crates/nmea-course): lifts course and heading
- [`nmea-mwv`](https://crates.io/crates/nmea-mwv): lifts wind

## License

MIT OR Apache-2.0.
