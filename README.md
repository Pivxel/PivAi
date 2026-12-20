# PivAi 1.1 Turbo (early preview)

Type a few words, get four pixel art sprites. Click one to save it as a PNG.

PivAi is a small model made from scratch. It runs on your own PC, and your prompts never leave it.

## Install

For Ubuntu and other Debian-based Linux. Download the `.deb` from Releases, then:

    sudo apt install ./PivAi_1.1.0_amd64.deb

With an NVIDIA card, PivAi offers to download NVIDIA's files (1.7 GB) so it can draw on the card. Without them it draws on the processor, which is slower.

## What to expect

- Good at simple things such as swords and potions.
- Bad at dragons.
- Sometimes draws something strange. Press Draw again.
- **It sometimes copies the art it learned from**, almost exactly. Check a sprite before using it in your game.
- Only tested on one PC so far.

## About this code

This is the desktop app only. The model's training code and data are not here, and building the app needs `model/pivai.onnx` and `model/words.json`, which are not included.

## Credits

PivAi learned from pixel art that other people shared. The full list is in [CREDITS.md](CREDITS.md). Credit required: Free pixel food 16x16 by Alex (AlexKovacsArt), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
