use crate::{Keypair, PublicKeyBytes};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReceiverSelection {
    point: PublicKeyBytes,
}

impl ReceiverSelection {
    pub fn from_secp256k1_point(point: PublicKeyBytes) -> Self {
        Self { point }
    }

    pub fn point(&self) -> PublicKeyBytes {
        self.point
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Round1Payload {
    receiver_selection: ReceiverSelection,
}

impl Round1Payload {
    pub fn receiver_selection(&self) -> ReceiverSelection {
        self.receiver_selection
    }
}

pub struct Round1State {
    receiver_keypair: Keypair,
    choice: bool,
}

impl Round1State {
    pub fn receiver_select(choice: bool) -> (Self, Round1Payload) {
        let receiver_keypair = Keypair::generate();
        let receiver_selection =
            ReceiverSelection::from_secp256k1_point(receiver_keypair.public_key());
        let payload = Round1Payload { receiver_selection };

        (
            Self {
                receiver_keypair,
                choice,
            },
            payload,
        )
    }

    pub fn choice(&self) -> bool {
        self.choice
    }

    pub fn receiver_public_key(&self) -> PublicKeyBytes {
        self.receiver_keypair.public_key()
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Round2State {}

#[cfg(test)]
mod tests {
    use super::Round1State;

    #[test]
    fn receiver_selection_carries_secp256k1_public_point() {
        let (state, payload) = Round1State::receiver_select(true);

        assert!(state.choice());
        assert_eq!(
            payload.receiver_selection().point(),
            state.receiver_public_key()
        );
    }
}
