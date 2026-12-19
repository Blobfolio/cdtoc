/*!
# CDTOC: Serde
*/

use crate::{
	Duration,
	Toc,
	Track,
	TrackPosition,
};
#[cfg(feature = "accuraterip")] use crate::AccurateRip;
#[cfg(feature = "cddb")] use crate::Cddb;
#[cfg(feature = "ctdb")]
use crate::{
	CtdbParityFingerprint,
	CtdbStrideRem,
	CtdbLookup,
	CtdbLookupEntry,
};
#[cfg(feature = "sha1")] use crate::ShaB64;
use serde_core::{
	de,
	Deserialize,
	ser::{
		self,
		SerializeStruct,
	},
	Serialize,
};
use std::fmt;
#[cfg(feature = "ctdb")] use std::str::FromStr;



/// # Helper: Counting.
macro_rules! count {
	() => ( 0 );
	($odd:tt) => ( 1 );
	($odd:tt $( $a:tt $b:tt )+) => ( (count!($($a)+) * 2) + 1 );
	($( $a:tt $b:tt )+) =>         (  count!($($a)+) * 2      );
}

/// # Helper: Struct De/Serialization.
///
/// Struct de/serialization is verbose, but straightforward when all members
/// natively support it.
macro_rules! de_ser_struct {
	( $ty:tt $( $field:ident, )+ ) => (
		#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
		impl<'de> Deserialize<'de> for $ty {
			fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
			where D: de::Deserializer<'de> {
				/// # Fields of Interest.
				const FIELDS: &[&str] = &[ $( stringify!($field), )+ ];

				/// # Visitor Instance.
				struct Visitor;

				impl<'de> de::Visitor<'de> for Visitor {
					type Value = $ty;

					#[inline]
					fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
						formatter.write_str(concat!("struct ", stringify!($ty)))
					}

					#[expect(unused_assignments, reason = "Macro made me do it.")]
					#[inline]
					fn visit_seq<V>(self, mut seq: V) -> Result<$ty, V::Error>
					where V: de::SeqAccess<'de> {
						let mut len = 0;

						$(
							let $field = seq.next_element()?
								.ok_or_else(|| de::Error::invalid_length(len, &self))?;
							len += 1;
						)+

						Ok($ty { $( $field, )+ })
					}

					#[inline]
					fn visit_map<V>(self, mut map: V) -> Result<$ty, V::Error>
					where V: de::MapAccess<'de> {
						$( let mut $field = None; )+

						while let Some(key) = map.next_key()? {
							match key {
								$(
									stringify!($field) =>
										if $field.is_none() {
											$field.replace(map.next_value()?);
										}
										else {
											return Err(de::Error::duplicate_field(stringify!($field)));
										},
								)+
								_ => return Err(de::Error::unknown_field(key, FIELDS)),
							}
						}

						$(
							let $field = $field.ok_or_else(|| de::Error::missing_field(
								stringify!($field)
							))?;
						)+

						Ok($ty { $( $field, )+ })
					}
				}

				deserializer.deserialize_struct(stringify!($ty), FIELDS, Visitor)
			}
		}

		#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
		impl Serialize for $ty {
			#[inline]
			fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
			where S: ser::Serializer {
				let mut state = serializer.serialize_struct(
					stringify!($ty),
					count!($( $field )+),
				)?;

				$( state.serialize_field(stringify!($field), &self.$field)?; )+

				state.end()
			}
		}
	);
}

