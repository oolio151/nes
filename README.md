# oolio151-nes
An emulator of the Nintendo Entertainment System, built in Rust.

## How to Play

At the ROM path prompt, enter a file directly or a directory to browse its `.nes` files. Use Up/Down arrows and Enter to select a ROM, or Esc to return to the path prompt. The list is alphabetical and includes `.NES` files; subdirectories are not searched.

Emulator is still pretty new, so loading games is done via terminal, simply enter the file path relative to the executable.<br>

**CONTROLS**
These will be customizable later.
- Z - A
- X - B
- A - Select
- S - Start
- F1–F10 - Save to slots 0–9 (F5 saves to `.ss4`)
- Shift + F1–F10 - Load the corresponding slot

## Development
This emulator is meant to emulate an NTSC-region NES. Check the latest release to see what mappers are supported.

## Saves
On first launch the emulator creates `config.ini` beside the executable using the bundled default.

```ini
save_location=./saves/
```

Edit this file and restart to change where battery saves (`.sav`) and save states (`.ss0` through `.ss9`) are read and written. Relative paths start at the executable directory. The emulator creates missing folders. To keep existing saves, move `.sav` files from beside your ROMs and `.ss0` files from the old `savestates/` folder into the configured folder. ROMs with identical filenames share save files.

## Other info
cpu tests are from [SingleStepTests/65x02](https://github.com/SingleStepTests/65x02)<br>
passed 80/141 tests from [100thCoin/AccuracyCoin](https://github.com/100thCoin/AccuracyCoin) (better than many official Nintendo emulators btw!)