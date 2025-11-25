Icon Generation for Kepler

BASE ICON: icon.svg
- This is the source vector icon that all other formats are generated from
- Edit icon.svg to modify the app icon
- The icon features:
  * Forest green letter "K" on a light green background
  * Kepler-themed elements: orbital paths, stars, planets
  * Fills the entire 256x256 viewBox

GENERATION:
- Run: python3 create_icons.py
- Or icons are automatically generated before each build
- Requires: Pillow and cairosvg (pip3 install --user Pillow cairosvg)

GENERATED FILES:
- PNG files: 32x32.png, 128x128.png, 256x256.png, etc.
- icon.ico: Windows icon format
- icon.icns: macOS icon format (on macOS)

MODIFYING THE ICON:
1. Edit icon.svg with any SVG editor (Inkscape, Illustrator, etc.)
2. Save the changes
3. Icons will be regenerated automatically on the next build
4. Or manually run: python3 create_icons.py
