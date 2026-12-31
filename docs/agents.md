# nmea-quantity agent contract

## Call

- `map_quantity(pred, stored, unit_letter) -> Result<Quantity, MapError>`
- `pred` is the lifted predicate name
- `stored` is the lifted integer
- `unit_letter` is `Some("N")` for `wind_speed_e3` in knots, otherwise `None`
- `Quantity` fields: `pred`, `stored`, `scale_num`, `scale_den`, `unit_symbol`, `unit_name`
- `value_num()` is `stored * scale_num`. `value_den()` is `scale_den`

## Success

`Ok(Quantity)` means the predicate is mapped. `stored` equals the integer the caller passed. The exact value is `stored * scale_num / scale_den` in `unit_symbol`.

| Predicate | Scale | `unit_symbol` | `unit_name` |
|---|---|---|---|
| `depth_mm` | `1/1` | `mm` | `millimeter` |
| `dpt_offset_mm` | `1/1` | `mm` | `millimeter` |
| `sog_milliknots` | `1/1000` | `kn` | `knot` |
| `lat_e4min` | `1/10000` | `′` | `arcmin` |
| `lon_e4min` | `1/10000` | `′` | `arcmin` |
| `heading_e1deg` | `1/10` | `°` | `degree` |
| `heading_mag_e1deg` | `1/10` | `°` | `degree` |
| `cog_e1deg` | `1/10` | `°` | `degree` |
| `wind_angle_e1deg` | `1/10` | `°` | `degree` |
| `wind_speed_e3` + `N` | `1/1000` | `kn` | `knot` |

## Failure

`Err(MapError)` means emit no quantity. Do not invent a unit. Do not retry with a catalog lookup of the NMEA letter.

| `MapError` | When |
|---|---|
| `UnknownPredicate` | the predicate is not in the success table |
| `MissingUnitLetter` | `wind_speed_e3` with `None` or an empty letter |
| `UnexpectedUnitLetter` | a letter was given for a predicate that does not take one |
| `UnsupportedUnitLetter` | `wind_speed_e3` with `K` or `M` |
| `UnknownUnitLetter` | `wind_speed_e3` with a letter other than `N`, `K`, or `M` |

## Invariants

- The stored integer is copied unchanged. Do not replace it with a float display value.
- `depth_mm` and `dpt_offset_mm` stay separate. Do not add them in this crate.
- `sog_milliknots` 22400 is rational `22400/1000` `kn`. The catalog symbol is `kn`. Milliknot is not a catalog unit.
- `lat_e4min` and `lon_e4min` use catalog `′` or the name `arcmin`. Do not look up `min`.
- MWV letter `N` maps to `kn`. Letter `N` is not newton.
- MWV letter `K` is refused. Letter `K` is not kelvin. Do not call `Unit::lookup("K")`.
- MWV letter `M` is refused. This crate does not invent `km/h` or `m/s`.
- Unknown predicates are refused. A missing required unit letter is refused.
- This crate does not depend on `exact-units`. The caller converts afterwards.

## Out of scope

Sentence lifting, checksums, serial I/O, framing, catalog conversion, surface-depth arithmetic, MWV conversion among `K`, `M`, and `N`, query answering, and any change to `nmea-lift`, `nmea-course`, or `nmea-mwv`.

## does-not-prove

A successful map does not prove that `nmea-lift` converted units. It does not prove that `min` is arcmin. It does not prove that milliknot is a catalog unit. It does not prove that a float display value is the stored integer. It does not prove that MWV `K` is kelvin. It does not prove that a mapped depth is surface depth.
