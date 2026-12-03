//! [`LifterConfig::moved_range`]: guest memory the host keeps at another address.

use microlift::arch::x86_64::X86_64;
use microlift::core::{LifterConfig, MovedRange};
use microlift::testkit::prelude::*;

/// Never mapped by the test: an access that is not moved faults.
const GUEST: u64 = 0x5555_0000_0000;

fn mov_imm64(opcode: u8, imm: u64) -> Vec<u8> {
    let mut bytes = vec![0x48, opcode];
    bytes.extend_from_slice(&imm.to_le_bytes());
    bytes
}

fn moved_to(host: &mut [u64]) -> impl FnOnce(&mut LifterConfig) {
    let range = MovedRange {
        guest: GUEST,
        len: size_of_val(host) as u64,
        host: host.as_mut_ptr() as u64,
    };
    move |c| c.moved_range = Some(range)
}

#[test]
fn a_load_in_the_range_reads_the_host_copy() {
    let mut host = [0u64, 0x1234_5678];
    let mut code = mov_imm64(0xB8, GUEST + 8); // mov rax, GUEST + 8
    code.extend_from_slice(&[0x48, 0x8B, 0x00]); // mov rax, [rax]
    code.push(0xC3);

    let result = LiftTest::new(&code)
        .with_config(moved_to(&mut host))
        .no_unicorn()
        .run();

    assert_eq!(result.ctx.rax, 0x1234_5678);
}

#[test]
fn a_store_in_the_range_writes_the_host_copy() {
    let mut host = [0u64; 2];
    let mut code = mov_imm64(0xB9, GUEST); // mov rcx, GUEST
    code.extend_from_slice(&[0x48, 0x89, 0x51, 0x08]); // mov [rcx + 8], rdx
    code.push(0xC3);

    LiftTest::new(&code)
        .with_config(moved_to(&mut host))
        .reg(|ctx| ctx.rdx = 0xABCD)
        .no_unicorn()
        .run();

    assert_eq!(host, [0, 0xABCD]);
}

#[test]
fn lea_still_computes_the_guest_address() {
    let mut host = [0u64; 2];
    let mut code = mov_imm64(0xB9, GUEST); // mov rcx, GUEST
    code.extend_from_slice(&[0x48, 0x8D, 0x59, 0x08]); // lea rbx, [rcx + 8]
    code.push(0xC3);

    let result = LiftTest::new(&code)
        .with_config(moved_to(&mut host))
        .no_unicorn()
        .run();

    assert_eq!(result.ctx.rbx, GUEST + 8);
}
