use hkdf::Hkdf;
use rand_core::OsRng;
use sha2::Sha256;
use x25519_dalek::{PublicKey, StaticSecret};

pub type PublicKeyBytes = [u8; 32];
pub type SharedKey = [u8; 32];

pub struct Keypair {
    secret: StaticSecret,
    public: PublicKey,
}

impl Keypair {
    pub fn generate() -> Self {
        let secret = StaticSecret::random_from_rng(OsRng);
        let public = PublicKey::from(&secret);

        Self { secret, public }
    }

    pub fn public_key(&self) -> PublicKeyBytes {
        self.public.to_bytes()
    }

    pub fn derive_shared_key(&self, peer_public_key: PublicKeyBytes, context: &[u8]) -> SharedKey {
        let peer_public = PublicKey::from(peer_public_key);
        let shared_secret = self.secret.diffie_hellman(&peer_public);

        derive_key(shared_secret.as_bytes(), context)
    }
}

fn derive_key(shared_secret: &[u8; 32], context: &[u8]) -> SharedKey {
    let hkdf = Hkdf::<Sha256>::new(Some(context), shared_secret);
    let mut output = [0_u8; 32];

    hkdf.expand(b"oblivious-transfer/x25519/v1", &mut output)
        .expect("32-byte HKDF output length is valid");

    output
}

#[cfg(test)]
mod tests {
    use super::Keypair;

    #[test]
    fn peers_derive_the_same_key() {
        let alice = Keypair::generate();
        let bob = Keypair::generate();
        let context = b"ot-session-1";

        let alice_key = alice.derive_shared_key(bob.public_key(), context);
        let bob_key = bob.derive_shared_key(alice.public_key(), context);

        assert_eq!(alice_key, bob_key);
    }

    #[test]
    fn context_separates_derived_keys() {
        let alice = Keypair::generate();
        let bob = Keypair::generate();

        let first = alice.derive_shared_key(bob.public_key(), b"ot-session-1");
        let second = alice.derive_shared_key(bob.public_key(), b"ot-session-2");

        assert_ne!(first, second);
    }
}
