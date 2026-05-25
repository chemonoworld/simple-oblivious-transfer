use hkdf::Hkdf;
use k256::{
    AffinePoint, EncodedPoint, ProjectivePoint, Scalar,
    elliptic_curve::{
        Field,
        sec1::{FromEncodedPoint, ToEncodedPoint},
    },
};
use rand_core::OsRng;
use sha2::Sha256;

pub type PublicKeyBytes = [u8; 33];
pub type SharedKey = [u8; 32];

#[derive(Clone)]
pub struct Keypair {
    secret: Scalar,
    public: AffinePoint,
}

impl Keypair {
    pub fn generate() -> Self {
        let secret = Scalar::random(&mut OsRng);
        let public = AffinePoint::from(ProjectivePoint::GENERATOR * secret);

        Self { secret, public }
    }

    pub fn public_key(&self) -> PublicKeyBytes {
        encode_point(self.public)
    }

    pub fn derive_shared_key(&self, peer_public_key: PublicKeyBytes, context: &[u8]) -> SharedKey {
        let peer_public = decode_point(peer_public_key);
        let shared_point = AffinePoint::from(ProjectivePoint::from(peer_public) * self.secret);

        derive_key(&encode_point(shared_point), context)
    }
}

fn encode_point(point: AffinePoint) -> PublicKeyBytes {
    let encoded = point.to_encoded_point(true);
    let bytes = encoded.as_bytes();
    let mut output = [0_u8; 33];

    output.copy_from_slice(bytes);
    output
}

fn decode_point(bytes: PublicKeyBytes) -> AffinePoint {
    let encoded = EncodedPoint::from_bytes(bytes).expect("valid compressed secp256k1 point bytes");

    Option::<AffinePoint>::from(AffinePoint::from_encoded_point(&encoded))
        .expect("valid secp256k1 public point")
}

fn derive_key(shared_point: &PublicKeyBytes, context: &[u8]) -> SharedKey {
    let hkdf = Hkdf::<Sha256>::new(Some(context), shared_point);
    let mut output = [0_u8; 32];

    hkdf.expand(b"oblivious-transfer/secp256k1/v1", &mut output)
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
