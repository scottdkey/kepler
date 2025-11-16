#!/usr/bin/env python3
try:
    from PIL import Image
    sizes = [(32, 32), (128, 128), (256, 256)]
    for w, h in sizes:
        img = Image.new('RGBA', (w, h), (100, 150, 200, 255))
        img.save(f'{w}x{h}.png')
        if w == 128:
            img.save('128x128@2x.png')
    print("Icons created successfully")
except ImportError:
    print("PIL not available")
