# PivAi 1.2 Turbo (early preview)

Type a few words, get four pixel art sprites. Click one to save it as a PNG.

PivAi's models are small and made from scratch. They run on your own PC, and your prompts never leave it.

## New

- **1.2 Turbo**, a second model that draws 16x16 sprites. Pick it from the dropdown. 1.1 Turbo (64x64) is still there.
- Projects: your drawings are kept, and saved as `.pvai` files in Documents/PivAi.
- Spelling check for small typos.
- An Info button that says what each model is good and bad at.

## Install

For Ubuntu and other Debian-based Linux. Download the `.deb` from Releases, then:

    sudo apt install ./PivAi_1.2.0_amd64.deb

With an NVIDIA card, PivAi offers to download NVIDIA's files (1.7 GB) so it can draw on the card. Without them it draws on the processor, which is slower.

## What to expect

- 1.1 Turbo is good at swords and potions, and bad at dragons.
- 1.2 Turbo is good at apples, potions, swords, trees and frogs. Name colors the American way, like "gray".
- Sometimes a drawing comes out strange. Press Draw again.
- **It can copy the art it learned from**, almost exactly. 1.1 Turbo is known to. Check a sprite before using it in your game.
- Only tested on one PC so far.

## About this code

This is the desktop app only. The models' training code and data are not here, and building the app needs the model files in `model/`, which are not included.

## Where the training art came from

1.2 Turbo learned from [pixel-art-atlas-1.4m](https://huggingface.co/datasets/Angais/pixel-art-atlas-1.4m), a set of **AI-generated** sprites made with Krea 2 Turbo. 1.1 Turbo learned from pixel art that people shared. The full list is in [CREDITS.md](CREDITS.md). Credit required: Free pixel food 16x16 by Alex (AlexKovacsArt), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