/// # Helper: Deserialize as String.
macro_rules! deserialize_str_with {
	($ty:ty, $fn:ident) => (
		#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
		impl<'de> Deserialize<'de> for $ty {
			fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
			where D: de::Deserializer<'de> {
				struct Visitor;

				impl<'de> de::Visitor<'de> for Visitor {
					type Value = $ty;

					#[inline]
					fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
						f.write_str("string")
					}

					#[inline]
					fn visit_str<S>(self, src: &str) -> Result<$ty, S>
					where S: de::Error {
						<$ty>::$fn(src).map_err(de::Error::custom)
					}

					#[inline]
					fn visit_bytes<S>(self, src: &[u8]) -> Result<$ty, S>
					where S: de::Error {
						std::str::from_utf8(src)
							.map_err(de::Error::custom)
							.and_then(|s| <$ty>::$fn(s).map_err(de::Error::custom))
					}
				}

				deserializer.deserialize_str(Visitor)
			}
		}
	);
}

/// # Helper: Serialize as String.
macro_rules! serialize_with {
	($ty:ty, $fn:ident) => (
		#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
		impl Serialize for $ty {
			#[inline]
			fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
			where S: ser::Serializer { self.$fn().serialize(serializer) }
		}
	);
}



#[cfg(feature = "accuraterip")] deserialize_str_with!(AccurateRip, decode);
#[cfg(feature = "accuraterip")] serialize_with!(AccurateRip, to_string);

#[cfg(feature = "cddb")] deserialize_str_with!(Cddb, decode);
#[cfg(feature = "cddb")] serialize_with!(Cddb, to_string);

#[cfg(feature = "ctdb")] deserialize_str_with!(CtdbParityFingerprint, from_str);
#[cfg(feature = "ctdb")] serialize_with!(CtdbParityFingerprint, to_string);
#[cfg(feature = "ctdb")] de_ser_struct! { CtdbLookup entries, }
#[cfg(feature = "ctdb")]
de_ser_struct! {
	CtdbLookupEntry
	id, confidence, has_parity, parity_fingerprint, disc_checksum, track_checksums,
}

#[cfg(feature = "sha1")] deserialize_str_with!(ShaB64, decode);
#[cfg(feature = "sha1")] serialize_with!(ShaB64, to_string);

deserialize_str_with!(Toc, from_cdtoc);
serialize_with!(Toc, to_string);

deserialize_str_with!(TrackPosition, from_str);
serialize_with!(TrackPosition, as_str);

// Tracks have an extra field when "ctdb" is enabled.
cfg_select! {
	feature = "ctdb" => de_ser_struct! { Track num, pos, stride_rem, from, to, },
	_ =>                de_ser_struct! { Track num, pos,             from, to, },
}

#[cfg(feature = "ctdb")]
impl<'de> Deserialize<'de> for CtdbStrideRem {
	#[inline]
	fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
	where D: de::Deserializer<'de> {
		u8::deserialize(deserializer)
			.and_then(|v|
				Self::from_u8(v)
					.ok_or_else(|| de::Error::custom("stride remainders are 0..=9"))
			)
	}
}

#[cfg(feature = "ctdb")]
impl Serialize for CtdbStrideRem {
	#[inline]
	fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
	where S: ser::Serializer { (*self as u8).serialize(serializer) }
}

#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl<'de> Deserialize<'de> for Duration {
	#[inline]
	fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
	where D: de::Deserializer<'de> {
		u64::deserialize(deserializer).map(Self::from)
	}
}

#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl Serialize for Duration {
	#[inline]
	fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
	where S: ser::Serializer { self.0.serialize(serializer) }
}



#[cfg(test)]
mod tests {
	use super::*;

	const TOC: &str = "B+96+5DEF+A0F2+F809+1529F+1ACB3+20CBC+24E14+2AF17+2F4EA+35BDD+3B96D";

	/// # Test Serialize->Deserialize Consistency.
	macro_rules! inout {
		($input:ident, $ty:ty, $nice:literal) => (
			let s = serde_json::to_vec(&$input).expect(concat!($nice, " serialize failed."));
			let d = serde_json::from_slice::<$ty>(&s).expect(concat!($nice, " deserialize failed."));
			assert_eq!($input, d, concat!($nice, " JSON serialize/deserialize does not match the original."));
		);
	}

