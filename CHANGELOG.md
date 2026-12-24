# Changelog


## [0.18.0](https://github.com/Blobfolio/cdtoc/releases/tag/v0.18.0) - 2026-12-24

### New

* impl `Ord`/`PartialOrd` for `Track`

### Changed

* Improved documentation
* Improved test coverage
* Miscellaneous code cleanup and lints


## [0.17.0](https://github.com/Blobfolio/cdtoc/releases/tag/v0.17.0) - 2026-12-19

### New

* impl `De`/`Serialize` for `CtdbLookup`, `CtdbLookupEntry`, `CtdbParityFingerprint`
* impl `Display` for `CtdbParityFingerprint`, `TrackPosition`
* impl `Hash` for `CtdbLookupEntry`, `CtdbParityData`, `CtdbParityFingerprint`
* impl `PartialEq` for `CtdbParityData` <-> `CtdbParityFingerprint`
* `CtdbParityData::fingerprint`
* `CtdbParityData::from_bytes`
* `CtdbParityData::npar`
* `CtdbParityData::STRIDE`
* `CtdbLookupEntry::npar`
* `CtdbLookupEntry::STRIDE`
* `CtdbLookupEntry::syndrome`
* `Toc::contains`
* `Track::accuraterip_skip_len`
* `Track::ctdb_skip_len`

### Breaking

* Rename `CtdbLookupEntry::parity_settings` to `CtdbLookupEntry::parity_fingerprint`
* Rename `CtdbParitySettings` to `CtdbParityFingerprint`
* `Track` has a new "stride_rem" member when `feature="ctdb"`, making de/serialization incompatible with past releases

### Changed

* Take `&self` (instead of `self`) for `Track::bytes` and `Track::samples`
* Improved documentation
* Improved test coverage
* Miscellaneous code cleanup and lints


## [0.16.0](https://github.com/Blobfolio/cdtoc/releases/tag/v0.16.0) - 2026-11-28

### New

* `CtdbLookup::into_entries`
* `CtdbLookup::single_track_checksums`
* `CtdbLookup::syndrome_confidence`
* `CtdbLookupEntry::disc_checksum`
* `CtdbLookupEntry::has_parity_data`
* `CtdbParityData`
* `CtdbParitySettings::parity_data_len`
* `CtdbParitySettings::parse_parity_data`
* `CtdbParitySyndrome` (type alias)
* `TrackNumSet`
* impl `Eq`/`PartialEq<[u16]>` for `CtdbParitySettings`
* impl `Ord`/`PartialOrd` for `CtdbParitySettings`

### Changed

* Parity stride is now hardcoded (`5880`)
* Improved test coverage
* Miscellaneous code cleanup and lints

### Breaking

* `CtdbParitySettings` variants now store `CtdbParitySyndrome` directly

### Removed

* `CtdbLookupEntry::album_checksum` (use `CtdbLookupEntry::disc_checksum` instead)
* `CtdbParitySettingsSized`


## [0.15.0](https://github.com/Blobfolio/cdtoc/releases/tag/v0.15.0) - 2026-11-19

### New

* `AccurateRipTrackChecksums` (type alias)
* `CtdbLookup`
* `CtdbLookupEntry`
* `CtdbParitySettings`
* `CtdbParitySettingsSized`
* `CtdbTrackChecksums` (type alias)
* `lba_to_msf`
* `msf_to_lba`
* `Toc::ctdb_lookup_url`
* `TrackPosition::new`

### Changed

* Bump MSRV to `1.99`
* `Duration::from_samples` is now const
* `Toc::audio_track` is now const
* `Toc::ctdb_checksum_url` is now an alias of `Toc::ctdb_lookup_url`
* Improved documentation
* Improved unit test coverage
* Miscellaneous code cleanup and lints

### Fixed

* CD-Extra data track position overlap checks now factor the audio leadout offset

### Breaking

* AccurateRip and CTDB checksum confidences now use `NonZero*` types


## [0.14.1](https://github.com/Blobfolio/cdtoc/releases/tag/v0.14.1) - 2026-10-01

### Changed

* Bump `brunch` to `0.12` (dev)
* Bump `dactyl` to `0.14`


## [0.14.0](https://github.com/Blobfolio/cdtoc/releases/tag/v0.14.0) - 2026-08-20

### Changed

* Bump MSRV to `1.98`
* Miscellaneous code cleanup and lints


## [0.13.2](https://github.com/Blobfolio/cdtoc/releases/tag/v0.13.2) - 2026-04-16

### Changed

* Use https for AccurateRip URLs
* Update links in docs


## [0.13.1](https://github.com/Blobfolio/cdtoc/releases/tag/v0.13.1) - 2026-04-07

### Changed

* Update CUETools URLs to new domain (`db.cue.tools`)


## [0.13.0](https://github.com/Blobfolio/cdtoc/releases/tag/v0.13.0) - 2026-03-27

### Changed

* Bump `sha1` to `0.11`
  * Remove passthrough `sha1/asm` crate feature (no longer supported upstream)


