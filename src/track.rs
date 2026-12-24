/*!
# CDTOC: Track
*/

use crate::{
	Duration,
	lba_to_msf,
};
#[cfg(feature = "ctdb")] use crate::CtdbStrideRem;
#[cfg(any(feature = "accuraterip", feature = "ctdb"))] use crate::SAMPLES_PER_SECTOR;
use std::{
	cmp::Ordering,
	fmt,
	range::legacy::Range,
};



#[derive(Debug, Clone, Copy, Eq, Hash, PartialEq)]
/// # Audio Track.
///
/// This struct holds the details for an audio track, allowing you to fetch
/// things like duration, sector positioning, etc.
///
/// It is the return value of [`Toc::audio_track`](crate::Toc::audio_track).
pub struct Track {
	/// # Track Number.
	pub(super) num: u8,

	/// # Track Position.
	pub(super) pos: TrackPosition,

	#[cfg(feature = "ctdb")]
	/// # Stride Remainder (Disc).
	///
	/// This holds the number of sectors between audio lead-in and leadout that
	/// don't divide nicely into CTDB's ten-sector stride.
	pub(super) stride_rem: CtdbStrideRem,

	/// # Sector Range: Start.
	pub(super) from: u32,

	/// # Sector Range: End (Exclusive).
	pub(super) to: u32,
}

impl Ord for Track {
	/// # Ordering.
	///
	/// ```
	/// use cdtoc::Toc;
	///
	/// // Tracks are sorted primarily by number.
	/// let toc1 = Toc::from_cdtoc("4+96+2D2B+6256+B327+D84A").unwrap();
	/// let tracks1 = toc1.audio_tracks().collect::<Vec<_>>();
	/// assert_eq!(tracks1.len(), 4);
	/// assert!(tracks1.is_sorted());
	///
	/// // And secondarily by start/end sector positions.
	/// let toc2 = Toc::from_cdtoc("4+B6+76B6+10635+1575C+1B64A").unwrap();
	/// let tracks2 = toc2.audio_tracks().collect::<Vec<_>>();
	/// assert!(
	///     tracks1.len() == tracks2.len() &&
	///     tracks1.iter().zip(tracks2.iter()).all(|(a, b)| a < b)
	/// );
	///
	/// // Comparison beyond that isn't particularly meaningful, but it is
	/// // consistent.
	/// let toc3 = Toc::from_cdtoc("1+96+2D2B").unwrap();
	/// let tracks3 = toc3.audio_tracks().collect::<Vec<_>>();
	///
	/// // Same number and location.
	/// assert_eq!(tracks1[0].number(),       tracks3[0].number());
	/// assert_eq!(tracks1[0].sector_range(), tracks3[0].sector_range());
	///
	/// // But different in other ways.
	/// assert!(tracks1[0] <  tracks3[0]);
	/// assert!(tracks1[0] != tracks3[0]);
	/// ```
	fn cmp(&self, other: &Self) -> Ordering {
		cfg_select! {
			feature = "ctdb" => {
				// Destructing is a cheap way to ensure that any future structural
				// changes wind up reflected here too.
				let Self { num, pos, stride_rem, from, to } = *self;

				match num.cmp(&other.num) {
					Ordering::Equal => match (from, to).cmp(&(other.from, other.to)) {
						Ordering::Equal => match (pos as u8).cmp(&(other.pos as u8)) {
							Ordering::Equal => stride_rem.cmp(&other.stride_rem),
							cmp => cmp,
						},
						cmp => cmp,
					},
					cmp => cmp,
				}

			},
			_ => {
				let Self { num, pos, from, to } = *self;

				match num.cmp(&other.num) {
					Ordering::Equal => match (from, to).cmp(&(other.from, other.to)) {
						Ordering::Equal => (pos as u8).cmp(&(other.pos as u8)),
						cmp => cmp,
					},
					cmp => cmp,
				}
			},
		}
	}
}

impl PartialOrd for Track {
	#[inline]
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) }
}

impl Track {
	#[cfg_attr(
		not(feature = "ctdb"),
		expect(unused_variables, reason = "Usage is conditional."),
	)]
	#[must_use]
	/// # New.
	pub(super) const fn new(
		num: u8,
		pos: TrackPosition,
		from: u32,
		to: u32,
		total_sectors: u32,
	) -> Self {
		Self {
			num,
			pos,
			#[cfg(feature = "ctdb")] stride_rem: CtdbStrideRem::from_sectors(total_sectors),
			from,
			to,
		}
	}
}