	#[cfg(feature = "accuraterip")]
	#[test]
	fn serde_accuraterip() {
		let accuraterip = Toc::from_cdtoc(TOC).expect("Invalid TOC.").accuraterip_id();
		inout!(accuraterip, AccurateRip, "AccurateRip");
	}

	#[cfg(feature = "cddb")]
	#[test]
	fn serde_cddb() {
		let cddb = Toc::from_cdtoc(TOC).expect("Invalid TOC.").cddb_id();
		inout!(cddb, Cddb, "CDDB");
	}

	#[cfg(feature = "ctdb")]
	#[test]
	fn serde_ctdb() {
		let ctdb = Toc::from_cdtoc(TOC).expect("Invalid TOC.").ctdb_id();
		inout!(ctdb, ShaB64, "ShaB64");
	}

	#[cfg(feature = "ctdb")]
	#[test]
	fn serde_ctdb_lookup() {
		let toc = Toc::from_cdtoc("F+96+4173+8BDF+C8C7+11443+15E6B+192F6+1DB52+21D82+26CD7+2B227+3084B+35C25+39A3F+3D63F+449EF+4E4AB").expect("Invalid TOC");
		let xml = r#"
		<entry confidence="322" crc32="b4d23c4c" hasparity="http://p.cuetools.net/66312" id="66312" npar="16" stride="5880" syndrome="P7wQVtwc6E1hkDMhoSti83FUPPUo4BoWh0Kypqj+EOM=" toc="0:16605:35657:51249:70573:89557:103008:121532:138476:158785:176529:198581:220047:235945:251305:-280921:320533" trackcrcs="4c6d94b1 bd133f68 2257c2e5 c76f2f32 accb72ec 409a6c7b 7a549620 06846dd1 d4765f63 88ca22a9 520e506c d548a07d bf186523 0d38d26e 118cf73e"/>
		<entry confidence="3" crc32="b4d23c4c" hasparity="http://p.cuetools.net/290640" id="290640" npar="8" stride="5880" syndrome="P7wQVtwc6E1hkDMhoSti8w==" toc="0:16605:35657:51249:70573:89557:103008:121532:138476:158785:176529:198581:220047:235945:251305:269521" trackcrcs="4c6d94b1 bd133f68 2257c2e5 c76f2f32 accb72ec 409a6c7b 7a549620 06846dd1 d4765f63 88ca22a9 520e506c d548a07d bf186523 0d38d26e 118cf73e"/>
		<entry confidence="1" crc32="587643ce" id="6341125" npar="16" stride="5880" syndrome="t0qBHaQ0QKb7OuEYw9KDVdzwA7JghLdhYwm4gjPuyKc=" toc="0:16605:35657:51249:70573:89557:103008:121532:138476:158785:176529:198581:220047:235945:251305:-280921:320533" trackcrcs="cca8a7ea d108985c 47b41b7e d08bb6c8 6fa021c3 684c4045 e1e78d38 ffd97252 e47f1b05 c0e50e63 9f78f9c6 d828ec93 8ef36fe9 43fa2bc7 71c6a456"/>
		<entry confidence="1" crc32="7d0a071d" id="6429741" npar="16" stride="5880" syndrome="lvgDDCDufhN/vUMouKewUhup3xhexqSXJWL8MQAe1h8=" toc="0:16605:35657:51249:70573:89557:103008:121532:138476:158785:176529:198581:220047:235945:251305:-280921:320533" trackcrcs="4c6d94b1 bd133f68 2257c2e5 c76f2f32 accb72ec 409a6c7b 7a549620 041c7586 0a931516 aea4c242 d1486c84 ddeb18fc e7e5b2bb a51e7af2 8d95a981"/>
		<entry confidence="1" crc32="f14028ba" id="6568392" npar="16" stride="5880" syndrome="n8+cxkRYqZ0xsamIoueR1wr3d4syrj1z9h+Z14iWMOg=" toc="0:16605:35657:51249:70573:89557:103008:121532:138476:158785:176529:198581:220047:235945:251305:-280921:320533" trackcrcs="4c6d94b1 bd133f68 2257c2e5 40eb0a39 accb72ec 409a6c7b 7a549620 06846dd1 d4765f63 88ca22a9 520e506c d548a07d bf186523 cf0a945f 480716b5"/>
		<entry confidence="1" crc32="4409290e" hasparity="http://p.cuetools.net/8245803" id="8245803" npar="8" stride="5880" syndrome="VFPENkYOUNuqAhpO7sKxyw==" toc="0:16605:35657:51249:70573:89557:103008:121532:138476:158785:176529:198581:220047:235945:251305:-280921:320532" trackcrcs="2d7ec3d7 9a4a3d5b 43008b1a 85b764dc 5925eb09 ec2583b7 1de64618 252cd8ca 80191812 af39effd 294cfd44 4c6391ae 7e12fd1d 017e7e3d ec85884b"/>
		<entry confidence="1" crc32="a6326677" id="9002716" npar="16" stride="5880" syndrome="A2tbpONfuaJ+v/kcP4QTllmTBc4ustObHdjtQ5mIfHo=" toc="0:16605:35657:51249:70573:89557:103008:121532:138476:158785:176529:198581:220047:235945:251305:269521" trackcrcs="dc89c1be 1096fa0a f7067d4d e88ca58d 4e53d096 785cd75e e4518545 4fe8398b c52ff630 c9dcf949 8d11591a 05286ef1 99931c94 ffa6a6d6 b54006d8"/>
		<entry confidence="1" crc32="7f6ce25d" id="9609857" npar="16" stride="5880" syndrome="Xr3+hCaJF1cAx1ITKsiNv3HlZSgtcejkJVeQk4XwOf8=" toc="0:16605:35657:51249:70573:89557:103008:121532:138476:158785:176529:198581:220047:235945:251305:-280921:320533" trackcrcs="499d2bc4 bd133f68 2257c2e5 c76f2f32 3ebc8d1f 409a6c7b 7a549620 06846dd1 d4765f63 88ca22a9 520e506c c4db42c8 ba0c9f43 0d38d26e 173ed556"/>
		<entry confidence="1" crc32="7a513c3d" id="10809080" npar="16" stride="5880" syndrome="OUwA3u1bAigAskl8T4nCmDIbOH8L2Ss7Pk4OKgdaK4g=" toc="0:16605:35657:51249:70573:89557:103008:121532:138476:158785:176529:198581:220047:235945:251305:-280921:320533" trackcrcs="4c6d94b1 bd133f68 2257c2e5 c76f2f32 accb72ec 409a6c7b 7a549620 06846dd1 761e9d00 bb6b0166 520e506c d548a07d bf186523 0d38d26e 118cf73e"/>
		<entry confidence="1" crc32="7826f1c2" id="11944141" npar="16" stride="5880" syndrome="KbxP/MErqH3QyrFLDdGGzBykVk2M/WAc/BoTcJPGDPY=" toc="0:16605:35657:51249:70573:89557:103008:121532:138476:158785:176529:198581:220047:235945:251305:-280921:320533" trackcrcs="4c6d94b1 bd133f68 2257c2e5 c76f2f32 accb72ec 409a6c7b 7a549620 06846dd1 d4765f63 88ca22a9 520e506c d548a07d bf186523 f2598e0d bdf88811"/>
		<entry confidence="1" crc32="1851bcd6" id="12732263" npar="16" stride="5880" syndrome="HgZ9tYMndEgdKEdJCa+xcY7AWhjThuIZGY/ZFRL3ZE4=" toc="0:16605:35657:51249:70573:89557:103008:121532:138476:158785:176529:198581:220047:235945:251305:-280921:320533" trackcrcs="35801e9e 4bbcc368 7370d2eb 9c0f76b5 20207479 51af6101 6c668345 324f44f7 14a14239 f1f6963f 2efe96bb 6c0dff11 db5fee1e b729296b a7ba7bf8"/>
		<entry confidence="1" crc32="a23cfd6a" id="12979735" npar="16" stride="5880" syndrome="+nUoPu1CqruaXFI1jH0fzMExYJqc1Z4Fa5quUFNQUU0=" toc="0:16605:35657:51249:70573:89557:103008:121532:138476:158785:176529:198581:220047:235945:251305:-280921:320533" trackcrcs="4c6d94b1 0f289800 04b5d414 b0f022b0 accb72ec 7c10df7e 85212213 06846dd1 d4765f63 88ca22a9 520e506c fe3690e5 e191d1e1 3b664d57 636c1eec"/>
		<entry confidence="1" crc32="2cbf9c16" id="13007570" npar="16" stride="5880" syndrome="JyTclG/Y6cTzsHHAB4CGG+B2eh51MK+RHnDtvaS+SMI=" toc="0:16605:35657:51249:70573:89557:103008:121532:138476:158785:176529:198581:220047:235945:251305:-280921:320533" trackcrcs="4c6d94b1 bd133f68 2257c2e5 e5dfe4a8 0b917fd7 66390444 b2e3c8de cdfadc8d 5e11ca96 a592254b b8a37c29 a3a48572 906643d8 3ec2ad7e f48f826d"/>
		<entry confidence="1" crc32="c968e9f3" id="13071456" npar="16" stride="5880" syndrome="TbV9TqxtVzkT3TM8DiaIAKygLuJRy3CR6mbgJKKhUdM=" toc="0:16605:35657:51249:70573:89557:103008:121532:138476:158785:176529:198581:220047:235945:251305:-280921:320533" trackcrcs="ccad70c6 00bd146a bfbe876d c76f2f32 accb72ec 409a6c7b 7a549620 c8bde932 40e6df86 88ca22a9 5b044e28 28cd3ef4 6030cd41 579fdfc0 d4dc749f"/>
		"#;
		let lookup = CtdbLookup::from_xml(xml, &toc).expect("Failed to parse lookup.");
		let entries = lookup.entries();
		assert_eq!(entries.len(), 14);

		// Lookup roundtrip.
		inout!(lookup, CtdbLookup, "CTDB Lookup");

		for e in entries.iter().cloned() {
			// Entry roundtrip.
			inout!(e, CtdbLookupEntry, "CTDB Lookup Entry");

			// Fingerprint roundtrip.
			let fingerprint = e.parity_fingerprint();
			inout!(fingerprint, CtdbParityFingerprint, "CTDB Parity Fingerprint");
		}
	}

