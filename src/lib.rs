//! Base64 and base64url (RFC 4648 sections 4 and 5), on bytes.
//!
//! Secrets may be encoded here. [`encode`] and [`encode_url`] each make one allocation of exactly the final length, never
//! reallocate, and make no other copy of their input or output on the heap: a caller who wipes the `Vec` it gets has wiped
//! all of the heap that was written. That is a promise. [`decode`] makes no such promise.
//!
//! ```
//! use black_base64::{Decoding, decode, encode, encode_url};
//!
//! assert_eq!(encode(b"fo"), b"Zm8=");
//! assert_eq!(encode_url(b"fo"), b"Zm8");
//! assert_eq!(decode(b"Zm8=", Decoding::STRICT), Some(b"fo".to_vec()));
//! ```

const STANDARD_LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const URL_LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
const PAD: u8 = b'=';

/// What [`decode`] does with ASCII whitespace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whitespace {
	/// It is not base64.
	Refuse,
	/// It is dropped wherever it stands, before anything else is judged.
	Skip,
}

/// Whether [`decode`] needs the `=` at the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Padding {
	/// The length is a multiple of four.
	Required,
	/// It may be left out altogether; where any `=` stands, the text must be padded correctly.
	Optional,
}

/// What [`decode`] does with the bits of the last digit that no byte uses, where they are not zero (`Zh==`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrayBits {
	/// Refused, so that no two texts of one padding decode to the same bytes.
	Refuse,
	/// Dropped.
	Ignore,
}

/// What [`decode`] accepts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decoding {
	pub whitespace: Whitespace,
	pub padding: Padding,
	pub stray_bits: StrayBits,
}

impl Decoding {
	/// Padded base64 and nothing else.
	pub const STRICT: Decoding = Decoding { whitespace: Whitespace::Refuse, padding: Padding::Required, stray_bits: StrayBits::Refuse };
}

/// Base64 with its padding (RFC 4648 section 4), in one allocation of exactly its length.
pub fn encode(bytes: &[u8]) -> Vec<u8> {
	// Saturating: a length that does not fit makes `with_capacity` panic, instead of the `Vec` growing later.
	let mut out = Vec::with_capacity(bytes.len().div_ceil(3).saturating_mul(4));
	for group in bytes.chunks(3) {
		push_group(&mut out, group, STANDARD_LETTERS);
		out.extend((group.len()..3).map(|_| PAD));
	}
	out
}

/// Base64url without padding (RFC 4648 section 5), in one allocation of exactly its length.
pub fn encode_url(bytes: &[u8]) -> Vec<u8> {
	let rest = bytes.len() % 3;
	let last = if rest == 0 { 0 } else { rest + 1 };
	let mut out = Vec::with_capacity((bytes.len() / 3).saturating_mul(4).saturating_add(last));
	for group in bytes.chunks(3) {
		push_group(&mut out, group, URL_LETTERS);
	}
	out
}

/// The digits of one to three bytes: one more than there are bytes.
fn push_group(out: &mut Vec<u8>, group: &[u8], letters: &[u8; 64]) {
	let bits = group.iter().fold(0_usize, |bits, &byte| bits << 8 | usize::from(byte)) << (8 * (3 - group.len()));
	out.extend((0..=group.len()).map(|place| letters[bits >> (18 - 6 * place) & 63]));
}

/// The bytes that `text` stands for in the standard alphabet (RFC 4648 section 4); `None` where `decoding` does not accept it.
pub fn decode(text: &[u8], decoding: Decoding) -> Option<Vec<u8>> {
	let kept: Vec<u8>;
	let text = match decoding.whitespace {
		Whitespace::Refuse => text,
		Whitespace::Skip => {
			kept = text.iter().copied().filter(|byte| !byte.is_ascii_whitespace()).collect();
			&kept
		}
	};
	let digits = text.strip_suffix(b"==").or_else(|| text.strip_suffix(b"=")).unwrap_or(text);
	let must_be_whole = digits.len() != text.len() || decoding.padding == Padding::Required;
	// A digit alone holds no whole byte.
	if (must_be_whole && !text.len().is_multiple_of(4)) || digits.len() % 4 == 1 {
		return None;
	}
	let mut bytes = Vec::with_capacity(digits.len() / 4 * 3 + 2);
	for group in digits.chunks(4) {
		let bits = group.iter().try_fold(0_u32, |bits, &byte| Some(bits << 6 | u32::from(digit(byte)?)))? << (6 * (4 - group.len()));
		let whole = bits.to_be_bytes();
		let (used, unused) = whole[1..].split_at(group.len() - 1);
		if decoding.stray_bits == StrayBits::Refuse && unused.iter().any(|byte| *byte != 0) {
			return None;
		}
		bytes.extend_from_slice(used);
	}
	Some(bytes)
}

/// The value of a digit of the standard alphabet.
fn digit(byte: u8) -> Option<u8> {
	Some(match byte {
		b'A'..=b'Z' => byte - b'A',
		b'a'..=b'z' => byte - b'a' + 26,
		b'0'..=b'9' => byte - b'0' + 52,
		b'+' => 62,
		b'/' => 63,
		_ => return None,
	})
}

#[cfg(test)]
mod tests;
