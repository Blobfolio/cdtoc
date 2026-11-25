/*!
# CDTOC: Track Number Set and Iterator.
*/

mod traits;

use crate::Toc;
use std::{
	fmt,
	num::NonZeroU8,
};



/// # Helper: Macro Casting.
///
/// This helper is used to simplify codegen for types that vary *a little bit*
/// in qualification, instantiation, etc.
macro_rules! cast {
	// String representation for doctests.
	(@doc NonZeroU8    $v:literal) => ( concat!("NonZeroU8::new(", stringify!($v), ").unwrap()") );
	(@doc NonZeroU16   $v:literal) => ( concat!("NonZeroU16::new(", stringify!($v), ").unwrap()") );
	(@doc NonZeroU32   $v:literal) => ( concat!("NonZeroU32::new(", stringify!($v), ").unwrap()") );
	(@doc NonZeroU64   $v:literal) => ( concat!("NonZeroU64::new(", stringify!($v), ").unwrap()") );
	(@doc NonZeroUsize $v:literal) => ( concat!("NonZeroUsize::new(", stringify!($v), ").unwrap()") );
	(@doc $ty:tt       $v:literal) => ( concat!(stringify!($v), "_", stringify!($ty)) );

	// Turn a value into a normal integer primtive.
	(@int NonZeroU8    $v:ident) => ( $v.get() );
	(@int NonZeroU16   $v:ident) => ( $v.get() );
	(@int NonZeroU32   $v:ident) => ( $v.get() );
	(@int NonZeroU64   $v:ident) => ( $v.get() );
	(@int NonZeroUsize $v:ident) => ( $v.get() );
	(@int Track        $v:ident) => ( $v.number() );
	(@int $ty:tt       $v:ident) => ( $v );

	// Condition for whether or not a given value fits TrackNumSet bounds.
	(@cond i8           $v:ident) => ( 0 <= $v && $v <= 99 );
	(@cond i16          $v:ident) => ( 0 <= $v && $v <= 99 );
	(@cond i32          $v:ident) => ( 0 <= $v && $v <= 99 );
	(@cond i64          $v:ident) => ( 0 <= $v && $v <= 99 );
	(@cond isize        $v:ident) => ( 0 <= $v && $v <= 99 );
	(@cond $ty:tt       $v:ident) => ( cast!(@int $ty $v) <= 99 );

	// Cast to u8.
	(@cast u8        $v:ident) => ( $v );
	(@cast i8        $v:ident) => ( $v.cast_unsigned() );
	(@cast NonZeroU8 $v:ident) => ( $v.get() );
	(@cast Track     $v:ident) => ( $v.number() );
	(@cast $ty:tt    $v:ident) => ( cast!(@int $ty $v) as u8 );

	// Bits and Masks.
	(@bit $ty:tt $v:ident) => ( 1_u128 << cast!(@int $ty $v) );
	(@lo  $ty:tt $v:ident) => ( u128::MAX << cast!(@int $ty $v) );
	(@hi  $ty:tt $v:ident) => ( u128::MAX >> (127 - cast!(@int $ty $v)) );
}
use cast;



#[derive(Clone, Copy, Eq, Hash, PartialEq)]
/// # Track Number Set.
///
/// A lightweight, `Copy`-friendly "set" structure for arbitrary audio CD track
/// numbers (in the range of `0..=99`).
///
/// Got niche? Haha.
///
/// ## Examples
///
/// ```
/// use cdtoc::{Toc, Track, TrackNumSet};
/// # const fn check_track(v: Track) -> bool { v.number().is_multiple_of(2) }
/// # const fn try_fix(v: Track) -> bool { v.number().is_multiple_of(3) || v.number() == 5 }
///
/// let toc = Toc::from_cdtoc("9+96+5766+A284+E600+11FE5+15913+19A98+1E905+240CB+26280").unwrap();
/// assert_eq!(toc.audio_len(), 9);
///
/// // A media archiving project, for example, might want to keep
/// // a running list of tracks that have been "verified".
/// let mut valid = TrackNumSet::new();
/// for track in toc.audio_tracks() {
///     // Check check check…
///     if check_track(track) {
///         valid.insert(track.number());
///     }
/// }
///
/// // Disappointing!
/// assert_eq!(valid.len(), 4);
///
/// // More exhaustive efforts can now be spent where needed.
/// for track in toc.audio_tracks() {
///     if ! valid.contains(track.number()) && try_fix(track) {
///         valid.insert(track.number());
///     }
/// }
///
/// // Progress!
/// assert_eq!(valid.len(), 7);
/// ```
pub struct TrackNumSet(u128);