impl Track {
	#[must_use]
	/// # Const Equality.
	///
	/// Same as `a == b`, but const.
	///
	/// ```
	/// use cdtoc::{Toc, Track};
	///
	/// let toc = Toc::from_cdtoc("9+96+5766+A284+E600+11FE5+15913+19A98+1E905+240CB+26280").unwrap();
	/// let tracks: Vec<Track> = toc.audio_tracks().collect();
	///
	/// for [a, b] in tracks.array_windows() {
	///     // Each track equals itself.
	///     assert!(*a == *a);
	///     assert!(Track::eq(a, a));
	///
	///     // But not its neighbor.
	///     assert!(*a != *b);
	///     assert!(! Track::eq(a, b));
	/// }
	/// ```
	pub(crate) const fn eq(a: &Self, b: &Self) -> bool {
		cfg_select! {
			feature = "ctdb" => {
				// Destructing is a cheap way to ensure that any future structural
				// changes wind up reflected here too.
				let Self { num, pos, stride_rem, from, to } = *a;

				num == b.num &&
				TrackPosition::eq(pos, b.pos) &&
				CtdbStrideRem::eq(stride_rem, b.stride_rem) &&
				from == b.from &&
				to == b.to
			},
			_ => {
				let Self { num, pos, from, to } = *a;

				num == b.num &&
				TrackPosition::eq(pos, b.pos) &&
				from == b.from &&
				to == b.to
			},
		}
	}
}

impl Track {
	#[must_use]
	/// # Byte Size.
	///
	/// Return the equivalent RAW PCM byte size for this track.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::Toc;
	///
	/// let toc = Toc::from_cdtoc("9+96+5766+A284+E600+11FE5+15913+19A98+1E905+240CB+26280").unwrap();
	/// let track = toc.audio_track(9).unwrap();
	/// assert_eq!(
	///     track.bytes(),
	///     20_295_408,
	/// );
	/// ```
	pub const fn bytes(&self) -> u64 { self.sectors() as u64 * 2352 }

	#[must_use]
	/// # Duration.
	///
	/// Return the track duration (seconds + frames).
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::Toc;
	///
	/// let toc = Toc::from_cdtoc("4+96+2D2B+6256+B327+D84A").unwrap();
	/// let track = toc.audio_track(1).unwrap();
	/// assert_eq!(track.duration().to_string(), "00:02:32+13");
	/// ```
	pub const fn duration(&self) -> Duration { Duration(self.sectors() as u64) }

	#[must_use]
	/// # Is HTOA?
	///
	/// Return `true` if this is a pre-gap hidden track.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::Toc;
	///
	/// let toc = Toc::from_cdtoc("15+247E+2BEC+4AF4+7368+9704+B794+E271+110D0+12B7A+145C1+16CAF+195CF+1B40F+1F04A+21380+2362D+2589D+2793D+2A760+2DA32+300E1+32B46").unwrap();
	///
	/// // This will return true for the HTOA.
	/// let htoa = toc.htoa().unwrap();
	/// assert!(htoa.is_htoa());
	///
	/// // And false for everything else.
	/// assert!(toc.audio_tracks().all(|v| ! v.is_htoa()));
	/// ```
	pub const fn is_htoa(&self) -> bool {
		self.num == 0 &&
		self.from == 150 &&
		matches!(self.pos, TrackPosition::Invalid)
	}

	#[must_use]
	/// # MSF.
	///
	/// Return the (beginning) MSF — minutes, seconds, and frames — of the
	/// track.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::Toc;
	///
	/// let toc = Toc::from_cdtoc("4+96+2D2B+6256+B327+D84A").unwrap();
	/// let track = toc.audio_track(2).unwrap();
	/// assert_eq!(track.msf(), (2, 34, 13));
	/// ```
	pub const fn msf(&self) -> (u32, u8, u8) { lba_to_msf(self.from) }

