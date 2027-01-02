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
| `wind_speed_e3` + `K` | `1/1852` | `kn` | `knot` |
| `wind_speed_e3` + `M` | `9/4630` | `kn` | `knot` |
| `water_kn_e3` | `1/1000` | `kn` | `knot` |
| `vbw_water_long_e3` | `1/1000` | `kn` | `knot` |
| `vbw_water_trans_e3` | `1/1000` | `kn` | `knot` |
| `vbw_ground_long_e3` | `1/1000` | `kn` | `knot` |
| `vbw_ground_trans_e3` | `1/1000` | `kn` | `knot` |
| `gst_rms_mm` | `1/1` | `mm` | `millimeter` |
| `gst_major_mm` | `1/1` | `mm` | `millimeter` |
| `gst_minor_mm` | `1/1` | `mm` | `millimeter` |
| `gst_lat_mm` | `1/1` | `mm` | `millimeter` |
| `gst_lon_mm` | `1/1` | `mm` | `millimeter` |
| `gst_alt_mm` | `1/1` | `mm` | `millimeter` |
| `deviation_e1deg` | `1/10` | `°` | `degree` |
| `variation_e1deg` | `1/10` | `°` | `degree` |
| `gst_orient_e1deg` | `1/10` | `°` | `degree` |
| `rsa_starboard_e1deg` | `1/10` | `°` | `degree` |
| `rsa_port_e1deg` | `1/10` | `°` | `degree` |
| `gsv_elev` | `1/1` | `°` | `degree` |
| `gsv_az` | `1/1` | `°` | `degree` |
| `utc_cs` | `1/100` | `s` | `second` |
| `utc_ms` | `1/1` | `ms` | `millisecond` |
| `lat_e7deg` | `1/10000000` | `°` | `degree` |
| `lon_e7deg` | `1/10000000` | `°` | `degree` |
| `lat_e6deg` | `1/1000000` | `°` | `degree` |
| `lon_e6deg` | `1/1000000` | `°` | `degree` |
| `zone_hours` | `1/1` | `h` | `hour` |
| `zone_minutes` | `1/1` | `min` | `minute` |

## Failure

`Err(MapError)` means emit no quantity. Do not invent a unit. Do not retry with a catalog lookup of the NMEA letter.

| `MapError` | When |
|---|---|
| `UnknownPredicate` | the predicate is not in the success table |
| `MissingUnitLetter` | `wind_speed_e3` with `None` or an empty letter |
| `UnexpectedUnitLetter` | a letter was given for a predicate that does not take one |
| `UnsupportedUnitLetter` | no longer returned since 0.1.3 |
| `UnknownUnitLetter` | `wind_speed_e3` with a letter other than `N`, `K`, or `M` |

## Invariants

- The stored integer is copied unchanged. Do not replace it with a float display value.
- `depth_mm` and `dpt_offset_mm` stay separate. Do not add them in this crate.
- `sog_milliknots` 22400 is rational `22400/1000` `kn`. The catalog symbol is `kn`. Milliknot is not a catalog unit.
- `lat_e4min` and `lon_e4min` use catalog `′` or the name `arcmin`. Do not look up `min`.
- MWV letter `N` maps to `kn`. Letter `N` is not newton.
- MWV letter `K` is km/h and maps to `kn` with scale `1/1852`. Letter `K` is not kelvin. Do not call `Unit::lookup("K")`.
- MWV letter `M` is m/s and maps to `kn` with scale `9/4630`. The record never names `km/h` or `m/s`.
- Unknown predicates are refused. A missing required unit letter is refused.
- This crate does not depend on `exact-units`. The caller converts afterwards.
- `water_kn_e3` stays separate from `sog_milliknots`. VBW knot predicates stay separate from both.
- `heading_e1deg` stays separate from `heading_mag_e1deg`.
- `deviation_e1deg` and `variation_e1deg` keep the stored magnitude. Do not apply hemisphere in this crate.
- `gsv_elev` and `gsv_az` are whole degrees. Do not divide them by 10.
- `zone_minutes` uses catalog `min`, name `minute`. That is the time minute. `lat_e4min` still uses `′`.
- A present stored `0` maps as zero. A missing field is not zero. Do not invent the missing integer.
- `temp_c_e1` stays unmapped. Catalog `C` is coulomb. Do not look up MTW `C`.
- `water_kmh_e3` stays unmapped. `km/h` is not a catalog row. Do not look up VHW `K` as kelvin.
- `pdop_e2`, `hdop_e2`, `vdop_e2`, `gsv_snr`, and `rot_e1deg_min` stay unmapped.
- `utc_ms` is milliseconds, catalog `ms`. It stays separate from `utc_cs`.
- `lat_e7deg` and `lon_e7deg` are signed 1e-7 degrees. `lat_e6deg` and `lon_e6deg` are signed 1e-6 degrees. They use catalog `°` and stay separate from `lat_e4min`.
- `utc_hms`, ids, counts, mode integers, and calendar fields stay unmapped. Catalog `d` is a duration day, not a calendar day.

## Out of scope

Sentence lifting, checksums, serial I/O, framing, catalog conversion, surface-depth arithmetic, giving wind speed in any unit but `kn`, query answering, and any change to `nmea-lift`, `nmea-course`, or `nmea-mwv`.

## does-not-prove

A successful map does not prove that `nmea-lift` converted units. It does not prove that `min` is arcmin. It does not prove that milliknot is a catalog unit. It does not prove that a float display value is the stored integer. It does not prove that MWV `K` is kelvin. It does not prove that a mapped depth is surface depth.

Does not prove that `water_kn_e3` is `sog_milliknots`. Does not prove that `heading_e1deg` is `heading_mag_e1deg`. Does not prove that MTW `C` is coulomb. Does not prove that VHW `K` is kelvin. Does not prove that a missing field is zero. Does not prove that an unmapped Celsius, `km/h`, DOP, or dB integer has a catalog unit.

Does not prove that `utc_ms` is `utc_cs`. Does not prove that `lat_e7deg` is `lat_e4min`. Does not prove that a calendar day is catalog duration `d`. Does not prove that packed `utc_hms` is a second count.
