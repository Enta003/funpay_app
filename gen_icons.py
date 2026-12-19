import os
from PIL import Image

def generate_icons():
    source_icon = 'app-icon.png'
    if not os.path.exists(source_icon):
        print("Source icon not found!")
        return

    img = Image.open(source_icon)
    img_512 = img.resize((512, 512), Image.Resampling.LANCZOS)
    img_256 = img.resize((256, 256), Image.Resampling.LANCZOS)
    img_128 = img.resize((128, 128), Image.Resampling.LANCZOS)
    img_32 = img.resize((32, 32), Image.Resampling.LANCZOS)

    icons_dir = 'src-tauri/icons'
    os.makedirs(icons_dir, exist_ok=True)

    # Save PNGs
    img_32.save(os.path.join(icons_dir, '32x32.png'))
    img_128.save(os.path.join(icons_dir, '128x128.png'))
    img_256.save(os.path.join(icons_dir, '128x128@2x.png'))
    img_512.save(os.path.join(icons_dir, 'icon.png'))

    # Save ICO
    ico_sizes = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
    img_ico = [img.resize(size, Image.Resampling.LANCZOS) for size in ico_sizes]
    img_ico[6].save(os.path.join(icons_dir, 'icon.ico'), sizes=ico_sizes)

    print("Icons generated successfully.")

generate_icons()