impl fmt::Debug for TrackNumSet {
	/// # Debug.
	///
	/// Included tracks are rendered with list-style formatting.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::TrackNumSet;
	///
	/// let set = TrackNumSet::range(1, 3);
	/// assert_eq!(
	///     format!("{set:?}"),
	///     "[1, 2, 3]",
	/// );
	/// assert_eq!(
	///     format!("{set:#?}"),
	///     "[\n    1,\n    2,\n    3,\n]",
	/// );
	/// ```
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_list().entries(self.iter()).finish()
	}
}

impl Default for TrackNumSet {
	#[inline]
	fn default() -> Self { Self::new() }
}

impl IntoIterator for TrackNumSet {
	type Item = u8;
	type IntoIter = TrackNumSetIter;
	#[inline]
	fn into_iter(self) -> Self::IntoIter { TrackNumSetIter::new(self.0) }
}
impl IntoIterator for &TrackNumSet {
	type Item = u8;
	type IntoIter = TrackNumSetIter;
	#[inline]
	fn into_iter(self) -> Self::IntoIter { TrackNumSetIter::new(self.0) }
}

impl TrackNumSet {
	/// # Supported Bit Range.
	const MASK: u128 = u128::MAX >> 28;

	/// # Max Track Number.
	///
	/// Audio CDs only support double-digit track numbers.
	const MAX: NonZeroU8 = NonZeroU8::new(99).unwrap();

	#[must_use]
	#[inline]
	/// # New Instance.
	///
	/// Initialize and return an empty set.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::TrackNumSet;
	///
	/// let set = TrackNumSet::new();
	/// assert!(set.is_empty());
	/// ```
	pub const fn new() -> Self { Self(0) }

	#[must_use]
	#[inline]
	/// # New Instance From Slice.
	///
	/// Initialize and return a new set populated from the contents of a slice.
	///
	/// <div class="warning">
	///
	/// **Warning:** values outside `0..=99` are ignored.
	///
	/// </div>
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::TrackNumSet;
	///
	/// let set = TrackNumSet::from_slice(&[3, 1, 5, 11, 12, 150]);
	/// assert_eq!(set, [1, 3, 5, 11, 12]);
	/// ```
	pub const fn from_slice(mut src: &[u8]) -> Self {
		let mut set = Self::new();
		while let [ a, rest @ .. ] = src {
			set.insert(*a);
			src = rest;
		}
		set
	}

	#[must_use]
	#[inline]
	/// # New Instance From [`Toc`].
	///
	/// Initialize a set with the exact track range of a [`Toc`], optionally
	/// including the `htoa` (if any).
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::{Toc, TrackNumSet};
	///
	/// let toc = Toc::from_cdtoc("E+1BD7+5442+A5E9+E008+14749+1B567+1CCA5+2033A+23A0C+26BE7+2B3A2+31E8C+357DA+3CDD7+430F6").unwrap();
	///
	/// // Without the HTOA.
	/// assert_eq!(
	///     TrackNumSet::from_toc(&toc, false),
	///     [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14]
	/// );
	///
	/// // With the HTOA.
	/// assert_eq!(
	///     TrackNumSet::from_toc(&toc, true),
	///     [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14]
	/// );
	///
	/// // The second argument is ignored if the TOC doesn't actually
	/// // have an HTOA.
	/// let toc = Toc::from_cdtoc("A+96+3296+6126+C5D0+F875+137FB+18259+1B0D2+1CE0D+22B16+28A7F").unwrap();
	/// assert_eq!(
	///     TrackNumSet::from_toc(&toc, false),
	///     TrackNumSet::from_toc(&toc, true),
	/// );
	/// ```
	pub const fn from_toc(toc: &Toc, htoa: bool) -> Self {
		let len = toc.audio_len();
		let mask =
			if len <= 99 { cast!(@hi usize len) }
			else {
				std::hint::cold_path();
				Self::MASK
			};

		if ! htoa || toc.htoa().is_none() { Self(mask & ! 1) }
		else { Self(mask) }
	}

