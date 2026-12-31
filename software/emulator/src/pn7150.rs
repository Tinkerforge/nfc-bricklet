//! NFC controller PN7150 with one tag in front of the antenna. It is controlled with NCI messages,
//! see the NCI specification of the NFC Forum and the user manual UM10936 of the PN7150.

use std::collections::VecDeque;

const HEADER_LENGTH: usize = 3;

const DATA: [u8; 2] = [0x00, 0x00];
const CORE_RESET: [u8; 2] = [0x20, 0x00];
const CORE_INIT: [u8; 2] = [0x20, 0x01];
const CORE_SET_CONFIG: [u8; 2] = [0x20, 0x02];
const CORE_GET_CONFIG: [u8; 2] = [0x20, 0x03];
const RF_DISCOVER: [u8; 2] = [0x21, 0x03];
const RF_DISCOVER_SELECT: [u8; 2] = [0x21, 0x04];
const RF_DEACTIVATE: [u8; 2] = [0x21, 0x06];
const RF_T3T_POLLING: [u8; 2] = [0x21, 0x08];

const CORE_CONN_CREDITS_NTF: [u8; 2] = [0x60, 0x06];
const RF_INTF_ACTIVATED_NTF: [u8; 2] = [0x61, 0x05];
const RF_DEACTIVATE_NTF: [u8; 2] = [0x61, 0x06];
const RF_T3T_POLLING_NTF: [u8; 2] = [0x61, 0x08];

const STATUS_OK: u8 = 0x00;
const STATUS_DISCOVERY_ALREADY_STARTED: u8 = 0xA0;

const DEACTIVATE_TO_IDLE: u8 = 0;
const DEACTIVATE_TO_DISCOVERY: u8 = 3;

const INTERFACE_FRAME: u8 = 0x01;
const INTERFACE_ISO_DEP: u8 = 0x02;
const INTERFACE_TAG_CMD: u8 = 0x80;

const PROTOCOL_T1T: u8 = 0x01;
const PROTOCOL_T2T: u8 = 0x02;
const PROTOCOL_T3T: u8 = 0x03;
const PROTOCOL_ISO_DEP: u8 = 0x04;
const PROTOCOL_T5T: u8 = 0x06;
const PROTOCOL_MIFARE: u8 = 0x80;

const POLL_NFC_A: u8 = 0x00;
const POLL_NFC_F: u8 = 0x02;
const POLL_ISO15693: u8 = 0x06;

const T1T_READ_ID: u8 = 0x78;
const APDU_SELECT_PHONE_APP: &[u8] = b"\x00\xA4\x04\x00\x07TFNFCID\x00";
const APDU_GET_PHONE_ID: &[u8] = b"\x00\xCA\x00\x01\x00";
const APDU_OK: [u8; 2] = [0x90, 0x00];
const APDU_NOT_FOUND: [u8; 2] = [0x6A, 0x82];
const PHONE_ID_LENGTH: usize = 20;

/// Same values as in the API of the NFC Bricklet.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum TagType {
    MifareClassic = 0,
    Type1 = 1,
    #[default]
    Type2 = 2,
    Type3 = 3,
    Type4 = 4,
    Type5 = 5,
    Phone = 6,
}

impl TagType {
    pub fn from_number(number: u8) -> Option<Self> {
        Some(match number {
            0 => Self::MifareClassic,
            1 => Self::Type1,
            2 => Self::Type2,
            3 => Self::Type3,
            4 => Self::Type4,
            5 => Self::Type5,
            6 => Self::Phone,
            _ => return None,
        })
    }

    pub fn is_id_length_valid(self, length: usize) -> bool {
        match self {
            Self::Type1 => length == 4,
            Self::Type3 | Self::Type5 => length == 8,
            Self::Phone => length == 10,
            _ => matches!(length, 4 | 7 | 10),
        }
    }
}

#[derive(Default)]
pub struct Pn7150 {
    pub tag_type: TagType,
    pub tag_id: Vec<u8>,
    pub is_tag_detected: bool,
    is_discovering: bool,
    responses: VecDeque<Vec<u8>>,
}

impl Pn7150 {
    pub fn reset(&mut self) {
        self.is_discovering = false;
        self.responses.clear();
    }

    pub fn receive(&mut self) -> Option<Vec<u8>> {
        self.responses.pop_front()
    }

