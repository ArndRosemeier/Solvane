# Solvane Alpha website

Run `python website/package.py Solvane-Website.zip` from the repository root.
Extract that ZIP into a static web directory. Keep index.html and its sibling
folders together. The site works under a subdirectory with no build step on
the server. Serve .webp as image/webp, .ogg as audio/ogg, .svg as image/svg+xml
and .zip as application/zip. For local preview, use
`python -m http.server 8080 --directory website --bind 127.0.0.1`.

## Windows download

The download is a source launcher. The batch file clones main once and hands
off updates, builds and play to the game's start.bat. It installs no tools.
The site package contains the launcher ZIP only, so the server never needs
to serve raw scripts from the download folder. Rerun the packaging command
after changing either launcher file and commit the regenerated launcher ZIP.

## Art and audio

The opening illustration is original Solvane cover art generated with OpenAI
ImageGen. The other landscapes are world bible illustrations 01, 03, 04, 06
and 07. They depict the setting and planned locations. The separate gallery
uses in-game frames from calibration/regions (Pineward tour59 v4 and Red
Crags road2 haze), night (crown 22h), pockets (Harpy Ledges walk and
Highland Shrine), and wonders (game shrine pass1).

The logo, class sigils, globe texture and orrery theme are from Solvane.
See [asset credits](../assets/README.md) and the font notices in fonts/.
Audio starts only on request. The static page respects reduced motion.