	#[inline]
	#[must_use]
	/// # New Instance From Range.
	///
	/// Initialize and return a new set containing all track numbers between
	///  `min..=max`.
	///
	/// <div class="warning">
	///
	/// **Warning:** values outside `0..=99` are ignored.
	///
	/// </div>
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::TrackNumSet;
	///
	/// assert_eq!(
	///     TrackNumSet::range(1, 10),
	///     [1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
	/// );
	///
	/// // Excessive maxes are capped to 99.
	/// let set = TrackNumSet::range(0, 150);
	/// assert_eq!(set.len(), 100); // 0..=99.
	/// ```
	pub const fn range(min: u8, max: u8) -> Self {
		// Mask for min..=99.
		let mask =
			if min <= Self::MAX.get() && min <= max {
				Self::MASK & (cast!(@lo u8 min))
			}
			else {
				std::hint::cold_path();
				return Self::new();
			};

		// Chop the higher bits if needed.
		if max < Self::MAX.get() {
			Self(mask & cast!(@hi u8 max))
		}
		else { Self(mask) }
	}
}

impl TrackNumSet {
	#[inline]
	/// # Append.
	///
	/// Copy all values of `other` into `self`.
	///
	/// See also [`TrackNumSet::union`].
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::TrackNumSet;
	///
	/// let mut a = TrackNumSet::range(1, 5);
	/// let b = TrackNumSet::range(5, 10);
	/// a.append(&b);
	///
	/// assert_eq!(a, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
	/// ```
	pub const fn append(&mut self, other: &Self) { self.0 |= other.0; }

	/// # Add Track Number.
	///
	/// Add a track number to the set, returning `true` if the track hadn't
	/// already been present.
	///
	/// <div class="warning">
	///
	/// **Warning:** values outside `0..=99` are ignored.
	///
	/// </div>
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::TrackNumSet;
	///
	/// let mut set = TrackNumSet::new();
	///
	/// // Sets start out empty.
	/// assert!(set.is_empty());
	///
	/// assert!(set.insert(3));
	/// assert_eq!(set.len(), 1);
	///
	/// assert!(  set.insert(1));
	/// assert!(  set.insert(2));
	/// assert!(! set.insert(3)); // Already present.
	/// assert!(  set.insert(4));
	/// assert!(  set.insert(5));
	///
	/// assert_eq!(set.len(), 5);
	/// ```
	pub const fn insert(&mut self, track: u8) -> bool {
		if track <= Self::MAX.get() {
			let bit = cast!(@bit u8 track);
			if self.0 & bit == 0 {
				self.0 |= bit;
				true
			}
			else { false }
		}
		else { false }
	}

	#[must_use]
	#[inline]
	/// # With Track Number.
	///
	/// Return a copy of the set with the track number inserted.
	///
	/// <div class="warning">
	///
	/// **Warning:** values outside `0..=99` are ignored.
	///
	/// </div>
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::TrackNumSet;
	///
	/// let mut set = TrackNumSet::new()
	///     .with(1)
	///     .with(3)
	///     .with(5);
	///
	/// assert_eq!(set.len(), 3);
	///
	/// assert!(set.contains(1));
	/// assert!(set.contains(3));
	/// assert!(set.contains(5));
	/// ```
	pub const fn with(self, track: u8) -> Self {
		if track <= Self::MAX.get() { Self(self.0 | (cast!(@bit u8 track))) }
		else { self }
	}
}

impl TrackNumSet {
	#[inline]
	/// # Clear.
	///
	/// Empty the set.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::TrackNumSet;
	///
	/// let mut set = TrackNumSet::range(1, 13);
	/// assert!(! set.is_empty());
	///
	/// set.clear();
	/// assert!(set.is_empty());
	/// ```
	pub const fn clear(&mut self) { self.0 = 0; }

