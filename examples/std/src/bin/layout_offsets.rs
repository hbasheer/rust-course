use std::mem::{offset_of, size_of};

#[allow(dead_code)]
#[repr(C)]
struct Header {
    version: u8,
    flags: u16,
    length: u32,
    id: u64,
}

#[allow(dead_code)]
#[repr(u8)]
enum Status {
    Active = 1,
    Banned = 9,
}

#[allow(dead_code)]
#[repr(transparent)]
struct UserId(u64); // guaranteed the same layout as u64

fn main() {
    println!("version at {}", offset_of!(Header, version));
    println!("flags at {} (1 byte of padding before it)", offset_of!(Header, flags));
    println!("length at {}", offset_of!(Header, length));
    println!("id at {}", offset_of!(Header, id));
    println!("Header size {}", size_of::<Header>());
    println!("Status as a byte: {}, size {}", Status::Banned as u8, size_of::<Status>());
    println!("UserId size {}", size_of::<UserId>());

    let value: u32 = 0x0A0B0C0D;
    println!("little-endian bytes: {:02x?}", value.to_le_bytes());
    println!("big-endian bytes: {:02x?}", value.to_be_bytes());
}
