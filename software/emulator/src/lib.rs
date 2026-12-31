mod pn7150;

use pn7150::{Pn7150, TagType};
use std::cell::RefCell;
use std::slice;
use virtual_bricklet::esp_part::prelude::*;
use virtual_bricklet::Hardware;

extern "C" {
    fn sim_get_mode() -> u8;
    fn sim_is_led_on() -> bool;
}

thread_local! {
    static PN7150: RefCell<Pn7150> = RefCell::default();
}

// Replacement of xmc_port.c

#[no_mangle]
extern "C" fn tml_Connect() {
    PN7150.with_borrow_mut(|pn7150| pn7150.reset());
}

#[no_mangle]
extern "C" fn tml_Disconnect() {
    PN7150.with_borrow_mut(|pn7150| pn7150.reset());
}

#[no_mangle]
unsafe extern "C" fn tml_Send(buffer: *const u8, length: u16, bytes_sent: *mut u16) {
    let message = slice::from_raw_parts(buffer, length as usize);
    PN7150.with_borrow_mut(|pn7150| pn7150.send(message));
    *bytes_sent = length;
}

#[no_mangle]
unsafe extern "C" fn tml_Receive(buffer: *mut u8, length: u16, bytes: *mut u16, _timeout: u16) {
    let buffer = slice::from_raw_parts_mut(buffer, length as usize);
    buffer.fill(0);

    let response = PN7150
        .with_borrow_mut(|pn7150| pn7150.receive())
        .filter(|response| response.len() <= buffer.len())
        .unwrap_or_default();

    buffer[..response.len()].copy_from_slice(&response);
    *bytes = response.len() as u16;
}

#[derive(Default)]
struct Nfc;

impl Hardware for Nfc {
    const NAME: &'static str = "nfc";
    const UID: u32 = 157_042; // NFC

    fn input(&mut self, input: &str) {
        let Some((tag_type, id)) = input.strip_prefix("tag=").and_then(parse_tag) else {
            return;
        };

        PN7150.with_borrow_mut(|pn7150| {
            pn7150.tag_type = tag_type;
            pn7150.tag_id = id;
            pn7150.is_tag_detected = false;
        });
    }

    fn state(&self, state: State) -> State {
        let tag = PN7150.with_borrow(|pn7150| {
            if pn7150.tag_id.is_empty() {
                return "none".to_string();
            }

            let id: String = pn7150.tag_id.iter().map(|x| format!("{x:02X}")).collect();
            format!("{}:{id}", pn7150.tag_type as u8)
        });

        state
            .set("tag", tag)
            .set(
                "tag-detected",
                PN7150.with_borrow(|pn7150| pn7150.is_tag_detected) as u8,
            )
            .set("mode", unsafe { sim_get_mode() })
            .set("led", unsafe { sim_is_led_on() } as u8)
    }
}

/// "none" or type and ID, for example "2:04112233445566"
fn parse_tag(tag: &str) -> Option<(TagType, Vec<u8>)> {
    if tag == "none" {
        return Some(Default::default());
    }

    let (tag_type, id) = tag.split_once(':')?;
    let tag_type = TagType::from_number(tag_type.parse().ok()?)?;

    if !id.is_ascii() || id.len() % 2 != 0 {
        return None;
    }

    let id: Vec<u8> = (0..id.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&id[i..i + 2], 16).ok())
        .collect::<Option<_>>()?;

    tag_type
        .is_id_length_valid(id.len())
        .then_some((tag_type, id))
}

virtual_bricklet::export_bricklet!(Nfc);