	/// # Remove Track Number.
	///
	/// Remove a track number from the set, returning `true` if it had in fact
	/// been present.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::TrackNumSet;
	///
	/// let mut set = TrackNumSet::range(1, 3);
	/// assert_eq!(set.len(), 3);
	///
	/// assert!(set.remove(1));
	/// assert_eq!(set.len(), 2);
	///
	/// assert!(! set.remove(1)); // Already removed.
	/// assert_eq!(set.len(), 2); // No change.
	///
	/// assert!(! set.contains(1)); // Nope.
	/// assert!(  set.contains(2));
	/// assert!(  set.contains(3));
	/// ```
	pub const fn remove(&mut self, track: u8) -> bool {
		if track <= Self::MAX.get() {
			let bit = cast!(@bit u8 track);
			if self.0 & bit == bit {
				self.0 &= ! bit;
				true
			}
			else { false }
		}
		else { false }
	}

	#[must_use]
	#[inline]
	/// # Without Track Number.
	///
	/// Return a copy of the set without the track number.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::TrackNumSet;
	///
	/// let mut set = TrackNumSet::range(1, 5)
	///     .without(3);
	///
	/// assert_eq!(set.len(), 4);
	///
	/// assert!(  set.contains(1));
	/// assert!(  set.contains(2));
	/// assert!(! set.contains(3)); // Nope.
	/// assert!(  set.contains(4));
	/// assert!(  set.contains(5));
	/// ```
	pub const fn without(self, track: u8) -> Self {
		if track <= Self::MAX.get() { Self(self.0 & ! (cast!(@bit u8 track))) }
		else { self }
	}
}

impl TrackNumSet {
	#[must_use]
	/// # Contains Track?
	///
	/// Returns `true` if the track number is included in the set.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::TrackNumSet;
	///
	/// let mut set = TrackNumSet::range(1, 10);
	///
	/// // All tracks between 1 and 10 are included.
	/// for i in 1..=10_u8 {
	///     assert!(set.contains(i));
	/// }
	///
	/// // Zero and eleven are not.
	/// assert!(! set.contains(0));
	/// assert!(! set.contains(11));
	///
	/// // The answer can change, of course.
	/// set.remove(3);
	/// assert!(! set.contains(3));
	/// ```
	pub const fn contains(&self, track: u8) -> bool {
		if track <= Self::MAX.get() {
			let bit = cast!(@bit u8 track);
			self.0 & bit == bit
		}
		else { false }
	}

	#[must_use]
	/// # Constant Equality.
	///
	/// Returns `true` if the sets are identical.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::TrackNumSet;
	///
	/// let a = TrackNumSet::range(1, 3);
	/// let b = TrackNumSet::new().with(1).with(2).with(3);
	/// let c = TrackNumSet::new();
	///
	/// // A & B are the same, C is not.
	/// assert!(a == b);
	/// assert!(a != c);
	/// assert!(b != c);
	///
	/// // Same as the above, but works in const contexts.
	/// assert!(  TrackNumSet::eq(&a, &b));
	/// assert!(! TrackNumSet::eq(&a, &c));
	/// assert!(! TrackNumSet::eq(&b, &c));
	/// ```
	pub const fn eq(a: &Self, b: &Self) -> bool { a.0 == b.0 }

	#[expect(clippy::cast_possible_truncation, reason = "False positive.")]
	#[must_use]
	/// # First Track.
	///
	/// Return the first track number in the set, if any.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::TrackNumSet;
	///
	/// let set = TrackNumSet::range(1, 15);
	/// assert_eq!(set.first(), Some(1));
	/// assert_eq!(set.last(),  Some(15));
	///
	/// // Empty sets have no first.
	/// assert!(TrackNumSet::new().first().is_none());
	///
	/// // The first track number can be an HTOA.
	/// let set = TrackNumSet::new().with(0).with(1).with(2);
	/// assert_eq!(set.first(), Some(0));
	/// assert_eq!(set.last(),  Some(2));
	/// ```
	pub const fn first(&self) -> Option<u8> {
		let first = self.0.trailing_zeros();
		if first <= Self::MAX.get() as u32 { Some(first as u8) }
		else { None }
	}

