#!/usr/bin/env python3
"""Generate logo.svg, print.png and demo.gif (PIL) reflecting the dark UI."""
from PIL import Image, ImageDraw, ImageFont
import os
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..","assets");os.makedirs(ROOT,exist_ok=True)
ACC="#fbbf24";N=1427;NAME="Astronaut Training Log"
def rgb(h):return tuple(int(h[i:i+2],16) for i in (1,3,5))
A=rgb(ACC)
open(os.path.join(ROOT,"logo.svg"),"w").write(
 f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 120"><rect width="120" height="120" rx="26" fill="#0b1220"/>'
 f'<circle cx="60" cy="52" r="30" fill="none" stroke="{ACC}" stroke-width="7"/><circle cx="60" cy="52" r="9" fill="{ACC}"/>'
 f'<text x="60" y="108" text-anchor="middle" font-family="sans-serif" font-size="17" fill="#eef2f7">ARA {N}</text></svg>\n')
def font(s):
    for p in ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf","/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(p):return ImageFont.truetype(p,s)
    return ImageFont.load_default()
def frame(pct):
    im=Image.new("RGB",(1200,675),(7,11,20));d=ImageDraw.Draw(im,"RGBA")
    d.ellipse([760,-260,1420,340],fill=A+(46,))
    d.rounded_rectangle([60,50,300,92],20,outline=A,width=2);d.text((82,60),f"ARA {N} · 127.0.0.1",font=font(24),fill=A)
    d.text((60,120),NAME,font=font(58),fill=(238,242,247))
    d.text((60,196),"astronaut-style training plan and readiness log",font=font(28),fill=(174,185,201))
    for i in range(3):
        x=60+i*370;d.rounded_rectangle([x,300,x+330,470],24,fill=(255,255,255,16),outline=(255,255,255,40))
        d.ellipse([x+30,330,x+90,390],outline=A,width=6);d.rounded_rectangle([x+30,415,x+30+int(260*pct),435],10,fill=A)
    d.rounded_rectangle([60,540,1140,600],18,fill=(255,255,255,12),outline=(255,255,255,36))
    d.rounded_rectangle([70,558,70+int(1060*pct),582],12,fill=A)
    return im
frame(1.0).save(os.path.join(ROOT,"print.png"))
frames=[frame(p/10) for p in range(2,11)]+[frame(1.0)]*3
frames[0].save(os.path.join(ROOT,"demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
print("assets ok",N)
