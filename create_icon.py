from PIL import Image, ImageDraw

def create_icon():
    size = 1024
    img = Image.new('RGB', (size, size), '#2563EB')
    draw = ImageDraw.Draw(img)

    # Rounded corners (simple white background mask approach)
    mask = Image.new('L', (size, size), 0)
    draw_mask = ImageDraw.Draw(mask)
    draw_mask.rounded_rectangle([0, 0, size, size], radius=256, fill=255)
    
    # Actually just drawing the letter
    # (Simplified for now)
    
    img.save('app-icon.png')

create_icon()
