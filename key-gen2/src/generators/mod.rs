//! Implementations of [`crate::KeyGenerator`].

use crate::Ascii;

#[cfg(feature = "ed25519-dalek")]
pub mod ed25519;

#[cfg(feature = "ml-dsa")]
pub mod ml_dsa;

/// Each crypto algorithm should implement this.
///
/// See [`crate::generators`] for a list of out of the box implementations.
///
/// It is recommended to only implement this if you know what you are doing.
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
	///
	/// Consumers of code shouldn't call this function directly. It is used by internal
	/// business logic of [`crate::RecoveryKit`] and by implementors of `KeyGenerator`.
	#[doc(hidden)]
	fn allocate_params() -> Self::Params;

	/// Constructs a [`Self::SecretKey`] from a set of parameters.
	///
	/// Consumers of code shouldn't call this function directly. It is used by internal
	/// business logic of [`crate::RecoveryKit`] and by implementors of `KeyGenerator`.
	#[doc(hidden)]
	fn make_key(self, params: InitializedParams<Self::Params>) -> Self::SecretKey;
}

/// Will be passed to [`KeyGenerator::make_key`] by [`crate::RecoveryKit`].
#[doc(hidden)]
pub struct InitializedParams<T>(pub(crate) T);

impl<T> InitializedParams<T> {
	pub fn into_inner(self) -> T {
		self.0
	}
}
