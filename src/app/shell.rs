include!("shell.rs_part1.rsinc");
include!("shell.rs_part2.rsinc");
include!("shell.rs_part3.rsinc");

fn logo_rgba(px: u32) -> Vec<u8> {
    crate::platform::identity::icon_rgba(px)
}