## [0.12.0](https://github.com/Blobfolio/cdtoc/releases/tag/v0.12.0) - 2026-03-05

### Changed

* Bump MSRV to `1.94`
* Miscellaneous code cleanup and lints


## [0.11.1](https://github.com/Blobfolio/cdtoc/releases/tag/v0.11.1) - 2025-09-18

### Changed

* Remove `faster-hex` dependency
* Remove `itoa` dependency
* Remove `trimothy` dependency
* Replace `serde` with `serde_core` dependency
* Various minor performance improvements
* Miscellaneous code cleanup and lints


## [0.11.0](https://github.com/Blobfolio/cdtoc/releases/tag/v0.11.0) - 2025-06-26

### Changed

* Bump `brunch` to `0.11` (dev)
* Bump `dactyl` to `0.13`
* Bump `trimothy` to `0.9`
* Bump MSRV to `1.88`
* Impl `FusedIterator` for `Tracks`
* Miscellaneous code cleanup and lints


## [0.10.0](https://github.com/Blobfolio/cdtoc/releases/tag/v0.10.0) - 2025-06-01

### Changed

* Bump `dactyl` to `0.12`
* Bump `trimothy` to `0.8`
* `Duration::to_f64_lossy` is now const
* `Duration::to_std_duration_lossy` is now const
* `Toc::audio_leadin` is now const
* `Toc::audio_leadin_normalized` is now const
* `Toc::duration` is now const
* `Toc::htoa` is now const
* `Toc::leadin` is now const
* `Toc::leadin_normalized` is now const


## [0.9.1](https://github.com/Blobfolio/cdtoc/releases/tag/v0.9.1) - 2025-05-30

### Changed

* Bump `dactyl` to `0.11`
* Miscellaneous code cleanup and lints


## [0.9.0](https://github.com/Blobfolio/cdtoc/releases/tag/v0.9.0) - 2025-05-15

### Changed

* Bump `brunch` to `0.10` (dev)
* Bump MSRV to `1.87`
* `Toc::audio_len` is now const
* `Toc::audio_sectors` is now const
* `Toc::audio_tracks` is now const
* Miscellaneous code cleanup and lints


## [0.8.1](https://github.com/Blobfolio/cdtoc/releases/tag/v0.8.1) - 2025-04-03

### Changed

* Miscellaneous code cleanup and lints


## [0.8.0](https://github.com/Blobfolio/cdtoc/releases/tag/v0.8.0) - 2025-02-25

### Changed

* Bump `brunch` to `0.9` (dev)
* Bump `dactyl` to `0.10`
* Bump MSRV to `1.85`
* Bump Rust edition to `2024`
* Bump `trimothy` to `0.7`


## [0.7.0](https://github.com/Blobfolio/cdtoc/releases/tag/v0.7.0) - 2025-02-20

### New

* `Toc::ctdb_url`
* `Toc::musicbrainz_url`

### Removed

* `AccurateRip::pretty_print`
* `ShaB64::pretty_print`

### Changed

* Miscellaneous code changes and lints


## [0.6.1](https://github.com/Blobfolio/cdtoc/releases/tag/v0.6.1) - 2025-01-09

### Changed

* Miscellaneous code changes and lints


## [0.6.0](https://github.com/Blobfolio/cdtoc/releases/tag/v0.6.0) - 2024-12-13

### Changed

* Bump `brunch` to `0.8` (dev)
* Bump `dactyl` to `0.9`
* Bump MSRV to `1.83`


## [0.5.3](https://github.com/Blobfolio/cdtoc/releases/tag/v0.5.3) - 2024-11-28

### Changed

* Bump `brunch` to `0.7` (dev)
* Bump `dactyl` to `0.8`
* Bump `trimothy` to `0.6`
* Reduce intermediary allocations for AccurateRip::to_string, ::checksum_url
* Miscellaneous code changes and lints


## [0.5.2](https://github.com/Blobfolio/cdtoc/releases/tag/v0.5.2) - 2024-11-07

### Changed

* Add (more) inline hints
* Add `Formatter` width/fill/align/etc. support for `AccurateRip`, `Cddb`, `ShaB64`
* Improve docs, test coverage


## [0.5.1](https://github.com/Blobfolio/cdtoc/releases/tag/v0.5.1) - 2024-10-10

### Changed

* Bump `faster-hex` to `0.10`


## [0.5.0](https://github.com/Blobfolio/cdtoc/releases/tag/v0.5.0) - 2024-09-05

### Changed

* Miscellaneous code cleanup and lints
* Improved documentation
* Bump MSRV to `1.81`
* Bump `brunch` to `0.6`


## [0.4.0](https://github.com/Blobfolio/cdtoc/releases/tag/v0.4.0) - 2024-07-29

### Changed

* Use new std `<[u8]>::trim_ascii`
* Bump MSRV `1.80`
* Bump `trimothy` to `0.3`


