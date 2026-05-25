// Alice

use crate::round::{Round1Payload, Round2State};

pub struct Sender {
    name: String,
    r1_payload: Option<Round1Payload>,
    r2_state: Option<Round2State>,
}

impl Sender {
    pub fn new(name: String) -> Self {
        Self {
            name,
            r1_payload: None,
            r2_state: None,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn r1_receive(&mut self, payload: Round1Payload) {
        self.r1_payload = Some(payload);
    }

    pub fn round1_payload(&self) -> Option<Round1Payload> {
        self.r1_payload
    }

    pub fn r2_send(&mut self) -> Round2State {
        let state = Round2State::default();
        self.r2_state = Some(state.clone());
        state
    }
}
