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
| `K` | kelvin | MWV or VHW kilometres per hour |
| `N` | newton | MWV or VHW knots, VTG knot unit |
| `C` | coulomb | MTW Celsius |
| `min` | time minute | not arcminute |
| `kn` | knot | catalog knot |
| `mm` | millimeter | catalog millimeter |
| `°` | degree | catalog degree |
| `′` | arcminute | catalog arcminute |
| `s` | second | catalog second |
| `ms` | millisecond | catalog millisecond |
| `h` | hour | catalog hour |

`km/h` and `m/s` are not catalog entries. Celsius is not a catalog entry. `dB` is not a catalog entry. `milliknot` is not a catalog symbol. Latitude in `lat_e4min` is not `min`. `zone_minutes` is the time minute `min`.

## Required maps

`depth_mm` 1500 maps to stored 1500, scale `1/1`, unit `mm`.

`dpt_offset_mm` maps the same way and stays a separate signed millimetre quantity. Offset `-1200` stays `-1200`. This crate does not add depth and offset.

`sog_milliknots` 22400 maps to stored 22400, scale `1/1000`, unit `kn`. The rational is `22400/1000` `kn`. The stored integer is 22400, not 22.4.

`lat_e4min` and `lon_e4min` map to scale `1/10000` and unit `′`, name `arcmin`. Do not look up `min`.

`heading_e1deg`, `heading_mag_e1deg`, and `cog_e1deg` map to scale `1/10` and unit `°`, name `degree`. `wind_angle_e1deg` uses the same scale.

MWV `wind_speed_e3` with letter `N` maps to scale `1/1000` and unit `kn`. Letter `N` is not newton.

`water_kn_e3` maps the same knot scale and stays a different predicate from `sog_milliknots`. VBW `vbw_water_long_e3`, `vbw_water_trans_e3`, `vbw_ground_long_e3`, and `vbw_ground_trans_e3` use that knot scale and stay separate predicates.

GST millimetre predicates `gst_rms_mm`, `gst_major_mm`, `gst_minor_mm`, `gst_lat_mm`, `gst_lon_mm`, and `gst_alt_mm` map to scale `1/1` and unit `mm`. They stay separate from `depth_mm`.

`deviation_e1deg`, `variation_e1deg`, `gst_orient_e1deg`, `rsa_starboard_e1deg`, and `rsa_port_e1deg` map to scale `1/10` and unit `°`. `heading_e1deg` stays separate from `heading_mag_e1deg`. HDG deviation and variation keep the stored magnitude. This crate does not apply `E` or `W`.

`gsv_elev` and `gsv_az` map to scale `1/1` and unit `°`.

`utc_cs` maps to scale `1/100` and unit `s`. `utc_ms` maps to scale `1/1` and unit `ms`, name `millisecond`. Those two UTC fractions stay separate. `zone_hours` maps to scale `1/1` and unit `h`. `zone_minutes` maps to scale `1/1` and unit `min`, name `minute`.

`lat_e7deg` and `lon_e7deg` map to scale `1/10000000` and unit `°`. `lat_e6deg` and `lon_e6deg` map to scale `1/1000000` and unit `°`. They stay separate from `lat_e4min`, which stays arcminutes.

## Still unmapped

`temp_c_e1` stays `UnknownPredicate`. The lifter stores tenths of a degree Celsius. Catalog `C` is coulomb. There is no Celsius catalog row.

`water_kmh_e3` stays `UnknownPredicate`. `km/h` is not a catalog row. Letter `K` is not kelvin.

`pdop_e2`, `hdop_e2`, and `vdop_e2` stay `UnknownPredicate`. DOP hundredths have no catalog unit.

`gsv_snr` stays `UnknownPredicate`. The lifter stores integer dB. `dB` is not a catalog row.

`rot_e1deg_min` stays `UnknownPredicate`. Degree per minute is not a catalog row. This mapper does not invent a composed unit.

`utc_hms` stays `UnknownPredicate`. Packed `HHMMSS` is not a second count. `zda_day`, `zda_month`, `zda_year`, and `rmc_date` stay unmapped. Catalog `d` is a duration day, not a calendar day. Ids, counts, and mode integers stay unmapped.

A missing field is not zero. The mapper maps only an integer the caller already holds.

## MWV `K` and `M`

Since 0.1.3 all three MWV letters map to `kn`, so wind speeds from different instruments can be compared. The stored integer is unchanged; the scale carries the exact conversion.

| Letter | On the wire | Scale to `kn` |
|---|---|---|
| `N` | thousandths of a knot | `1/1000` |
| `K` | thousandths of a km/h | `1/1852` |
| `M` | thousandths of a m/s | `9/4630` |

One knot is 1852 m per hour, so 18.520 km/h is exactly 10 knots. `K` is not kelvin: do not call `Unit::lookup("K")`. `km/h` and `m/s` are not catalog symbols, and the record never names them.

## Caller path

1. Frame and lift the sentence with `nmea-lift`, `nmea-course`, `nmea-mwv`, or a later sentence lifter such as `nmea-vhw` or `nmea-gst`.
2. Keep the stored integer.
3. Call `map_quantity` with the predicate, the integer, and the unit letter when the predicate needs one.
4. Convert with `exact-units` using `unit_symbol` if another catalog unit is needed.
5. Do not send the stored integer through `f64` before a later equality check.
6. Pass a missing field as a query gap. Do not call this mapper with invented `0`.

A rejected lift never reaches this mapper. A refused map yields no quantity.

## Worked refusals

`map_quantity("wind_speed_e3", 100, None)` is `MissingUnitLetter`. The mapper does not invent `kn`.

`map_quantity("wind_speed_e3", 100, Some("K"))` is `100/1852` `kn`. The mapper does not treat `K` as kelvin and does not name `km/h`.

`map_quantity("fix_quality", 1, None)` is `UnknownPredicate`.

`map_quantity("lat_e4min", 28870380, None)` succeeds with unit `′`. It does not succeed with unit `min`.

`map_quantity("water_kn_e3", 10500, None)` succeeds with stored `10500`, scale `1/1000`, unit `kn`. It is not `sog_milliknots`.

`map_quantity("temp_c_e1", 179, None)` is `UnknownPredicate`. The mapper does not emit coulomb.

`map_quantity("water_kmh_e3", 19400, None)` is `UnknownPredicate`. The mapper does not emit kelvin.

`map_quantity("pdop_e2", 183, None)` is `UnknownPredicate`.

`map_quantity("gsv_snr", 42, None)` is `UnknownPredicate`.

`map_quantity("utc_ms", 0, None)` succeeds with stored `0`, scale `1/1`, unit `ms`. It is not `utc_cs`.

`map_quantity("lat_e7deg", 480117300, None)` succeeds with unit `°`. `map_quantity("lat_e4min", 28870380, None)` still uses `′`.