	#[must_use]
	/// # MSF (Normalized).
	///
	/// Return the (beginning) MSF — minutes, seconds, and frames — of the
	/// track, _without_ the mandatory 150-sector CD lead-in.
	///
	/// In other words, this value will always be two seconds less than
	/// [`Track::msf`].
	///
	/// Most applications expect a normalized MSF, so this is probably the
	/// version you'll want to use.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::Toc;
	///
	/// let toc = Toc::from_cdtoc("4+96+2D2B+6256+B327+D84A").unwrap();
	/// let track = toc.audio_track(2).unwrap();
	/// assert_eq!(track.msf(), (2, 34, 13));
	/// assert_eq!(track.msf_normalized(), (2, 32, 13));
	/// ```
	pub const fn msf_normalized(&self) -> (u32, u8, u8) { lba_to_msf(self.from - 150) }

	#[must_use]
	/// # Number.
	///
	/// Return the track number.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::Toc;
	///
	/// let toc = Toc::from_cdtoc("4+96+2D2B+6256+B327+D84A").unwrap();
	/// assert_eq!(toc.audio_track(2).unwrap().number(), 2_u8);
	/// ```
	pub const fn number(&self) -> u8 { self.num }

	#[must_use]
	/// # Disc Position.
	///
	/// Return whether or not this track appears first, last, or somewhere in
	/// between on the disc.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::{Toc, TrackPosition};
	///
	/// let toc = Toc::from_cdtoc("4+96+2D2B+6256+B327+D84A").unwrap();
	/// assert_eq!(toc.audio_track(1).unwrap().position(), TrackPosition::First);
	/// assert_eq!(toc.audio_track(2).unwrap().position(), TrackPosition::Middle);
	/// assert_eq!(toc.audio_track(3).unwrap().position(), TrackPosition::Middle);
	/// assert_eq!(toc.audio_track(4).unwrap().position(), TrackPosition::Last);
	/// ```
	pub const fn position(&self) -> TrackPosition { self.pos }

	#[must_use]
	/// # Total Samples.
	///
	/// Return the total number of samples.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::Toc;
	///
	/// let toc = Toc::from_cdtoc("9+96+5766+A284+E600+11FE5+15913+19A98+1E905+240CB+26280").unwrap();
	/// let track = toc.audio_track(9).unwrap();
	/// assert_eq!(
	///     track.samples(),
	///     5_073_852,
	/// );
	/// ```
	pub const fn samples(&self) -> u64 { self.duration().samples() }

	#[must_use]
	/// # Sector Size.
	///
	/// Return the number of sectors occupied by this track.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::Toc;
	///
	/// let toc = Toc::from_cdtoc("4+96+2D2B+6256+B327+D84A").unwrap();
	/// let track = toc.audio_track(1).unwrap();
	/// assert_eq!(track.sectors(), 11_413_u32);
	/// ```
	pub const fn sectors(&self) -> u32 { self.to - self.from }

	#[must_use]
	/// # Sector Range.
	///
	/// Return the range of sectors — `start..end` — occupied by this track.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::Toc;
	///
	/// let toc = Toc::from_cdtoc("4+96+2D2B+6256+B327+D84A").unwrap();
	/// let track = toc.audio_track(1).unwrap();
	/// assert_eq!(track.sector_range(), 150..11_563);
	///
	/// // If you just want the length, sectors() can get that more
	/// // directly, but it works out the same either way:
	/// assert_eq!(track.sector_range().len(), track.sectors() as usize);
	/// ```
	pub const fn sector_range(&self) -> Range<u32> { self.from..self.to }

	#[must_use]
	/// # Normalized Sector Range.
	///
	/// Return the range of sectors — `start..end` — occupied by this track,
	/// _without_ the mandatory 150-sector CD lead-in.
	///
	/// In other words, the start and end will be 150 less than the range
	/// reported by [`Track::sector_range`].
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::Toc;
	///
	/// let toc = Toc::from_cdtoc("4+96+2D2B+6256+B327+D84A").unwrap();
	/// let track = toc.audio_track(1).unwrap();
	/// assert_eq!(track.sector_range(), 150..11_563);
	/// assert_eq!(track.sector_range_normalized(), 0..11_413);
	/// ```
	pub const fn sector_range_normalized(&self) -> Range<u32> {
		self.from - 150..self.to - 150
	}
}