	#[must_use]
	#[inline]
	/// # Is Empty?
	///
	/// Returns `true` if the set is empty.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::TrackNumSet;
	///
	/// // New sets are always empty.
	/// assert!(TrackNumSet::new().is_empty());
	///
	/// // Now we're cooking.
	/// assert!(! TrackNumSet::new().with(1).is_empty());
	/// ```
	pub const fn is_empty(&self) -> bool { self.0 == 0 }

	#[expect(clippy::cast_possible_truncation, reason = "False positive.")]
	#[must_use]
	/// # Last Track.
	///
	/// Return the last track number in the set, if any.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::TrackNumSet;
	///
	/// let set = TrackNumSet::range(1, 10);
	/// assert_eq!(set.first(), Some(1));
	/// assert_eq!(set.last(),  Some(10));
	///
	/// // Empty sets have no last.
	/// assert!(TrackNumSet::new().last().is_none());
	/// ```
	pub const fn last(&self) -> Option<u8> {
		if
			let Some(last) = self.0.bit_width().checked_sub(1) &&
			last <= Self::MAX.get() as u32
		{
			Some(last as u8)
		}
		else { None }
	}

	#[expect(clippy::cast_possible_truncation, reason = "False positive.")]
	#[must_use]
	#[inline]
	/// # Number of Tracks.
	///
	/// Return the total number of tracks in the set.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::TrackNumSet;
	///
	/// // Empty is zero.
	/// assert_eq!(TrackNumSet::new().len(), 0);
	///
	/// // Only unique and qualifying values are counted.
	/// assert_eq!(
	///     TrackNumSet::new()
	///         .with(0)   // One.
	///         .with(0)   // Still one. (Duplicate.)
	///         .with(100) // Still one. (Overflow.)
	///         .with(3)   // Two.
	///         .with(2)   // Three.
	///         .with(10)  // Four.
	///         .len(),
	///     4,
	/// );
	/// ```
	pub const fn len(&self) -> u8 { self.0.count_ones() as u8 }
}

impl TrackNumSet {
	#[must_use]
	#[inline]
	/// # Difference.
	///
	/// Return a new set comprising the values unique to `self`, i.e. those
	/// absent from `other`.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::TrackNumSet;
	///
	/// let a = TrackNumSet::from_slice(&[0, 2, 4, 6, 8]);
	/// let b = TrackNumSet::from_slice(&[0, 3, 6, 9]);
	///
	/// // Both have zero and six.
	/// assert_eq!(a.difference(&b), [2, 4, 8]);
	/// assert_eq!(b.difference(&a), [3, 9]);
	/// ```
	pub const fn difference(&self, other: &Self) -> Self { Self(self.0 & ! other.0) }

	#[must_use]
	#[inline]
	/// # Intersection.
	///
	/// Return a new set comprising the values common to both `self` and
	/// `other`.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::TrackNumSet;
	///
	/// let a = TrackNumSet::range(1, 5);
	/// let b = TrackNumSet::range(5, 10);
	/// let c = a.intersection(&b);
	///
	/// // Both have track number five.
	/// assert_eq!(c.len(), 1);
	/// assert_eq!(c.first(), Some(5));
	/// assert_eq!(c.last(), Some(5));
	/// ```
	///
	/// Tip: intersection can be handy for range clamping.
	///
	/// ```
	/// # use cdtoc::TrackNumSet;
	/// let set = (1..=25).collect::<TrackNumSet>();
	///
	/// // Zeroes.
	/// assert_eq!(
	///     set.intersection(&TrackNumSet::range(0, 9)),
	///     [1, 2, 3, 4, 5, 6, 7, 8, 9],
	/// );
	///
	/// // Tens.
	/// assert_eq!(
	///     set.intersection(&TrackNumSet::range(10, 19)),
	///     [10, 11, 12, 13, 14, 15, 16, 17, 18, 19],
	/// );
	///
	/// // Twenties.
	/// assert_eq!(
	///     set.intersection(&TrackNumSet::range(20, 29)),
	///     [20, 21, 22, 23, 24, 25],
	/// );
	/// ```
	pub const fn intersection(&self, other: &Self) -> Self { Self(self.0 & other.0) }

