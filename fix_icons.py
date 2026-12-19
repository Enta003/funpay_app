from PIL import Image
import os

def fix_icons():
    source_icon = 'app-icon.png'
    img = Image.open(source_icon).convert("RGBA")
    
    icons_dir = 'src-tauri/icons'
    sizes = {
        '32x32.png': (32, 32),
        '128x128.png': (128, 128),
        '128x128@2x.png': (256, 256),
        'icon.png': (512, 512)
    }

    # Save PNGs in RGBA
    for filename, size in sizes.items():
        resized = img.resize(size, Image.Resampling.LANCZOS)
        path = os.path.join(icons_dir, filename)
        resized.save(path, format="PNG")
        
        # Verify
        check = Image.open(path)
        if check.mode != "RGBA":
            print(f"Error: {filename} is {check.mode}, not RGBA")
        else:
            print(f"Verified: {filename} is RGBA")

    # Save ICO
    ico_sizes = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
    img_ico = [img.resize(size, Image.Resampling.LANCZOS) for size in ico_sizes]
    img_ico[6].save(os.path.join(icons_dir, 'icon.ico'), sizes=ico_sizes)
    print("ICO generated.")

fix_icons()