#[cfg(feature = "accuraterip")]
#[cfg_attr(docsrs, doc(cfg(feature = "accuraterip")))]
impl Track {
	#[must_use]
	/// # AccurateRip Verification Coverage Gap(s).
	///
	/// AccurateRip verification skips the first and final few samples of
	/// disc audio to account for accessibility differences between drives.
	///
	/// This method returns the number of leading and trailing stereo samples,
	/// if any, that need to be skipped when calculating the track's V1 and V2
	/// checksums.
	///
	/// Returns `None` if the track is HTOA or too short for verification.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::Toc;
	///
	/// let toc = Toc::from_cdtoc("4+B6+76B6+10635+1575C+1B64A").unwrap();
	///
	/// // HTOA are not verifiable.
	/// let htoa = toc.htoa().unwrap();
	/// assert!(htoa.accuraterip_skip_len().is_none());
	///
	/// // Everything else generally is.
	/// let mut tracks = toc.audio_tracks();
	/// assert_eq!(
	///     tracks.next().unwrap().accuraterip_skip_len(),
	///     Some((2939, 0)), // The first loses a fixed amount off the top.
	/// );
	/// assert_eq!(
	///     tracks.next().unwrap().accuraterip_skip_len(),
	///     Some((0, 0)),    // Full coverage.
	/// );
	/// assert_eq!(
	///     tracks.next().unwrap().accuraterip_skip_len(),
	///     Some((0, 0)),    // Full coverage.
	/// );
	/// assert_eq!(
	///     tracks.next().unwrap().accuraterip_skip_len(),
	///     Some((0, 2940)), // The last loses a fixed amount off the end.
	/// );
	/// # assert!(tracks.next().is_none());
	///
	/// // A single-track disc's single track loses out on both ends.
	/// let toc = Toc::from_cdtoc("1+96+51A59").unwrap();
	/// let track = toc.audio_track(1).unwrap();
	/// assert_eq!(
	///     track.accuraterip_skip_len(),
	///     Some((2939, 2940)),
	/// );
	/// ```
	///
	/// In practice, this method is most useful when calculating AccurateRip
	/// checksums for a ([properly offset](https://www.accuraterip.com/driveoffsets.htm))
	/// track rip.
	///
	/// ```
	/// # use cdtoc::Toc;
	/// # let toc = Toc::from_cdtoc("4+B6+76B6+10635+1575C+1B64A").unwrap();
	/// # let pcm: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 8];
	/// // Verify track two from raw PCM bytes, i.e. &[u8].
	/// let track = toc.audio_track(2).unwrap();
	///
	/// if
	///     // The track is verifiable, and…
	///     let Some((start, end)) = track.accuraterip_skip_len() &&
	///
	///     // The slice can be grouped into sample-sized chunks with no
	///     // remainder, and…
	///     let (samples, &[]) = pcm.as_chunks::<4>() &&
	///
	///     // The total number of PCM samples matches what's expected for
	///     // the track.
	///     samples.len() as u64 == track.samples()
	/// {
	///     // Convert the skip counts to a range (for the `samples` slice).
	///     let rng =
	///         usize::from(start)..
	///         samples.len().saturating_sub(usize::from(end));
	///
	///     // The checksums are calculated in 64-bit space.
	///     let mut v1 = 0_u64;
	///     let mut v2 = 0_u64;
	///
	///     // Loop the whole slice; skips still need to advance the index.
	///     for (idx, [a, b, c, d]) in samples.iter().copied().enumerate() {
	///         if rng.contains(&idx) {
	///             // The "line" checksum is just the wrapping product of the
	///             // sample (as an integer) and its from-one index.
	///             let line = u64::from_le_bytes([a, b, c, d, 0, 0, 0, 0])
	///                 .wrapping_mul(idx as u64 + 1);
	///
	///             // Version one checksums are nothing more than the
	///             // wrapping sum of all covered lines. Haha.
	///             v1 = v1.wrapping_add(line);
	///
	///             // Version two checksums make _slightly_ better use of the
	///             // data by summing the high and low bytes separately.
	///             v2 = v2.wrapping_add(line >> 32)
	///                 .wrapping_add(line & 0xFFFF_FFFF);
	///         }
	///     }
	///
	///     // Discard any remaining high bytes, et voilà, the official
	///     // AccurateRip checksums!
	///     let v1 = (v1 & 0xFFFF_FFFF) as u32;
	///     let v2 = (v2 & 0xFFFF_FFFF) as u32;
	/// }
	/// ```
	pub const fn accuraterip_skip_len(&self) -> Option<(u16, u16)> {
		/// # Five Sectors in Samples.
		const FIVE: u16 = SAMPLES_PER_SECTOR * 5;

		let pos = self.position();
		if pos.is_valid() {
			let start =
				if pos.is_first() { FIVE - 1 }
				else { 0 };
			let end =
				if pos.is_last() { FIVE }
				else { 0 };

			// Return it if we got it.
			if
				(start == 0 && end == 0) ||
				((start + end + SAMPLES_PER_SECTOR) as u64) < self.samples()
			{
				return Some((start, end));
			}
		}

		None
	}
}

