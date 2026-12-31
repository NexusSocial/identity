# No-std compatible recovery phrase generator for secret/private keys.

* Recovery phrases are randomly generated from 256 bits of entropy, producing a
  24 word recovery phrase, via the [BIP-39] alphabet.
* This produces a private, 512 bit seed of secret entropy. This seed is the
  final output of [BIP-39], and is passed to subsequent steps.
* {ed25519,ml-dsa} secret keys are then derived using [SLIP-21][SLIP-21] from
  the private seed.
* "Pseudonyms" aka "accounts" are also supported - each set of keys is scoped
  by the name of the account. This allows a single recovery phrase to generate
  infinite pseudonymous accounts.

[BIP-39]: https://github.com/bitcoin/bips/blob/master/bip-0039.mediawiki
[SLIP-21]: https://github.com/satoshilabs/slips/blob/master/slip-0021.md
