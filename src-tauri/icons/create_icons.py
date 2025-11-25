#!/usr/bin/env python3
"""
Generate all icon formats from a base SVG icon.
This script should be run before every build to ensure icons are up to date.
"""
import os
import sys

try:
    from PIL import Image
    try:
        import cairosvg
        HAS_CAIROSVG = True
    except ImportError:
        HAS_CAIROSVG = False
        # Fallback: try svglib + reportlab
        try:
            from svglib.svglib import svg2rlg
            from reportlab.graphics import renderPM
            HAS_SVGLIB = True
        except ImportError:
            HAS_SVGLIB = False
    
    SVG_ICON = 'icon.svg'
    
    if not os.path.exists(SVG_ICON):
        print(f"⚠ {SVG_ICON} not found. Creating a default SVG icon...")
        # Create a simple default SVG if it doesn't exist
        default_svg = '''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256">
  <circle cx="128" cy="128" r="120" fill="#6496C8"/>
  <text x="128" y="160" font-family="Arial" font-size="100" font-weight="bold" fill="#FFFFFF" text-anchor="middle">K</text>
</svg>'''
        with open(SVG_ICON, 'w') as f:
            f.write(default_svg)
        print(f"✓ Created default {SVG_ICON}")
    
    print(f"Generating icons from {SVG_ICON}...")
    
    # Generate PNG icons at various sizes
    sizes = [
        (32, 32, '32x32.png'),
        (128, 128, '128x128.png'),
        (256, 256, '256x256.png'),
        (256, 256, '128x128@2x.png'),  # 2x version for retina displays
        (512, 512, '256x256@2x.png'),  # 2x version for retina displays
    ]
    
    def convert_svg_to_png(svg_path, output_path, width, height):
        """Convert SVG to PNG using available library"""
        if HAS_CAIROSVG:
            # Use cairosvg (preferred)
            png_data = cairosvg.svg2png(url=svg_path, output_width=width, output_height=height)
            with open(output_path, 'wb') as f:
                f.write(png_data)
        elif HAS_SVGLIB:
            # Use svglib + reportlab (fallback)
            drawing = svg2rlg(svg_path)
            if drawing:
                drawing.width = width
                drawing.height = height
                drawing.scale(width / drawing.width, height / drawing.height)
                renderPM.drawToFile(drawing, output_path, fmt='PNG')
            else:
                raise Exception("Failed to parse SVG")
        else:
            raise Exception("No SVG conversion library available")
    
    for width, height, filename in sizes:
        try:
            convert_svg_to_png(SVG_ICON, filename, width, height)
            print(f"  ✓ Generated {filename} ({width}x{height})")
        except Exception as e:
            print(f"  ⚠ Failed to generate {filename}: {e}")
            # If we can't generate from SVG, try to use existing PNGs or create placeholder
            if filename == '256x256.png' and os.path.exists('256x256.png'):
                # Use existing PNG as fallback
                print(f"  → Using existing {filename}")
            else:
                raise
    
    # Generate icon.ico (Windows) with multiple sizes
    if os.path.exists('256x256.png'):
        img = Image.open('256x256.png')
        # Create ICO with multiple sizes embedded
        img.save('icon.ico', format='ICO', sizes=[(16,16), (32,32), (48,48), (64,64), (128,128), (256,256)])
        print("  ✓ Generated icon.ico (Windows)")
    else:
        print("  ⚠ Could not generate icon.ico - 256x256.png missing")
    
    # Generate icon.icns (macOS) if on macOS
    if sys.platform == 'darwin':
        try:
            import subprocess
            # Create temporary .iconset directory
            iconset_dir = 'icon.iconset'
            os.makedirs(iconset_dir, exist_ok=True)
            
            # Generate all required sizes for macOS
            icns_sizes = [
                (16, 'icon_16x16.png'),
                (32, 'icon_16x16@2x.png'),
                (32, 'icon_32x32.png'),
                (64, 'icon_32x32@2x.png'),
                (128, 'icon_128x128.png'),
                (256, 'icon_128x128@2x.png'),
                (256, 'icon_256x256.png'),
                (512, 'icon_256x256@2x.png'),
                (512, 'icon_512x512.png'),
                (1024, 'icon_512x512@2x.png'),
            ]
            
            for size, filename in icns_sizes:
                output_path = os.path.join(iconset_dir, filename)
                convert_svg_to_png(SVG_ICON, output_path, size, size)
            
            # Convert iconset to icns using iconutil
            subprocess.run(['iconutil', '-c', 'icns', iconset_dir, '-o', 'icon.icns'], check=True)
            
            # Clean up iconset directory
            import shutil
            shutil.rmtree(iconset_dir)
            print("  ✓ Generated icon.icns (macOS)")
        except Exception as e:
            print(f"  ⚠ Could not generate icon.icns: {e}")
    
    print("✓ All icons generated successfully")
    
except ImportError as e:
    missing = []
    try:
        import PIL
except ImportError:
        missing.append("Pillow")
    
    if not HAS_CAIROSVG and not HAS_SVGLIB:
        missing.append("cairosvg (or svglib+reportlab)")
        print(f"⚠ Missing SVG conversion library")
        print(f"  Option 1 (recommended): Install cairo system library and cairosvg")
        print(f"    brew install cairo")
        print(f"    pip3 install --user cairosvg")
        print(f"  Option 2: Use svglib alternative")
        print(f"    pip3 install --user svglib reportlab")
    
    if missing:
        print(f"⚠ Missing required packages: {', '.join(missing)}")
        print(f"  Install with: pip3 install --user {' '.join(missing)}")
    else:
        print(f"⚠ Import error: {e}")
    sys.exit(1)
except OSError as e:
    if "cairo" in str(e).lower() or "libcairo" in str(e).lower():
        print(f"❌ Cairo library not found. This is a system library issue.")
        print(f"  Cairo is installed via Homebrew, but Python can't find it.")
        print(f"  Try:")
        print(f"    1. Ensure Cairo is installed: brew install cairo")
        print(f"    2. Set library path: export DYLD_LIBRARY_PATH=$(brew --prefix cairo)/lib:$DYLD_LIBRARY_PATH")
        print(f"    3. Or reinstall cairosvg: pip3 install --user --force-reinstall cairosvg")
        print(f"")
        print(f"  Alternatively, use existing PNG icons if available.")
    else:
        print(f"❌ System error: {e}")
    sys.exit(1)
except Exception as e:
    print(f"❌ Error generating icons: {e}")
    import traceback
    traceback.print_exc()
    sys.exit(1)