#[cfg(feature = "ctdb")]
#[cfg_attr(docsrs, doc(cfg(feature = "ctdb")))]
impl Track {
	#[must_use]
	/// # CTDB Verification Coverage Gap(s).
	///
	/// CUETools verification skips the first and final few samples of disc
	/// audio to account for stride and drive accessibility differences.
	///
	/// This method returns the number of leading and trailing stereo samples,
	/// if any, that need to be trimmed from the track when calculating its
	/// CRC32 checksum.
	///
	/// Returns `None` if the track is HTOA or too short for verification.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::Toc;
	///
	/// let toc = Toc::from_cdtoc("4+B6+76B6+10635+1575C+1B64A").unwrap();
	///
	/// // HTOA are not verifiable.
	/// let htoa = toc.htoa().unwrap();
	/// assert!(htoa.ctdb_skip_len().is_none());
	///
	/// // Everything else generally is.
	/// let mut tracks = toc.audio_tracks();
	/// assert_eq!(
	///     tracks.next().unwrap().ctdb_skip_len(),
	///     Some((5880, 0)), // The first loses a fixed amount off the top.
	/// );
	/// assert_eq!(
	///     tracks.next().unwrap().ctdb_skip_len(),
	///     Some((0, 0)),    // Full coverage.
	/// );
	/// assert_eq!(
	///     tracks.next().unwrap().ctdb_skip_len(),
	///     Some((0, 0)),    // Full coverage.
	/// );
	/// assert_eq!(
	///     tracks.next().unwrap().ctdb_skip_len(),
	///     Some((0, 5880)), // The last loses a variable amount off the end.
	/// );
	/// # assert!(tracks.next().is_none());
	///
	/// // A single-track disc's single track loses out on both ends.
	/// let toc = Toc::from_cdtoc("1+96+51A59").unwrap();
	/// let track = toc.audio_track(1).unwrap();
	/// assert_eq!(
	///     track.ctdb_skip_len(),
	///     Some((5880, 8820)),
	/// );
	/// ```
	///
	/// In practice, this method is most useful when calculating CTDB
	/// checksums for a ([properly offset](https://www.accuraterip.com/driveoffsets.htm))
	/// track rip.
	///
	/// ```
	/// # mod crc32fast { pub(super) const fn hash(src: &[u8]) -> u32 { 0 } }
	/// # use cdtoc::Toc;
	/// # let toc = Toc::from_cdtoc("4+B6+76B6+10635+1575C+1B64A").unwrap();
	/// # let pcm: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 8];
	/// // Verify track two from raw PCM bytes, i.e. &[u8].
	/// let track = toc.audio_track(2).unwrap();
	///
	/// if
	///     // The track is verifiable, and…
	///     let Some((start, end)) = track.ctdb_skip_len() &&
	///
	///     // The PCM data length matches what's expected for the track.
	///     pcm.len() as u64 == track.bytes()
	/// {
	///     // Convert the skip counts to a byte range for the slice.
	///     let rng =
	///         usize::from(start) * 4..
	///         pcm.len().saturating_sub(usize::from(end) * 4);
	///
	///     // Unlike AccurateRip, CUETools sticks with tried and true
	///     // CRC32 for its checksums.
	///     let crc = crc32fast::hash(&pcm[rng]);
	/// }
	/// ```
	pub const fn ctdb_skip_len(&self) -> Option<(u16, u16)> {
		/// # Ten Sectors in Samples.
		const TEN: u16 = SAMPLES_PER_SECTOR * 10;

		let pos = self.position();
		if pos.is_valid() {
			let start =
				if pos.is_first() { TEN }
				else { 0 };
			let end =
				if pos.is_last() { TEN + self.stride_rem.samples() }
				else { 0 };

			// Return it if we got it.
			if
				(start == 0 && end == 0) ||
				((start + end + SAMPLES_PER_SECTOR) as u64) < self.samples()
			{
				return Some((start, end));
			}
		}

		None
	}
}



