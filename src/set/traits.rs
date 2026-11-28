/*!
# CDTOC: Multitype Trait Implementations for `TrackNumSet`.

There's _a lot_. Haha.
*/

use crate::{
	Track,
	TrackNumSet,
};
use std::{
	num::{
		NonZeroU8,
		NonZeroU16,
		NonZeroU32,
		NonZeroU64,
		NonZeroUsize,
	},
};
use super::cast;



/// # Helper: Generic Integer Traits.
///
/// This generates `Extend`, `FromIter`, and various slice-slike `PartialEq`
/// implementations for numeric types.
macro_rules! generic {
	// Two-Way `PartialEq<T>` shorthand.
	(@eq $item:tt $ty:ty) => (
		impl PartialEq<$ty> for TrackNumSet {
			#[allow(
				clippy::allow_attributes,
				clippy::manual_range_contains,
				clippy::cast_possible_truncation,
				clippy::cast_sign_loss,
				reason = "Macro made me do it.",
			)]
			#[inline]
			fn eq(&self, other: &$ty) -> bool {
				self.iter().eq(other.iter().copied().map(|v|
					if cast!(@cond $item v) { cast!(@cast $item v) }
					else { u8::MAX }
				))
			}
		}
		impl PartialEq<TrackNumSet> for $ty {
			#[allow(
				clippy::allow_attributes,
				clippy::manual_range_contains,
				clippy::cast_possible_truncation,
				clippy::cast_sign_loss,
				reason = "Macro made me do it.",
			)]
			#[inline]
			fn eq(&self, other: &TrackNumSet) -> bool {
				other.iter().eq(self.iter().copied().map(|v|
					if cast!(@cond $item v) { cast!(@cast $item v) }
					else { u8::MAX }
				))
			}
		}
	);

	// `PartialEq` Array Expander.
	(@eqarr $item:tt $( $n:literal )+ ) => (
		$(
			generic!{ @eq $item  [$item; $n] }
			generic!{ @eq $item &[$item; $n] }
		)+
	);

	// Entrypoint.
	( $( $ty:tt, )+ ) => ($(
		generic! { @eq $ty  [$ty] }
		generic! { @eq $ty &[$ty] }
		generic! { @eq $ty  Vec<$ty> }
		generic! { @eq $ty &Vec<$ty> }
		generic! { @eqarr $ty 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32 }

		impl Extend<$ty> for TrackNumSet {
			#[allow(
				clippy::allow_attributes,
				clippy::cast_possible_truncation,
				clippy::cast_sign_loss,
				clippy::manual_range_contains,
				reason = "Macro made me do it.",
			)]
			#[inline]
			#[doc = concat!("# Extend From Iterator of [`", stringify!($ty), "`].")]
			///
			/// Extend the set with the track numbers from an arbitrary
			/// iterator.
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
			/// # use std::num::*;
			///
			/// let mut set = TrackNumSet::new();
			/// assert!(set.is_empty());
			///
			#[doc = concat!("set.extend([", cast!(@doc $ty 1), ", ", cast!(@doc $ty 2), ", ", cast!(@doc $ty 5), "]);")]
			///
			/// assert_eq!(set.len(), 3);
			///
			/// assert!(! set.contains(0)); // Nope.
			/// assert!(  set.contains(1));
			/// assert!(  set.contains(2));
			/// assert!(! set.contains(3)); // Nope.
			/// assert!(! set.contains(4)); // Nope.
			/// assert!(  set.contains(5));
			/// ```
			fn extend<I: IntoIterator<Item=$ty>>(&mut self, iter: I) {
				for v in iter {
					if cast!(@cond $ty v) { self.insert(cast!(@cast $ty v)); }
				}
			}
		}

		impl FromIterator<$ty> for TrackNumSet {
			#[allow(
				clippy::allow_attributes,
				clippy::cast_possible_truncation,
				clippy::cast_sign_loss,
				clippy::manual_range_contains,
				reason = "Macro made me do it.",
			)]
			#[inline]
			#[doc = concat!("# From Iterator of [`", stringify!($ty), "`].")]
			///
			/// Initialize a set with the track numbers from an arbitrary
			/// iterator.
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
			/// # use std::num::*;
			///
			#[doc = concat!("let set = [", cast!(@doc $ty 1), ", ", cast!(@doc $ty 2), ", ", cast!(@doc $ty 5), "]")]
			///     .into_iter()
			///     .collect::<TrackNumSet>();
			///
			/// assert_eq!(set.len(), 3);
			///
			/// assert!(! set.contains(0)); // Nope.
			/// assert!(  set.contains(1));
			/// assert!(  set.contains(2));
			/// assert!(! set.contains(3)); // Nope.
			/// assert!(! set.contains(4)); // Nope.
			/// assert!(  set.contains(5));
			///
			/// // Same thing, another way.
			/// assert_eq!(
			#[doc = concat!("    TrackNumSet::from_iter([", cast!(@doc $ty 1), ", ", cast!(@doc $ty 2), ", ", cast!(@doc $ty 5), "]),")]
			///     set,
			/// );
			/// ```
			fn from_iter<I: IntoIterator<Item=$ty>>(iter: I) -> Self {
				iter.into_iter()
					.fold(Self::new(), |acc, v|
						if cast!(@cond $ty v) { acc.with(cast!(@cast $ty v)) }
						else { acc }
					)
			}
		}
	)+);
}
generic! {
	u8, u16, u32, u64, usize,
	i8, i16, i32, i64, isize,
	NonZeroU8, NonZeroU16, NonZeroU32, NonZeroU64, NonZeroUsize,
}

impl Extend<Track> for TrackNumSet {
	#[inline]
	/// # Extend From Iterator of [`Track`].
	///
	/// Extend the set with the track numbers from an arbitrary iterator.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::{Toc, TrackNumSet};
	///
	/// let mut set = TrackNumSet::new();
	/// assert!(set.is_empty());
	///
	/// let toc = Toc::from_cdtoc("4+96+2D2B+6256+B327+D84A").unwrap();
	/// set.extend(toc.audio_tracks());
	///
	/// assert_eq!(set.len(), 4);
	/// assert!(set.contains(1));
	/// assert!(set.contains(2));
	/// assert!(set.contains(3));
	/// assert!(set.contains(4));
	/// ```
	fn extend<I: IntoIterator<Item=Track>>(&mut self, iter: I) {
		for v in iter { self.insert(cast!(@cast Track v)); }
	}
}

impl FromIterator<Track> for TrackNumSet {
	#[inline]
	/// # From Iterator of [`Track`].
	///
	/// Initialize a set with the track numbers from an arbitrary iterator.
	///
	/// ## Examples
	///
	/// ```
	/// use cdtoc::{Toc, TrackNumSet};
	///
	/// let toc = Toc::from_cdtoc("4+96+2D2B+6256+B327+D84A").unwrap();
	/// let set = toc.audio_tracks().collect::<TrackNumSet>();
	///
	/// assert_eq!(set.len(), 4);
	/// assert!(  set.contains(1));
	/// assert!(  set.contains(2));
	/// assert!(  set.contains(3));
	/// assert!(  set.contains(4));
	/// ```
	fn from_iter<I: IntoIterator<Item=Track>>(iter: I) -> Self {
		iter.into_iter()
			.fold(Self::new(), |acc, v| acc.with(cast!(@cast Track v)))
	}
}
