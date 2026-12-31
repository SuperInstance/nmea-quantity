# nmea-quantity guide

## Why the mapper stays outside the lifter

`nmea-lift` stores integers. Depth is millimetres. DPT offset is a separate signed millimetre integer. Speed over ground is milliknots. Latitude and longitude are signed ten-thousandths of a minute. Course is tenths of a degree. `nmea-course` stores heading, course, speed, and coordinates the same way. `nmea-mwv` stores wind angle as tenths of a degree and wind speed as thousandths of the stated unit, with the unit letter kept as an atom.

Those lifters refuse unit conversion by contract. `exact-units` converts catalog units and does not know NMEA predicates. `nmea-quantity` is the map between them. Folding conversion into `nmea-lift` would break the integer-fact contract.

The mapper returns a named quantity record:

- `stored`: the lifted integer, unchanged
- `scale_num` / `scale_den`: the exact scale
- `unit_symbol`: a catalog symbol
- `unit_name`: the catalog name

The exact value is `stored * scale_num / scale_den`. The caller converts with `exact-units` afterwards. This crate has no dependency on `exact-units` and does not call `Unit::lookup`.

## Catalog traps

Lookup is case-sensitive. These collisions are why the mapper exists:

| Token | Catalog meaning | NMEA meaning |
|---|---|---|
| `K` | kelvin | MWV kilometres per hour |
| `N` | newton | MWV knots, VTG knot unit |
| `min` | time minute | not arcminute |
| `kn` | knot | catalog knot |
| `mm` | millimeter | catalog millimeter |
| `°` | degree | catalog degree |
| `′` | arcminute | catalog arcminute |

`km/h` and `m/s` are not catalog entries. `milliknot` is not a catalog symbol. Latitude in `lat_e4min` is not `min`.

## Required maps

`depth_mm` 1500 maps to stored 1500, scale `1/1`, unit `mm`.

`dpt_offset_mm` maps the same way and stays a separate signed millimetre quantity. Offset `-1200` stays `-1200`. This crate does not add depth and offset.

`sog_milliknots` 22400 maps to stored 22400, scale `1/1000`, unit `kn`. The rational is `22400/1000` `kn`. The stored integer is 22400, not 22.4.

`lat_e4min` and `lon_e4min` map to scale `1/10000` and unit `′`, name `arcmin`. Do not look up `min`.

`heading_e1deg`, `heading_mag_e1deg`, and `cog_e1deg` map to scale `1/10` and unit `°`, name `degree`. `wind_angle_e1deg` uses the same scale.

MWV `wind_speed_e3` with letter `N` maps to scale `1/1000` and unit `kn`. Letter `N` is not newton.

## MWV `K` and `M`

This crate refuses `K` and `M`.

`K` on the MWV wire is kilometres per hour. Catalog lookup of `K` is kelvin. `M` is metres per second. Neither `km/h` nor `m/s` is a catalog entry. Emitting a composed rational would invent a unit symbol the catalog does not name. Refusing keeps the record's `unit_symbol` a real catalog symbol.

A caller who needs kilometres per hour or metres per second must compose that conversion after this crate, from catalog `km` and `h` or from catalog `m` and `s`. That composition is outside this mapper.

## Caller path

1. Frame and lift the sentence with `nmea-lift`, `nmea-course`, or `nmea-mwv`.
2. Keep the stored integer.
3. Call `map_quantity` with the predicate, the integer, and the unit letter when the predicate needs one.
4. Convert with `exact-units` using `unit_symbol` if another catalog unit is needed.
5. Do not send the stored integer through `f64` before a later equality check.

A rejected lift never reaches this mapper. A refused map yields no quantity.

## Worked refusals

`map_quantity("wind_speed_e3", 100, None)` is `MissingUnitLetter`. The mapper does not invent `kn`.

`map_quantity("wind_speed_e3", 100, Some("K"))` is `UnsupportedUnitLetter`. The mapper does not treat `K` as kelvin and does not invent `km/h`.

`map_quantity("fix_quality", 1, None)` is `UnknownPredicate`.

`map_quantity("lat_e4min", 28870380, None)` succeeds with unit `′`. It does not succeed with unit `min`.