#[derive(Debug)]
/// # Audio Tracks Iterator.
///
/// This is an iterator of [`Track`] details for a given [`Toc`](crate::Toc),
/// returned by [`Toc::audio_tracks`](crate::Toc::audio_tracks).
pub struct Tracks<'a> {
	#[expect(clippy::struct_field_names, reason = "They're tracks!")]
	/// # All Tracks.
	tracks: &'a [u32],

	/// # Leadin.
	leadin: u32,

	/// # Leadout.
	leadout: u32,

	/// # Current Index.
	///
	/// Each call to `Tracks.next()` will attempt to yield `tracks[pos]`. The
	/// value is incremented afterward to prepare for the next `next` call.
	pos: usize,
}

impl Iterator for Tracks<'_> {
	type Item = Track;

	#[expect(clippy::cast_possible_truncation, reason = "False positive.")]
	fn next(&mut self) -> Option<Self::Item> {
		let len = self.tracks.len();
		if len <= self.pos { return None; }

		let num = (self.pos + 1) as u8;
		let pos = TrackPosition::from((self.pos + 1, len));
		let from = self.tracks[self.pos];
		let to =
			if self.pos + 1 < len { self.tracks[self.pos + 1] }
			else { self.leadout };

		self.pos += 1;

		Some(Track::new(num, pos, from, to, self.leadout - self.leadin))
	}

	#[inline]
	fn size_hint(&self) -> (usize, Option<usize>) {
		let len = self.len();
		(len, Some(len))
	}
}

impl ExactSizeIterator for Tracks<'_> {
	#[inline]
	fn len(&self) -> usize { self.tracks.len().saturating_sub(self.pos) }
}

impl std::iter::FusedIterator for Tracks<'_> {}

impl<'a> Tracks<'a> {
	/// # New.
	pub(super) const fn new(tracks: &'a [u32], leadin: u32, leadout: u32) -> Self {
		Self { tracks, leadin, leadout, pos: 0 }
	}
}



/// # Helper: Positions.
macro_rules! pos {
	( $( $( #[doc = $doc:expr] )+ $k:ident $v:literal $str:literal $bytes:literal, )+ ) => (
		#[repr(u8)]
		#[derive(Debug, Clone, Copy, Eq, Hash, PartialEq)]
		/// # Track Position.
		///
		/// This enum is used to differentiate between first, middle, and final track
		/// positions within the context of a given table of contents.
		///
		/// Variants of this type are returned by [`Track::position`].
		pub enum TrackPosition {
			$(
				$( #[doc = $doc] )+
				$k = $v,
			)+
		}

		impl fmt::Display for TrackPosition {
			#[inline]
			fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
				f.write_str(self.as_str())
			}
		}

		impl TrackPosition {
			/// # All Positions.
			const ALL: [Self; 5] = [ $( Self::$k ),+ ];

			#[must_use]
			/// # As Str.
			///
			/// Return the equivalent string slice for the variant.
			///
			/// ```
			/// use cdtoc::TrackPosition;
			///
			$(
				#[doc = concat!("assert_eq!(TrackPosition::", stringify!($k), ".as_str(), \"", $str, "\");")]
			)+
			/// ```
			pub const fn as_str(self) -> &'static str {
				match self {
					$( Self::$k => $str, )+
				}
			}

			#[cfg(feature = "serde")]
			/// # From String Slice.
			///
			/// This is only used for deserialization.
			pub(crate) const fn from_str(src: &str) -> Result<Self, &'static str> {
				match src.as_bytes() {
					$( $bytes => Ok(TrackPosition::$k), )+
					_ => Err("invalid TrackPosition"),
				}
			}
		}
	);
}

pos! {
	/// # Invalid.
	///
	/// This is used for track numbers that are out of range, including pre-gap
	/// hidden tracks (#0).
	Invalid 0 "Invalid" b"Invalid",

	/// # The First Track.
	First   1 "First"   b"First",

	/// # Somewhere in the Middle.
	Middle  2 "Middle"  b"Middle",

	/// # The Last Track.
	Last    3 "Last"    b"Last",

	/// # The Only Track.
	Only    4 "Only"    b"Only",
}