    pub fn send(&mut self, message: &[u8]) {
        let Some((header, payload)) = message.split_at_checked(HEADER_LENGTH) else {
            return;
        };

        let command = [header[0], header[1]];

        match command {
            DATA => {
                self.respond(CORE_CONN_CREDITS_NTF, &[1, 0, 1]);

                if let Some(response) = self.get_tag_response(payload) {
                    self.respond(DATA, &response);
                }
            }
            CORE_RESET => {
                self.reset();
                self.acknowledge(command, &[STATUS_OK, 0x10, 1]);
            }
            CORE_INIT => self.acknowledge(
                command,
                &[
                    STATUS_OK, 0x03, 0x0E, 0x02, 0x00, // Features
                    3, 0x01, 0x02, 0x80, // Interfaces
                    1, 0x00, 0x01, 0xFF, 0x00, 0x02, // Limits
                    0x04, 0x88, 0x10, 0x01, 0xA0, // NXP PN7150
                ],
            ),
            CORE_SET_CONFIG => self.acknowledge(command, &[STATUS_OK, 0]),
            CORE_GET_CONFIG => {
                // Only used to read back the time stamp of the config. It is written again if it is different.
                let mut response = vec![STATUS_OK, 1, payload[1], payload[2], 32];
                response.extend([0; 32]);
                self.acknowledge(command, &response);
            }
            RF_DISCOVER if self.is_discovering => {
                self.acknowledge(command, &[STATUS_DISCOVERY_ALREADY_STARTED])
            }
            RF_DISCOVER => {
                self.acknowledge(command, &[STATUS_OK]);
                self.discover();
            }
            RF_DISCOVER_SELECT => {
                self.acknowledge(command, &[STATUS_OK]);
                self.activate_tag();
            }
            RF_DEACTIVATE => {
                let deactivation_type = payload[0];
                self.acknowledge(command, &[STATUS_OK]);
                self.respond(RF_DEACTIVATE_NTF, &[deactivation_type, 0]);

                match deactivation_type {
                    DEACTIVATE_TO_IDLE => self.is_discovering = false,
                    DEACTIVATE_TO_DISCOVERY => self.discover(),
                    _ => {}
                }
            }
            RF_T3T_POLLING => {
                self.acknowledge(command, &[STATUS_OK]);

                if self.tag_type == TagType::Type3 && !self.tag_id.is_empty() {
                    let mut response = vec![STATUS_OK, 1, 16];
                    response.extend(&self.tag_id);
                    response.extend([0xFF; 8]);
                    self.respond(RF_T3T_POLLING_NTF, &response);
                }
            }
            _ => self.acknowledge(command, &[STATUS_OK]),
        }
    }

    fn respond(&mut self, header: [u8; 2], payload: &[u8]) {
        let mut response = vec![header[0], header[1], payload.len() as u8];
        response.extend(payload);
        self.responses.push_back(response);
    }

    fn acknowledge(&mut self, command: [u8; 2], payload: &[u8]) {
        self.respond([command[0] ^ 0x60, command[1]], payload);
    }

    fn discover(&mut self) {
        self.is_discovering = true;
        self.activate_tag();
    }

    fn activate_tag(&mut self) {
        if self.tag_id.is_empty() {
            return;
        }

        let (interface, protocol, technology) = match self.tag_type {
            TagType::MifareClassic => (INTERFACE_TAG_CMD, PROTOCOL_MIFARE, POLL_NFC_A),
            TagType::Type1 => (INTERFACE_FRAME, PROTOCOL_T1T, POLL_NFC_A),
            TagType::Type2 => (INTERFACE_FRAME, PROTOCOL_T2T, POLL_NFC_A),
            TagType::Type3 => (INTERFACE_FRAME, PROTOCOL_T3T, POLL_NFC_F),
            TagType::Type4 | TagType::Phone => (INTERFACE_ISO_DEP, PROTOCOL_ISO_DEP, POLL_NFC_A),
            TagType::Type5 => (INTERFACE_FRAME, PROTOCOL_T5T, POLL_ISO15693),
        };

        let parameters = match self.tag_type {
            TagType::Type3 => [&[1, 16], &self.tag_id[..], &[0xFF; 8]].concat(),
            TagType::Type5 => {
                let id: Vec<u8> = self.tag_id.iter().rev().copied().collect();
                [&[0, 0], &id[..]].concat()
            }
            _ => {
                let id: &[u8] = match self.tag_type {
                    TagType::Type1 => &[],
                    TagType::Phone => &[0x08, 1, 2, 3], // Phones use a random ID
                    _ => &self.tag_id,
                };
                let select_response = match self.tag_type {
                    TagType::MifareClassic => 0x08,
                    TagType::Type4 | TagType::Phone => 0x20,
                    _ => 0x00,
                };
                [&[0x44, 0x00, id.len() as u8], id, &[1, select_response]].concat()
            }
        };

        let mut response = vec![1, interface, protocol, technology, 0xFF, 1];
        response.push(parameters.len() as u8);
        response.extend(parameters);
        response.extend([technology, 0, 0, 0]);
        self.is_tag_detected = true;
        self.respond(RF_INTF_ACTIVATED_NTF, &response);
    }

    fn get_tag_response(&self, request: &[u8]) -> Option<Vec<u8>> {
        if self.tag_id.is_empty() {
            return None;
        }

        match self.tag_type {
            TagType::Type1 if request.first() == Some(&T1T_READ_ID) => {
                Some([&[0x11, 0x48], &self.tag_id[..], &[STATUS_OK]].concat())
            }
            TagType::Phone if request == APDU_SELECT_PHONE_APP => Some(APDU_OK.to_vec()),
            TagType::Phone if request == APDU_GET_PHONE_ID => {
                let mut response = self.tag_id.clone();
                response.resize(PHONE_ID_LENGTH, 0);
                response.extend(APDU_OK);
                Some(response)
            }
            TagType::Type4 | TagType::Phone => Some(APDU_NOT_FOUND.to_vec()),
            _ => None,
        }
    }
}
