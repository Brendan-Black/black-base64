//! Expected values are those of RFC 4648 or of coreutils' `base64` and `basenc --base64url`, or plain by hand.

use super::*;

/// RFC 4648 section 10.
const VECTORS: [(&str, &str); 7] =
	[("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg=="), ("fooba", "Zm9vYmE="), ("foobar", "Zm9vYmFy")];

const REFUSING: [Decoding; 4] = [
	Decoding::STRICT,
	Decoding { whitespace: Whitespace::Skip, ..Decoding::STRICT },
	Decoding { padding: Padding::Optional, ..Decoding::STRICT },
	Decoding { stray_bits: StrayBits::Ignore, ..Decoding::STRICT },
];
const LENIENT: Decoding = Decoding { whitespace: Whitespace::Skip, padding: Padding::Optional, stray_bits: StrayBits::Ignore };

#[test]
fn the_examples_of_the_standard() {
	for (plain, coded) in VECTORS {
		assert_eq!(encode(plain.as_bytes()), coded.as_bytes(), "{plain}");
		for decoding in REFUSING.into_iter().chain([LENIENT]) {
			assert_eq!(decode(coded.as_bytes(), decoding).unwrap(), plain.as_bytes(), "{coded} {decoding:?}");
		}
	}
}

#[test]
fn every_kind_of_digit() {
	for (bytes, coded) in [(&[0xfb, 0xff, 0xfe][..], "+//+"), (&[0xfb, 0xff, 0xbf], "+/+/"), (&[0, 255, 128, 7], "AP+ABw==")] {
		assert_eq!(encode(bytes), coded.as_bytes());
		assert_eq!(decode(coded.as_bytes(), Decoding::STRICT).unwrap(), bytes);
	}
}

#[test]
fn base64url_has_no_padding() {
	for (bytes, coded) in [
		(&b""[..], ""),
		(b"a", "YQ"),
		(b"ab", "YWI"),
		(b"abc", "YWJj"),
		(b"abcd", "YWJjZA"),
		(&[0xfb], "-w"),
		(&[0xfb, 0xff], "-_8"),
		(&[0xfb, 0xff, 0xfe, 0xfb], "-__--w"),
	] {
		assert_eq!(encode_url(bytes), coded.as_bytes(), "{coded}");
	}
}

/// The promise to callers with secrets: no room is left over, and none was added on the way.
#[test]
fn the_encoders_allocate_the_exact_length() {
	for (length, standard, url) in
		[(0, 0, 0), (1, 4, 2), (2, 4, 3), (3, 4, 4), (4, 8, 6), (5, 8, 7), (6, 8, 8), (7, 12, 10), (8, 12, 11), (9, 12, 12), (10, 16, 14)]
	{
		let bytes = vec![7; length];
		for (coded, expected) in [(encode(&bytes), standard), (encode_url(&bytes), url)] {
			assert_eq!((coded.len(), coded.capacity()), (expected, expected), "{length}");
		}
	}
}

#[test]
fn what_no_decoding_accepts() {
	for text in ["Z", "Z===", "====", "==", "=", "Zm-_", "Zm9v!", "Zg==Zg==", "Zg=", "Zm9v=", "Zm9vY", "AAAA====", "Zg\u{b}=="] {
		for decoding in REFUSING.into_iter().chain([LENIENT]) {
			assert_eq!(decode(text.as_bytes(), decoding), None, "{text} {decoding:?}");
		}
	}
}

#[test]
fn strict_is_padded_base64_and_nothing_else() {
	for text in ["Zg", "Zg=", "Zh==", "Zm9=", "Zm9v\n", "Z g="] {
		assert_eq!(decode(text.as_bytes(), Decoding::STRICT), None, "{text}");
	}
}

#[test]
fn whitespace_skipped_and_nothing_else() {
	let skip = Decoding { whitespace: Whitespace::Skip, ..Decoding::STRICT };
	assert_eq!(decode(b" Zm9v\r\n\tYmE\x0c= \n", skip).unwrap(), b"fooba");
	assert_eq!(decode(b" \n", skip).unwrap(), b"");
	assert_eq!(decode(b"Zg= =", skip).unwrap(), b"f");
	for text in ["Zm9v\nYg", "Zh =="] {
		assert_eq!(decode(text.as_bytes(), skip), None, "{text}");
	}
}

#[test]
fn padding_left_out_and_nothing_else() {
	let optional = Decoding { padding: Padding::Optional, ..Decoding::STRICT };
	for (text, bytes) in [("Zg", "f"), ("Zm8", "fo"), ("Zm9vYg", "foob"), ("Zg==", "f")] {
		assert_eq!(decode(text.as_bytes(), optional).unwrap(), bytes.as_bytes(), "{text}");
	}
	for text in ["Z", "Zg=", "Zh", "Zm9", "Zm9v YmE"] {
		assert_eq!(decode(text.as_bytes(), optional), None, "{text}");
	}
}

#[test]
fn stray_bits_dropped_and_nothing_else() {
	let ignore = Decoding { stray_bits: StrayBits::Ignore, ..Decoding::STRICT };
	for (text, bytes) in [("Zh==", "f"), ("Zm9=", "fo")] {
		assert_eq!(decode(text.as_bytes(), ignore).unwrap(), bytes.as_bytes(), "{text}");
	}
	for text in ["Zh", "Zh==\n"] {
		assert_eq!(decode(text.as_bytes(), ignore), None, "{text}");
	}
}

/// All three at once, as YAML's `!!binary` is read.
#[test]
fn the_lenient_decoding() {
	for (text, bytes) in [("Zm9v\n YmE=", "fooba"), ("Zm9", "fo"), ("Z h", "f")] {
		assert_eq!(decode(text.as_bytes(), LENIENT).unwrap(), bytes.as_bytes(), "{text}");
	}
}