/// # Sanity Checks.
const _: () = {
	let mut slice = TrackPosition::ALL.as_slice();

	// First should be zero.
	assert!(slice[0] as u8 == 0, "BUG: TrackPosition::Invalid should be zero.");

	while let [ next, rest @ .. ] = slice {
		// Should equal itself.
		assert!(
			TrackPosition::eq(*next, *next) &&
			(rest.is_empty() || ! TrackPosition::eq(*next, rest[0])),
			"BUG: `TrackPosition::eq`",
		);

		// Variants should be sequantial.
		assert!(
			rest.is_empty() || (*next as u8) + 1 == (rest[0] as u8),
			"BUG: `TrackPosition` variants are not sequential.",
		);

		// To/From Str.
		#[cfg(feature = "serde")]
		match TrackPosition::from_str(next.as_str()) {
			Ok(res) if TrackPosition::eq(*next, res) => {},
			_ => panic!("BUG: TrackPosition to/from str roundtrip failed."),
		}

		slice = rest;
	}
};

/// # Helper: Position Tuple.
macro_rules! pos_tuple {
	($($ty:ty),+) => ($(
		impl From<($ty, $ty)> for TrackPosition {
			fn from(src: ($ty, $ty)) -> Self {
				if src.0 == 0 || src.1 < src.0 { Self::Invalid }
				else if src.0 == 1 {
					if src.1 == 1 { Self::Only }
					else { Self::First }
				}
				else if src.0 == src.1 { Self::Last }
				else { Self::Middle }
			}
		}
	)+);
}

pos_tuple!(u8, u16, u32, u64, usize);

impl TrackPosition {
	#[must_use]
	/// # New.
	///
	/// Create a position from a track number and total track count.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::TrackPosition;
	///
	/// assert_eq!(TrackPosition::new(1, 3), TrackPosition::First);
	/// assert_eq!(TrackPosition::new(2, 3), TrackPosition::Middle);
	/// assert_eq!(TrackPosition::new(3, 3), TrackPosition::Last);
	///
	/// // Single-track discs get their own designation.
	/// assert_eq!(TrackPosition::new(1, 1), TrackPosition::Only);
	///
	/// // HTOA tracks are qualified as "invalid".
	/// assert_eq!(TrackPosition::new(0, 10), TrackPosition::Invalid);
	///
	/// // Invalid tracks are also invalid. Haha.
	/// assert_eq!(TrackPosition::new(12, 10), TrackPosition::Invalid);
	///
	/// // You can also use `From` if that feels more natural.
	/// for i in 0..10_u8 {
	///     assert_eq!(
	///         TrackPosition::new(i, 10),
	///         TrackPosition::from((i, 10_u8)),
	///     );
	/// }
	/// ```
	pub const fn new(track: u8, total: u8) -> Self {
		if track == 0 || total < track { Self::Invalid }
		else if track == 1 {
			if total == 1 { Self::Only }
			else { Self::First }
		}
		else if track == total { Self::Last }
		else { Self::Middle }
	}

	#[must_use]
	/// # Const Equality.
	///
	/// Same as `a == b`, but const.
	const fn eq(a: Self, b: Self) -> bool { (a as u8) == (b as u8) }

	#[must_use]
	/// # Is Valid?
	///
	/// Returns `true` if the position is anything other than [`TrackPosition::Invalid`].
	pub const fn is_valid(self) -> bool { ! matches!(self, Self::Invalid) }

	#[must_use]
	/// # Is First?
	///
	/// This returns `true` if the track appears at spot #1 on the disc.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::TrackPosition;
	///
	/// // Yep!
	/// assert!(TrackPosition::First.is_first());
	/// assert!(TrackPosition::Only.is_first());
	///
	/// // Nope!
	/// assert!(! TrackPosition::Middle.is_first());
	/// assert!(! TrackPosition::Last.is_first());
	/// ```
	pub const fn is_first(self) -> bool { matches!(self, Self::First | Self::Only) }

	#[must_use]
	/// # Is Last?
	///
	/// This returns `true` if the track appears at the end of the disc.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::TrackPosition;
	///
	/// // Yep!
	/// assert!(TrackPosition::Last.is_last());
	/// assert!(TrackPosition::Only.is_last());
	///
	/// // Nope!
	/// assert!(! TrackPosition::First.is_last());
	/// assert!(! TrackPosition::Middle.is_last());
	/// ```
	pub const fn is_last(self) -> bool { matches!(self, Self::Last | Self::Only) }
}
