"""Rebuild the Windows icon from the editable SVG. Requires librsvg, cairo and Pillow on Linux."""
from ctypes import CDLL, c_void_p, c_char_p, c_int
from pathlib import Path
from struct import pack
import tempfile
from PIL import Image

def call(lib, name, result, types, *args):
    f = getattr(lib, name)
    f.restype, f.argtypes = result, types
    return f(*args)

p, i, s = c_void_p, c_int, c_char_p
svg, cairo = CDLL("librsvg-2.so.2"), CDLL("libcairo.so.2")
handle = call(svg,"rsvg_handle_new_from_file",p,[s,p],b"assets/Sentinel.svg",None)
assert handle
surface = call(cairo,"cairo_image_surface_create",p,[i,i,i],0,1024,1024)
ctx = call(cairo,"cairo_create",p,[p],surface)
from ctypes import c_double
call(cairo,"cairo_scale",None,[p,c_double,c_double],ctx,4,4)
assert call(svg,"rsvg_handle_render_cairo",i,[p,p],handle,ctx)
with tempfile.TemporaryDirectory() as folder:
    path = Path(folder)/"full.png"
    assert not call(cairo,"cairo_surface_write_to_png",i,[p,s],surface,bytes(path))
    art = Image.open(path).convert("RGBA")
sizes = (16,24,32,48,64,128,256)
directory = pack("<3H",0,1,len(sizes))
data = b""
for n in sizes:
    img = art.resize((n,n),Image.Resampling.LANCZOS)
    if n == 256:
        img.save("assets/Sentinel.png")
    rgba = img.transpose(Image.Transpose.FLIP_TOP_BOTTOM)
    mask = rgba.getchannel("A").point(lambda a: 255 if a==0 else 0,mode="1")
    bits = mask.tobytes()
    stride = n//8
    and_mask = b"".join(bits[j:j+stride].ljust((stride+3)//4*4,b"\0") for j in range(0,len(bits),stride))
    bmp = pack("<IiiHH6I",40,n,n*2,1,32,0,n*n*4,0,0,0,0)+rgba.tobytes("raw","BGRA")+and_mask
    directory += pack("<4B2H2I",n%256,n%256,0,0,1,32,len(bmp),6+16*len(sizes)+len(data))
    data += bmp
Path("assets/Sentinel.ico").write_bytes(directory+data)
