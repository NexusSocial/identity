//! Implementations of [`crate::KeyGenerator`].

use crate::Ascii;

#[cfg(feature = "ed25519-dalek")]
pub mod ed25519;

#[cfg(feature = "ml-dsa")]
pub mod ml_dsa;

/// Each crypto algorithm should implement this.
///
/// See [`crate::generators`] for a list of out of the box implementations
pub trait KeyGenerator {
	/// Must be globally unique and identify a specific algorithm and key size.
	const KEYTYPE_NAME: Ascii<'static>;

	/// MUST be same length as Self::Params
	const PARAM_NAMES: &[Ascii<'static>];

	/// Inputs to the key generator used to produce a secret key.
	type Params: AsMut<[[u8; 32]]>;

	/// The secret key material returned by [`crate::Account::secret_key`].
	type SecretKey;

	/// Allocates space for the parameters (typically fixed size zero arrays).
	fn allocate_params() -> Self::Params;

	/// Constructs a [`Self::SecretKey`] from a set of parameters.
	fn make_key(self, params: Self::Params) -> Self::SecretKey;
}
