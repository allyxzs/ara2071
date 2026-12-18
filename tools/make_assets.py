#!/usr/bin/env python3
"""Deterministic PIL assets for ARA 2071: logo.svg, print.png, demo.gif."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PAL = (248, 113, 113)
MOTIF = "waves"
TITLE = "Brain Computer Interface Explainer"
SUB = "BCI signals, uses and limits - explained locally"
BIG = "4 modalities"
def font(sz, bold=True):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans%s.ttf" % ("-Bold" if bold else "")
    return ImageFont.truetype(p, sz)
def motif(d, cx, cy, scale, phase):
    if MOTIF == "waves":
        for k in range(4):
            pts = []
            for x in range(-300, 301, 8):
                y = cy + (k-1.5)*34*scale + (44-k*8)*scale*math.sin(x/62.0+phase+k*1.1)*(0.55+0.45*math.sin(x/210.0))
                pts.append((cx+x*scale, y))
            d.line(pts, fill=PAL+(255-k*45,), width=max(2,int((5-k)*scale)))
        for i in range(5):
            x = cx+(-240+i*120)*scale; y = cy-70*scale+(i%3)*46*scale
            r = (7+3*math.sin(phase*2+i))*scale
            d.ellipse([x-r,y-r,x+r,y+r], fill=PAL+(255,))
    elif MOTIF == "hand":
        for i,h in enumerate([150,185,200,175,120]):
            x = cx+(-190+i*82)*scale; top = cy+(90-h)*scale; bot = cy+95*scale
            d.rounded_rectangle([x,top,x+56*scale,bot], radius=26*scale, outline=PAL+(255,), width=max(2,int(3*scale)), fill=PAL+(28,))
            for j in range(3):
                yy = top+(30+j*46)*scale
                if yy < bot-14*scale:
                    r = (9+2.5*math.sin(phase*2+i+j))*scale
                    d.ellipse([x+28*scale-r,yy-r,x+28*scale+r,yy+r], fill=PAL+(255-j*55,))
        d.rounded_rectangle([cx-205*scale,cy+82*scale,cx+205*scale,cy+215*scale], radius=44*scale, outline=PAL+(255,), width=max(2,int(3*scale)), fill=PAL+(22,))
        r=30*scale; d.ellipse([cx-r,cy+148*scale-r,cx+r,cy+148*scale+r], outline=PAL+(255,), width=max(2,int(4*scale)))
        d.ellipse([cx-10*scale,cy+148*scale-10*scale,cx+10*scale,cy+148*scale+10*scale], fill=PAL+(255,))
    else:
        d.rounded_rectangle([cx-42*scale,cy-215*scale,cx+42*scale,cy+215*scale], radius=34*scale, fill=PAL+(26,))
        for i,r0 in enumerate([185,146,108,70]):
            r=r0*scale; box=[cx-r,cy-r,cx+r,cy+r]
            start=(phase*40+i*70)%360
            d.arc(box, start, start+245, fill=PAL+(110+i*45,), width=max(3,int((12-i*2)*scale)))
            a=math.radians(start+245)
            x,y=cx+r*math.cos(a),cy+r*math.sin(a); rr=10*scale
            d.ellipse([x-rr,y-rr,x+rr,y+rr], fill=PAL+(255,))
        d.ellipse([cx-24*scale,cy-24*scale,cx+24*scale,cy+24*scale], fill=PAL+(255,))
def frame(w,h,phase):
    img = Image.new("RGB",(w,h),(10,12,18)); d=ImageDraw.Draw(img,"RGBA")
    for i in range(26):
        r=420-i*15
        d.ellipse([-r//2,-r//2,r//2,r//2], fill=PAL+(7,))
    d.rounded_rectangle([36,32,196,76], radius=22, fill=PAL+(255,))
    d.text((58,43),"ARA 2071",font=font(24),fill=(16,19,28))
    d.text((36,96),TITLE,font=font(40),fill=(238,241,246))
    d.text((38,150),SUB,font=font(21,False),fill=(170,179,197))
    d.rounded_rectangle([36,205,w-36,h-110], radius=28, outline=(255,255,255,42), width=2, fill=(255,255,255,12))
    motif(d,w//2,(205+h-110)//2, min(w,h)/760.0, phase)
    d.text((36,h-82),BIG,font=font(46),fill=PAL+(255,))
    d.text((56+d.textlength(BIG,font=font(46)),h-62),"EN - PT - ES  |  127.0.0.1:20710  |  local only",font=font(20,False),fill=(170,179,197))
    return img
os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
frame(1200,675,0.7).save(os.path.join(ROOT,"assets","print.png"))
frames=[frame(720,405,i*0.55) for i in range(14)]
frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
logo = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 120"><rect width="120" height="120" rx="26" fill="#0a0c12"/><polyline points="8,60 30,60 42,30 56,88 68,46 78,60 112,60" fill="none" stroke="#f87171" stroke-width="7" stroke-linecap="round" stroke-linejoin="round"/></svg>\n'
open(os.path.join(ROOT,"assets","logo.svg"),"w").write(logo)
print("assets ok")
