#![no_std]

use core::str::FromStr;

use bip39::{Language, Mnemonic};
use slip21_ng::{MasterNode, Node};

pub use crate::ascii::Ascii;
use crate::generators::{InitializedParams, KeyGenerator};

mod ascii;
pub mod generators;

const ENTROPY_BYTES: usize = 32;
const PHRASE_LEN: usize = 24;
const CONTEXT: &str = "nexus-v1";

#[derive(Debug, thiserror::Error)]
#[error("my err")]
pub enum MyErr {
	#[error("expected phrase of length 24, got {0}")]
	InvalidPhraseLen(usize),
	Bip39(#[from] bip39::Error),
}

#[derive(Debug)]
pub struct RecoveryKit {
	m: Mnemonic,
	n: Node,
}

impl PartialEq for RecoveryKit {
	fn eq(&self, other: &Self) -> bool {
		self.m == other.m
	}
}

impl Eq for RecoveryKit {}

impl RecoveryKit {
	pub fn generate(mut rng: impl rand_core::RngCore) -> Self {
		let mut entropy = [0; ENTROPY_BYTES];
		rng.fill_bytes(&mut entropy);

		Self::new_from_entropy(entropy)
	}

	pub fn new_from_entropy(entropy: [u8; 32]) -> Self {
		let m = bip39::Mnemonic::from_entropy_in(Language::English, &entropy)
			.expect("infallible: length enforced already");

		Self::try_from_mnemonic(m).expect("infallible: length enforced")
	}

	fn try_from_mnemonic(m: Mnemonic) -> Result<Self, MyErr> {
		let count = m.word_count();
		if count != PHRASE_LEN {
			return Err(MyErr::InvalidPhraseLen(count));
		}

		let n = MasterNode::new_from_seed(m.to_seed_normalized(""));
		let n = n.child([CONTEXT]);

		Ok(Self { m, n })
	}

	pub fn to_words(&self) -> [&'static str; PHRASE_LEN] {
		let mut buf = [""; PHRASE_LEN];
		let mut i = 0;
		for w in self.m.words() {
			buf[i] = w;
			i += 1;
		}
		assert_eq!(PHRASE_LEN, i, "sanity");

		buf
	}

	pub fn account<'a>(&self, account_index: Ascii<'a>) -> Account<'a> {
		let node = self.n.child([account_index.as_bytes()]);

		Account {
			node,
			name: account_index,
		}
	}

	pub fn as_display(&self) -> &(impl core::fmt::Display + core::fmt::Debug) {
		&self.m
	}
}

impl FromStr for RecoveryKit {
	type Err = MyErr;

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		let m = bip39::Mnemonic::parse_in_normalized(Language::English, s)?;

		Self::try_from_mnemonic(m)
	}
}

#[derive(Debug)]
pub struct Account<'a> {
	node: slip21_ng::Node,
	name: Ascii<'a>,
}

impl<'a> Account<'a> {
	pub fn name(&self) -> Ascii<'a> {
		self.name
	}

	pub fn secret_key<K: KeyGenerator>(
		&self,
		generator: K,
		usage: Ascii<'a>,
	) -> K::SecretKey {
		let usage = self.node.child([usage, K::KEYTYPE_NAME]);
		let mut params = K::allocate_params();
		assert_eq!(
			params.as_mut().len(),
			K::PARAM_NAMES.len(),
			"mismatched params length"
		);
		for (&p_name, p) in K::PARAM_NAMES.iter().zip(params.as_mut().iter_mut()) {
			*p = usage.child([p_name]).key().0;
		}

		generator.make_key(InitializedParams(params))
	}
}

#[cfg(test)]
mod test {
	use super::*;
	use crate::ascii::Ascii;
	use color_eyre::eyre;
	use hex_literal::hex;
	use hmac::{KeyInit as _, Mac};
	use sha2::Sha512;

	const SEED_BYTES: usize = 64;

	pub(crate) struct Example {
		pub entropy: [u8; ENTROPY_BYTES],
		pub phrase: Ascii<'static>, // `PHRASE_LEN` words
		pub seed_empty_password: [u8; SEED_BYTES],
	}

	// terse unwrap
	const fn u<T: Copy, E: Copy>(r: Result<T, E>) -> T {
		let Ok(t) = r else {
			panic!("failed to unwrap");
		};

		t
	}

	// terse create ascii
	const fn a(s: &str) -> Ascii<'_> {
		let Ok(ascii) = Ascii::try_from_const(s) else {
			panic!("not ascii")
		};

		ascii
	}

	// Generated from https://iancoleman.io/bip39/
	pub(crate) const KNOWN_PHRASES: &[Example] = &[Example {
		entropy: hex!(
			"71bac318678fd69a3f51fc225a968f04003bcc37235473ccb95aad0a14f495c7"
		),
		phrase: u(Ascii::try_from_const(
			"immune stock ship someone word escape wool display car start phrase amount admit toward symptom hedgehog inherit grape find foam pattern kid finish toast",
		)),
		seed_empty_password: hex!(
			"32d9c45e00f69a944b1d76262d78c2c8b559f8ce73f4b04238c30514de2d7e208348403ade7d24081ad251f1bdad97f3b245a446374db0888444637f36632367"
		),
	}];

	pub(crate) fn hmac(k: &[u8], m: &[u8]) -> [u8; 64] {
		let mut mac = hmac::SimpleHmac::<Sha512>::new_from_slice(k).unwrap();
		mac.update(m);
		mac.finalize().into_bytes().into()
	}

	#[test]
	fn known_phrases() -> eyre::Result<()> {
		for e in KNOWN_PHRASES {
			// phrase round trips
			let k = RecoveryKit::from_str(&e.phrase)?;
			assert_eq!(k.to_words().join(" "), *e.phrase);

			// phrase matches expected seed
			assert_eq!(k.m.to_seed_normalized(""), e.seed_empty_password);

			// phrase matches expected entropy
			assert_eq!(k, RecoveryKit::new_from_entropy(e.entropy));
			{
				let (entropy, len) = k.m.to_entropy_array();
				let entropy = &entropy[..len];
				assert_eq!(entropy, e.entropy);
			}

			// master node matches expected value
			let mnode = hmac(
				&hmac(b"Symmetric key seed", &e.seed_empty_password)[..32],
				b"\0nexus-v1",
			);
			assert_eq!(k.n.key().as_bytes(), &mnode[32..]);

			// account0 matches expected value
			let acct = k.account(a("bar"));
			{
				assert_eq!(acct.name, "bar");
				let expected_bar = hmac(&mnode[..32], b"\0bar");
				assert_eq!(acct.node.serialize(), &expected_bar);
				assert_eq!(acct.node.key().as_bytes(), &expected_bar[32..]);
			}
		}

		Ok(())
	}
}
