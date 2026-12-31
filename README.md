# nmea-quantity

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

`map_quantity(pred, stored, unit_letter)` returns `Quantity` or `MapError`. Pass `None` when the predicate has no unit letter. Pass `Some("N")` for MWV `wind_speed_e3` in knots.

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

`depth_mm` 1500 is 1500 `mm`. `sog_milliknots` 22400 is the rational `22400/1000` `kn`. `lat_e4min` is ten-thousandths of an arcminute. The catalog unit is `′` or the name `arcmin`. Do not look up `min`. `min` is the time minute.

`dpt_offset_mm` stays a separate signed millimetre quantity. This crate does not add it to `depth_mm`. Surface depth stays a caller add.

MWV letter `N` is knots. Letter `N` is not newton. The mapped unit is `kn`.

## MWV letters `K` and `M`

This crate refuses MWV letters `K` and `M`.

Letter `K` is kilometres per hour on the MWV wire. It is not kelvin. Do not call `Unit::lookup("K")`. Letter `M` is metres per second. `km/h` and `m/s` are not catalog entries. `km`, `h`, `m`, and `s` exist separately in `exact-units`. This mapper does not invent a composed unit and does not emit `km/h` or `m/s`.

`wind_speed_e3` with `K` or `M` returns `MapError::UnsupportedUnitLetter`. A missing letter returns `MissingUnitLetter`. Any other letter returns `UnknownUnitLetter`.

## Refusals

| `MapError` | Meaning |
|---|---|
| `UnknownPredicate` | the predicate is not a mapped NMEA integer quantity |
| `MissingUnitLetter` | `wind_speed_e3` was called with no unit letter |
| `UnexpectedUnitLetter` | a letter was given for a predicate that does not take one |
| `UnsupportedUnitLetter` | MWV `K` or `M` |
| `UnknownUnitLetter` | the letter is not `N`, `K`, or `M` |

Unknown predicates are refused. A missing required unit letter is refused. This crate does not invent a unit.

## Level 4 — what a successful map does not prove

A mapped quantity does not show that `nmea-lift` converted units. The lifter stored an integer. This crate named the scale and the catalog symbol. `min` is not arcmin. Milliknot is not a catalog unit. A float display such as `22.4` is not the stored integer `22400`. A mapped depth is not surface depth. A mapped wind speed in `kn` is not a conversion of MWV `K` or `M`.

The battle tests map the required predicates, keep signed DPT offset separate, refuse `K` and `M`, refuse a missing wind-speed letter, refuse unknown predicates, and keep the stored integer beside a float display that is not that integer.

## For agents

1. Lift first. Call `map_quantity` only with a lifted integer, its predicate, and the unit letter when the predicate needs one.
2. Keep `stored` unchanged. Use `value_num` and `value_den` when a later check needs the rational.
3. Convert with `exact-units` only after this map, and only with the catalog symbol on the record. Do not look up `K`, `N`, or `min`.
4. Do not add `depth_mm` and `dpt_offset_mm` inside this crate.
5. Read [docs/guide.md](docs/guide.md) for the traps and [docs/agents.md](docs/agents.md) for the call contract.

## License

MIT OR Apache-2.0.