	#[must_use]
	#[inline]
	/// # Union.
	///
	/// Return a new set comprising all the values in `self` and `other`.
	///
	/// See also [`TrackNumSet::append`].
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::TrackNumSet;
	///
	/// let a = TrackNumSet::from_iter([0, 2, 4, 6, 8]);
	/// let b = TrackNumSet::from_iter([0, 3, 6, 9]);
	///
	/// assert_eq!(
	///     a.union(&b),
	///     [0, 2, 3, 4, 6, 8, 9],
	/// );
	///
	/// // Argument order doesn't matter for a union.
	/// assert_eq!(a.union(&b), b.union(&a));
	/// ```
	pub const fn union(&self, other: &Self) -> Self { Self(self.0 | other.0) }
}

impl TrackNumSet {
	#[doc(hidden)]
	#[must_use]
	#[inline]
	/// # From Bits.
	///
	/// Recreate a set from a raw `u128` bitmask. See [`TrackNumSet::to_bits`]
	/// for details.
	///
	/// <div class="warning">
	/// <strong>Warning:</strong> bits 101..=128 will be ignored.
	/// </div>
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::TrackNumSet;
	///
	/// let set = TrackNumSet::range(1, 50);
	/// assert_eq!(
	///     set,
	///     TrackNumSet::from_bits(set.to_bits()),
	/// );
	/// ```
	pub const fn from_bits(bits: u128) -> Self { Self(bits & Self::MASK) }

	#[must_use]
	#[inline]
	/// # To Bits.
	///
	/// Return the set as a `u128` bitmask, with each enabled bit representing
	/// the track number corresponding to that power-of-two.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::TrackNumSet;
	///
	/// assert_eq!(
	///     format!("0b…{:04b}", TrackNumSet::new().with(0).to_bits()),
	///     "0b…0001",
	/// //         ^ 2.pow(0)
	/// );
	/// assert_eq!(
	///     format!("0b…{:04b}", TrackNumSet::new().with(1).to_bits()),
	///     "0b…0010",
	/// //        ^ 2.pow(1)
	/// );
	/// assert_eq!(
	///     format!("0b…{:04b}", TrackNumSet::new().with(2).to_bits()),
	///     "0b…0100",
	/// //       ^ 2.pow(2)
	/// );
	/// assert_eq!(
	///     format!("0b…{:04b}", TrackNumSet::new().with(3).to_bits()),
	///     "0b…1000",
	/// //      ^ 2.pow(3)
	/// );
	/// assert_eq!(
	///     format!("0b…{:04b}", TrackNumSet::range(0, 3).to_bits()),
	///     "0b…1111",
	/// );
	/// ```
	pub const fn to_bits(&self) -> u128 { self.0 }
}

impl TrackNumSet {
	#[inline]
	/// # Draining Iterator.
	///
	/// Remove all track numbers between `min..=max` from the set, returning
	/// in iterator for the affected values, if any.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::TrackNumSet;
	///
	/// let mut set = TrackNumSet::range(1, 12);
	///
	/// // Cut out the middle.
	/// assert_eq!(
	///     set.drain(3, 10).collect::<Vec<_>>(),
	///     [3, 4, 5, 6, 7, 8, 9, 10],
	/// );
	///
	/// // This is what's left.
	/// assert_eq!(set, [1, 2, 11, 12]);
	///
	/// // Tip: if draining everything, you don't need to know the actual
	/// // bounds; a min of zero and a max of 99 or higher will always do
	/// // the trick.
	/// assert_eq!(
	///     set.drain(u8::MIN, u8::MAX).collect::<Vec<_>>(),
	///     [1, 2, 11, 12],
	/// );
	/// assert!(set.is_empty()); // That's all, folks!
	/// ```
	pub const fn drain(&mut self, min: u8, max: u8) -> TrackNumSetIter {
		// Mask for min..=99.
		let mut mask =
			if min <= Self::MAX.get() && min <= max {
				Self::MASK & (cast!(@lo u8 min))
			}
			else {
				std::hint::cold_path();
				self.clear();
				return TrackNumSetIter::new(0);
			};

		// Clamp the mask to max, if neeeded.
		if max < Self::MAX.get() { mask &= cast!(@hi u8 max); }

		// Pull the matches and reset.
		let drain = self.0 & mask;
		self.0 &= ! mask;

		// Return an iterator over what was lost.
		TrackNumSetIter::new(drain)
	}

