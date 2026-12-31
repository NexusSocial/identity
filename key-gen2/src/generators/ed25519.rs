use crate::{KeyGenerator, ascii::Ascii, generators::InitializedParams};

#[derive(Debug, Copy, Clone, Default)]
pub struct Ed25519Dalek;

impl KeyGenerator for Ed25519Dalek {
	const KEYTYPE_NAME: Ascii<'static> = Ascii::expect("ED25519");
	const PARAM_NAMES: &[Ascii<'static>] = &[Ascii::expect("b")];

	type Params = [[u8; 32]; 1];

	type SecretKey = ed25519_dalek::SigningKey;

	fn allocate_params() -> Self::Params {
		[[0; 32]; 1]
	}

	fn make_key(self, params: InitializedParams<Self::Params>) -> Self::SecretKey {
		let [b] = params.into_inner();

		ed25519_dalek::SigningKey::from_bytes(&b)
	}
}

#[cfg(test)]
mod test {
	use super::*;
	use crate::test::hmac;
	use crate::{RecoveryKit, ascii::Ascii};

	#[test]
	fn ed25519_derive() {
		let kit = RecoveryKit::new_from_entropy(crate::test::KNOWN_PHRASES[0].entropy);
		let acct = kit.account(Ascii::expect("0"));
		let secret = acct.secret_key(Ed25519Dalek, Ascii::expect("identity"));

		let usage = hmac(&acct.node.serialize()[..32], b"\0identity");
		let curve = hmac(&usage[..32], b"\0ED25519");
		let param0 = hmac(&curve[..32], b"\0b");

		assert_eq!(secret.as_bytes(), &param0[32..]);
	}
}
