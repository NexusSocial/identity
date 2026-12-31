use key_gen2::{Ascii, generators::ed25519::Ed25519Dalek};
use ml_dsa::{Keypair, MlDsa44, Signer, Verifier};

// Usage is an english description of how this key is used, to disambiguate it from
// other keys. It is application specific, you can use whatever word(s) you think most
// explains the use case in your application.
const USAGE: Ascii<'static> = Ascii::expect("account-id");

fn main() {
	let kit = key_gen2::RecoveryKit::generate(rand::rng());
	println!("recovery phrase: {}", kit.as_display());

	// You can generate as many pseudonyms as you want from the same kit!
	let bob = kit.account(Ascii::expect("bob"));

	// We support post quantum ML-DSA-{44,65,87} signatures out of the box!
	let post_quantum = bob.secret_key(MlDsa44, USAGE);
	let msg = b"I am bob!";
	let sig = post_quantum.sign(msg);
	post_quantum
		.verifying_key()
		.verify(msg, &sig)
		.expect("sig should be valid");

	// We also support traditional elliptic curve crypto like ed25519.
	let elliptic_curve = bob.secret_key(Ed25519Dalek, USAGE);
	let sig = elliptic_curve.sign(msg);
	elliptic_curve
		.verifying_key()
		.verify_strict(msg, &sig)
		.expect("sig should be valid");

	// You can also add support for other cryptographic algorithms by implementing the
	// `KeyGenerator` trait!
}