	#[cfg(feature = "musicbrainz")]
	#[test]
	fn serde_musicbrainz() {
		let mb = Toc::from_cdtoc(TOC).expect("Invalid TOC.").musicbrainz_id();
		inout!(mb, ShaB64, "ShaB64");
	}

	#[test]
	fn serde_duration() {
		let duration = Duration::from(123_u32);
		inout!(duration, Duration, "Duration");
	}

	#[test]
	fn serde_toc() {
		let toc = Toc::from_cdtoc(TOC).expect("Invalid TOC.");
		inout!(toc, Toc, "TOC");
	}

	#[test]
	fn serde_tracks() {
		let toc = Toc::from_cdtoc(TOC).expect("Invalid TOC.");
		let tracks: Vec<Track> = toc.audio_tracks().collect();
		inout!(tracks, Vec<Track>, "Track");

		// Make sure HTOA tracks work out okay.
		let toc = Toc::from_cdtoc("15+247E+2BEC+4AF4+7368+9704+B794+E271+110D0+12B7A+145C1+16CAF+195CF+1B40F+1F04A+21380+2362D+2589D+2793D+2A760+2DA32+300E1+32B46")
			.expect("Mummies TOC failed.");
		let htoa = toc.htoa().expect("Mummies HTOA failed.");
		inout!(htoa, Track, "HTOA");
	}
}
