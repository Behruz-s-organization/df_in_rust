use humansize::{format_size, DECIMAL};
use sysinfo::{System, Disks};

fn main() {
    let mut system = System::new_all();
    let mut disks = Disks::new();
    system.refresh_all();

    println!("total memory: {}", format_size(system.total_memory(), DECIMAL));
    println!("used memory : {}", format_size(system.used_memory(), DECIMAL));
    println!("total swap  : {}", format_size(system.total_swap(), DECIMAL));
    println!("used swap   : {}", format_size(system.used_swap(), DECIMAL));

    disks.refresh(false);
    for disk in disks.iter() {
        // let usage = disk.usage();
        println!("{:?}", disk.name());
    }
}
