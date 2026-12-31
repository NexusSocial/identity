use crate::{KeyGenerator, ascii::Ascii, generators::InitializedParams};

pub type MlDsa44SigningKey = ml_dsa::SigningKey<ml_dsa::MlDsa44>;
pub type MlDsa65SigningKey = ml_dsa::SigningKey<ml_dsa::MlDsa65>;
pub type MlDsa87SigningKey = ml_dsa::SigningKey<ml_dsa::MlDsa87>;

macro_rules! helper {
	($generator:ty, $signing:ty, $keytype:literal) => {
		pub use $generator;

		impl KeyGenerator for $generator {
			const KEYTYPE_NAME: Ascii<'static> = Ascii::expect($keytype);
			const PARAM_NAMES: &[Ascii<'static>] = &[Ascii::expect("seed")];

			type Params = [[u8; 32]; 1];

			type SecretKey = $signing;

			fn allocate_params() -> Self::Params {
				[[0; 32]; 1]
			}

			fn make_key(
				self,
				params: InitializedParams<Self::Params>,
			) -> Self::SecretKey {
				let [seed] = params.into_inner();

				<$signing>::from_seed(&ml_dsa::Seed::from(seed))
			}
		}
	};
}

helper!(ml_dsa::MlDsa44, MlDsa44SigningKey, "ML-DSA-44");
helper!(ml_dsa::MlDsa65, MlDsa65SigningKey, "ML-DSA-65");
helper!(ml_dsa::MlDsa87, MlDsa87SigningKey, "ML-DSA-87");

#[cfg(test)]
mod test {
	extern crate alloc;

	use super::*;
	use crate::test::hmac;
	use crate::{RecoveryKit, ascii::Ascii};

	fn do_test<P: ml_dsa::MlDsaParams>(
		name: &str,
		generator: impl KeyGenerator<SecretKey = ml_dsa::SigningKey<P>>,
	) {
		let kit = RecoveryKit::new_from_entropy(crate::test::KNOWN_PHRASES[0].entropy);
		let acct = kit.account(Ascii::expect("0"));
		let secret = acct.secret_key(generator, Ascii::expect("identity"));

		let usage = hmac(&acct.node.serialize()[..32], b"\0identity");
		let curve = hmac(&usage[..32], alloc::format!("\0{name}").as_bytes());
		let param0 = hmac(&curve[..32], b"\0seed");

		assert_eq!(secret.as_seed().as_slice(), &param0[32..]);
	}

	#[test]
	fn ml_dsa_44_derive() {
		do_test("ML-DSA-44", MlDsa44);
	}

	#[test]
	fn ml_dsa_65_derive() {
		do_test("ML-DSA-65", MlDsa65);
	}

	#[test]
	fn ml_dsa87_derive() {
		do_test("ML-DSA-87", MlDsa87);
	}
}
