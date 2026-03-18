use ed25519_dalek::SigningKey;
use rand::CryptoRng;

pub struct Unsealer {
    #[allow(dead_code)]
    routepub: SigningKey,
}

impl Unsealer {
    pub fn generate<R>(rng: &mut R) -> Self
    where
        R: CryptoRng + ?Sized,
    {
        Unsealer {
            routepub: SigningKey::generate(rng),
        }
    }
}