	#[inline]
	#[must_use]
	/// # Track Number Iterator.
	///
	/// This method returns an iterator yielding all of the included track
	/// numbers, in ascending order.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::TrackNumSet;
	///
	/// let mut set = TrackNumSet::range(1, 12);
	///
	/// // Tada!
	/// assert_eq!(set, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
	///
	/// // Sets need not be contiguous.
	/// set.remove(3);
	/// set.remove(5);
	/// set.remove(7);
	/// set.remove(8);
	/// set.remove(10);
	/// set.remove(11);
	/// set.remove(12);
	/// assert_eq!(set, [1, 2, 4, 6, 9]);
	///
	/// // Track number iteration is exact-sized.
	/// let mut iter = set.into_iter();
	///
	/// assert_eq!(iter.len(), 5); // 1, 2, 4, 6, 9
	/// assert_eq!(iter.next(), Some(1));
	///
	/// assert_eq!(iter.len(), 4); // 2, 4, 6, 9
	/// assert_eq!(iter.next(), Some(2));
	///
	/// # assert_eq!(iter.len(), 3); // 4, 6, 9
	/// # assert_eq!(iter.next(), Some(4));
	/// # assert_eq!(iter.len(), 2); // 6, 9
	/// # assert_eq!(iter.next(), Some(6));
	/// // …
	///
	/// assert_eq!(iter.len(), 1); // 9
	/// assert_eq!(iter.next(), Some(9));
	///
	/// assert_eq!(iter.len(), 0); // That's all, folks!
	/// assert!(iter.next().is_none());
	/// ```
	pub const fn iter(&self) -> TrackNumSetIter { TrackNumSetIter::new(self.0) }
}



#[derive(Debug, Clone)]
/// # `TrackNumSet` Iterator.
///
/// This struct is returned from [`TrackNumSet::iter`]. It yields all the
/// track numbers in the set in ascending order.
pub struct TrackNumSetIter(u128);

impl TrackNumSetIter {
	/// # Mask: Position.
	///
	/// The current position is stored in the highest byte.
	const MASK_POS: u128 = 0xFF00_0000_0000_0000_0000_0000_0000_0000;

	#[must_use]
	#[inline]
	/// # New.
	const fn new(set: u128) -> Self { Self(set) }

	#[must_use]
	#[inline]
	/// # Position.
	///
	/// Return the current track number to check.
	const fn pos(&self) -> u8 {
		// This is stored in the highest byte.
		((self.0 & Self::MASK_POS) >> 120) as u8
	}

	#[expect(clippy::cast_possible_truncation, reason = "False positive.")]
	#[must_use]
	#[inline]
	/// # Remaining Values.
	///
	/// Return the total remaining values, if any.
	const fn remaining(&self) -> u8 {
		// Strip the meta.
		let set = self.0 & ! Self::MASK_POS;

		// Strip the values that have already been yielded.
		let pos = self.pos();
		let set = set & (u128::MAX << pos);

		// The number of ones (left) is the answer.
		set.count_ones() as u8
	}
}

impl Iterator for TrackNumSetIter {
	type Item = u8;

	#[expect(clippy::cast_possible_truncation, reason = "False positive.")]
	fn next(&mut self) -> Option<Self::Item> {
		let limit = (self.0 & ! Self::MASK_POS).bit_width() as u8;
		let mut pos = self.pos();
		let mut next = None;

		while next.is_none() && pos <= limit {
			let bit = cast!(@bit u8 pos);

			// We found one!
			if self.0 & bit == bit { next = Some(pos); }

			pos += 1;
		}

		// Update the position.
		self.0 &= ! Self::MASK_POS;
		self.0 |= u128::from(pos) << 120;

		// Return the value, if any.
		next
	}

	#[inline]
	fn size_hint(&self) -> (usize, Option<usize>) {
		let rem = self.remaining() as usize;
		(rem, Some(rem))
	}
}