## [0.3.5](https://github.com/Blobfolio/cdtoc/releases/tag/v0.3.5) - 2024-02-08

### Changed

* Bump `dactyl` to `0.7`


## [0.3.4](https://github.com/Blobfolio/cdtoc/releases/tag/v0.3.4) - 2023-11-24

### Changed

* Bump `faster-hex` to `0.9`


## [0.3.3](https://github.com/Blobfolio/cdtoc/releases/tag/v0.3.3) - 2023-11-16

### Changed

* Add explicit lifetime (to fix [#115010](https://github.com/rust-lang/rust/issues/115010))


## [0.3.2](https://github.com/Blobfolio/cdtoc/releases/tag/v0.3.2) - 2023-10-15

### Changed

* Bump `dactyl` to `0.6`


## [0.3.1](https://github.com/Blobfolio/cdtoc/releases/tag/v0.3.1) - 2023-10-05

### Changed

* Minor code lints and cleanup
* Bump `trimothy` to `0.2`


## [0.3.0](https://github.com/Blobfolio/cdtoc/releases/tag/v0.3.0) - 2023-10-03

### New

* `AccurateRip::DRIVE_OFFSET_URL`
* `AccurateRip::parse_drive_offsets`


## [0.2.3](https://github.com/Blobfolio/cdtoc/releases/tag/v0.2.3) - 2023-09-27

### New

* `Toc::audio_leadin_normalized`
* `Toc::audio_leadout_normalized`
* `Toc::data_sector_normalized`
* `Toc::leadin_normalized`
* `Toc::leadout_normalized`


## [0.2.2](https://github.com/Blobfolio/cdtoc/releases/tag/v0.2.2) - 2023-09-12

### New

* `Toc::htoa`
* `Track::is_htoa`


## [0.2.1](https://github.com/Blobfolio/cdtoc/releases/tag/v0.2.1) - 2023-06-25

### New

* `Track::msf`
* `Track::msf_normalized`
* `Track::sector_range_normalized`

### Changed

* Bump `faster-hex` to `0.8`


## [0.2.0](https://github.com/Blobfolio/cdtoc/releases/tag/v0.2.0) - 2023-06-01

### Changed

* Bump MSRV `1.70`
* Replace some `unsafe` code blocks with safe alternatives
* Add debug/assertions for logical redundancy
* Improve unit test coverage
* Update dependencies


## [0.1.8](https://github.com/Blobfolio/cdtoc/releases/tag/v0.1.8) - 2023-04-20

### Changed

* Minor code cleanup


## [0.1.7](https://github.com/Blobfolio/cdtoc/releases/tag/v0.1.7) - 2023-02-15

### Changed

* Add `visit_seq` deserializer support for `Track`
* Require `faster-hex` dependency (it was previously optional)
* Improved hex decode/encode performance
* Improved base64 decode/encode performance for CTDB/MusicBrainz IDs

### New

* Add "asm" crate feature, disabled by default, a passthru for [sha1/asm](https://github.com/RustCrypto/hashes/blob/master/sha1/Cargo.toml#L20)
* Add `FromStr` and `TryFrom` aliases for `AccurateRip::decode`
* Add `FromStr` and `TryFrom` aliases for `Cddb::decode`
* Add `FromStr` and `TryFrom` aliases for `ShaB64::decode`

### Removed

* Obsolete "faster-hex" crate feature
* Optional "base64" crate feature


## [0.1.6](https://github.com/Blobfolio/cdtoc/releases/tag/v0.1.6) - 2023-02-04

### Changed

* Improve docs.rs environment detection
* Declare "faster-hex" feature explicitly

### New

* `AccurateRip::decode`
* `Cddb::decode`
* Return copy-friendly type for MusicBrainz and CTDB ID methods
* Added `serde` crate feature for optional de/serialization support


## [0.1.5](https://github.com/Blobfolio/cdtoc/releases/tag/v0.1.5) - 2023-01-28

### Fix

* Incorrect `Toc::to_string` for discs with exactly 16 tracks.


## [0.1.4](https://github.com/Blobfolio/cdtoc/releases/tag/v0.1.4) - 2023-01-28

### New

* `AccurateRip::pretty_print`

### Changed

* Various performance improvements


## [0.1.3](https://github.com/Blobfolio/cdtoc/releases/tag/v0.1.3) - 2023-01-26

### Changed

* Bump brunch to `0.4`


## [0.1.2](https://github.com/Blobfolio/cdtoc/releases/tag/v0.1.2) - 2023-01-10

### New

* `Toc::duration`

### Changed

* Bump `base64` to `0.21`


## [0.1.1](https://github.com/Blobfolio/cdtoc/releases/tag/v0.1.1) - 2023-01-01

### New

* `Toc::from_durations`
* `Toc::set_audio_leadin`

### Changed

* Enforce minimum audio leadin (`150`)


## [0.1.0](https://github.com/Blobfolio/cdtoc/releases/tag/v0.1.0) - 2022-12-25

Initial release!
