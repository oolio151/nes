use oolio151_nes::{emulator::Emulator, savestate::{load_file, save_file}};
use std::fs;

#[test]
fn slots_are_independent_and_distinguish_missing_from_corrupt() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let rom = dir.join("test.nes");
    let mut bytes = vec![0; 16 + 16384 + 8192];
    bytes[..6].copy_from_slice(b"NES\x1a\x01\x01");
    fs::write(&rom, bytes).unwrap();
    let mut emu = Emulator::from_file_with_save_dir(rom.to_str().unwrap(), Some(dir)).unwrap();

    for slot in 0..10 {
        assert_eq!(load_file(&mut emu, slot).unwrap(), None);
        emu.cpu.a = slot as u8;
        save_file(&emu, slot).unwrap();
        assert!(dir.join(format!("test.nes.ss{slot}")).is_file());
    }
    for slot in 0..10 {
        assert_eq!(load_file(&mut emu, slot).unwrap(), Some(()));
        assert_eq!(emu.cpu.a, slot as u8);
    }
    fs::write(dir.join("test.nes.ss4"), b"broken").unwrap();
    assert!(load_file(&mut emu, 4).is_err());
}