impl ExactSizeIterator for TrackNumSetIter {
	#[inline]
	fn len(&self) -> usize { self.remaining() as usize }
}

impl std::iter::FusedIterator for TrackNumSetIter {}



#[cfg(test)]
mod tests {
	use super::*;
	use std::num::{
		NonZeroU16,
		NonZeroU32,
		NonZeroU64,
		NonZeroUsize,
	};

	#[test]
	fn t_extend_from_iter() {
		// NZ ranges don't have a zero.
		const NZALL: u128 = TrackNumSet::MASK & ! 1;

		macro_rules! test {
			( $( $rng:expr , $expected:expr, )+ ) => ($(
				// Extending from a larger-than-supported typed range should
				// give us a complete set without exploding.
				let mut set = TrackNumSet::new();
				set.extend($rng);
				assert_eq!(
					set.0,
					$expected,
					"extend for range {:?}", $rng,
				);

				// Real quick, let's test that the max by itself is
				// properly ignored.
				set.clear();
				assert!(set.is_empty());
				set.extend(($rng).rev().take(1));
				assert!(set.is_empty());

				// Likewise when collecting from an iterator.
				let set = ($rng).collect::<TrackNumSet>();
				assert_eq!(set.0, $expected);

			)+);
		}

		test! {
			i8::MIN..=i8::MAX, TrackNumSet::MASK,
			-255..=255_i16,    TrackNumSet::MASK,
			-255..=255_i32,    TrackNumSet::MASK,
			-255..=255_i64,    TrackNumSet::MASK,
			-255..=255_isize,  TrackNumSet::MASK,

			u8::MIN..=u8::MAX, TrackNumSet::MASK,
			0..=255_u16,       TrackNumSet::MASK,
			0..=255_u32,       TrackNumSet::MASK,
			0..=255_u64,       TrackNumSet::MASK,
			0..=255_usize,     TrackNumSet::MASK,

			NonZeroU8::MIN..=NonZeroU8::MAX,                        NZALL,
			NonZeroU16::MIN..=NonZeroU16::from(NonZeroU8::MAX),     NZALL,
			NonZeroU32::MIN..=NonZeroU32::from(NonZeroU8::MAX),     NZALL,
			NonZeroU64::MIN..=NonZeroU64::from(NonZeroU8::MAX),     NZALL,
			NonZeroUsize::MIN..=NonZeroUsize::from(NonZeroU8::MAX), NZALL,
		}
	}

	#[test]
	fn t_range() {
		for i in 0..=TrackNumSet::MAX.get() {
			for j in i..=TrackNumSet::MAX.get() {
				let set = TrackNumSet::range(i, j);
				assert_eq!(usize::from(set.len()), (i..=j).len());
				assert!((i..=j).all(|v| set.contains(v)));

				// It should not include j+1, or i-1.
				if i != 0 {
					assert!(! set.contains(i - 1));

					// Inequality checks with i-1 added.
					let set2 = set.with(i - 1);
					assert!(set2.contains(i - 1));
					assert_ne!(set, set2);
					assert!(! TrackNumSet::eq(&set, &set2));
				}
				assert!(! set.contains(j + 1));

				// Reversing the range should be invalid.
				if i != j { assert!(TrackNumSet::range(j, i).is_empty()); }

				// FromIterator and Extend should agree.
				assert_eq!(set, (i..=j).collect::<TrackNumSet>());
				let mut set2 = TrackNumSet::new();
				set2.extend(i..=j);
				assert_eq!(set, set2);

				// Our const equal should agree as well.
				assert!(TrackNumSet::eq(&set, &set2));

				// Now let's test removal.
				for n in i..=j {
					assert!(set2.remove(n));   // Removed.
					assert!(! set2.remove(n)); // No change.
					assert!(! set2.contains(n));
				}
				assert!(set2.is_empty());

				// One more time to test insertion.
				for n in i..=j {
					assert!(set2.insert(n));   // Added.
					assert!(! set2.insert(n)); // No change.
					assert!(set2.contains(n));
				}
				assert_eq!(set, set2);
			}
		}
	}
}
