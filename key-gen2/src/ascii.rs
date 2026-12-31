use core::ops::Deref;

#[derive(Debug, thiserror::Error, Copy, Clone)]
#[error("was not ascii")]
pub struct AsciiErr;

#[derive(Default, Debug, Copy, Clone)]
pub struct Ascii<'a>(&'a str);

impl<'a> Ascii<'a> {
	pub const EMPTY: Self = Ascii("");

	pub const fn try_from_const(s: &'a str) -> Result<Self, AsciiErr> {
		if !s.is_ascii() {
			return Err(AsciiErr);
		}

		Ok(Self(s))
	}

	/// Same as [`Self::try_from_const`] but panics if not ascii.
	pub const fn expect(s: &'a str) -> Self {
		let Ok(ok) = Self::try_from_const(s) else {
			panic!("not ascii")
		};

		ok
	}
}

impl Deref for Ascii<'_> {
	type Target = str;

	fn deref(&self) -> &Self::Target {
		self.0
	}
}

impl<'a> TryFrom<&'a str> for Ascii<'a> {
	type Error = AsciiErr;

	fn try_from(value: &'a str) -> Result<Self, Self::Error> {
		Self::try_from_const(value)
	}
}

impl AsRef<[u8]> for Ascii<'_> {
	fn as_ref(&self) -> &[u8] {
		self.as_bytes()
	}
}

impl<T: AsRef<str>> PartialEq<T> for Ascii<'_> {
	fn eq(&self, other: &T) -> bool {
		self.0 == other.as_ref()
	}
}
