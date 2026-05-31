use std::env;
use std::fs::File;
use std::io::{self, Read};

pub const EI_NIDENT: usize = 16;

pub const EV_NONE: u8 = 0;
pub const EV_CURRENT: u8 = 1;

#[derive(Debug)]
pub enum ElfClass {
    Bits32,
    Bits64,
}

#[derive(Debug)]
pub enum ElfData {
    Lsb,
    Msb,
}

#[derive(Debug)]
pub enum ElfOsAbi {
    SystemV,
    Hpux,
    NetBsd,
    Linux,
    Solaris,
    Aix,
    Irix,
    FreeBsd,
    True64,
    Modesto,
    OpenBsd,
    OpenVms,
    Nsk,
    Unknown(u8),
}

#[derive(Debug)]
pub struct ElfIdent {
    raw: [u8; EI_NIDENT],
    pub class: ElfClass,
    pub data: ElfData,
    pub version: u8,
    pub osabi: ElfOsAbi,
}

impl ElfIdent {
    pub fn new(path: &str) -> io::Result<Self> {
        let mut file = File::open(path)?;

        let mut ident = [0u8; EI_NIDENT];
        file.read_exact(&mut ident)?;

        if &ident[0..4] != b"\x7fELF" {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "not an ELF file",
            ));
        }

        let class = match ident[4] {
            1 => ElfClass::Bits32,
            2 => ElfClass::Bits64,
            value => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("unknown ELF class: {value}"),
                ));
            }
        };

        let data = match ident[5] {
            1 => ElfData::Lsb,
            2 => ElfData::Msb,
            value => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("unknown ELF data encoding: {value}"),
                ));
            }
        };

        let version = ident[6];

        if version != EV_CURRENT {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("unsupported ELF version: {version}"),
            ));
        }

        let osabi = match ident[7] {
            0 => ElfOsAbi::SystemV,
            1 => ElfOsAbi::Hpux,
            2 => ElfOsAbi::NetBsd,
            3 => ElfOsAbi::Linux,
            6 => ElfOsAbi::Solaris,
            7 => ElfOsAbi::Aix,
            8 => ElfOsAbi::Irix,
            9 => ElfOsAbi::FreeBsd,
            10 => ElfOsAbi::True64,
            11 => ElfOsAbi::Modesto,
            12 => ElfOsAbi::OpenBsd,
            13 => ElfOsAbi::OpenVms,
            14 => ElfOsAbi::Nsk,
            value => ElfOsAbi::Unknown(value),
        };

        Ok(Self {
            raw: ident,
            class,
            data,
            version,
            osabi,
        })
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: {} <elf-file>", args[0]);
        std::process::exit(1);
    }

    println!("{:#?}", ElfIdent::new(&args[1])?);
    Ok(())
}
