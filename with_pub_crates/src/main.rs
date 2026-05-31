use std::env;
use goblin::elf::Elf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: {} <elf-file>", args[0]);
        std::process::exit(1);
    }

    let buf = std::fs::read(&args[1])?;
    let elf = Elf::parse(&buf)?;

    println!("is_64 = {}", elf.is_64);
    println!("entry: {:#x}", elf.entry);

    Ok(())
}
