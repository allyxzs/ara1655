
#!/usr/bin/env python3
"""Generate print.png + demo.gif with PIL (dark premium UI, accent #38bdf8)."""
import os
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..","assets")
ACC="#38bdf8"; BG=(7,9,15); CARD=(18,22,34); TXT=(244,246,251); MUT=(174,184,203)
def font(s):
    for p in ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf","/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(p): return ImageFont.truetype(p,s)
    return ImageFont.load_default()
def frame(t=1.0):
    im=Image.new("RGB",(1200,760),BG); d=ImageDraw.Draw(im)
    d.ellipse([-220,-260,520,300],fill=(28,26,20))
    d.rounded_rectangle([48,40,1152,720],36,fill=CARD,outline=(52,60,82),width=2)
    d.text((84,74),"ARA 1655",font=font(30),fill=ACC)
    d.text((84,118),"Enzyme Kinetics Lab",font=font(46),fill=TXT)
    d.text((84,182),"See Michaelis–Menten saturation happen.",font=font(24),fill=MUT)
    for i,lab in enumerate(["EN","PT","ES"]):
        x=880+i*82; d.rounded_rectangle([x,70,x+70,112],21,fill=ACC if i==0 else (32,38,56))
        d.text((x+18,80),lab,font=font(20),fill=(16,19,28) if i==0 else TXT)
    vals=[0.35,0.55,0.9,0.45,0.25,0.7]
    for i,v in enumerate(vals):
        x=110+i*150; h=int(320*v*t); d.rounded_rectangle([x,640-h,x+92,640],18,fill=ACC)
        d.text((x+8,652),str(i+1),font=font(22),fill=MUT)
    d.text((84,690),"127.0.0.1:16550 · local & private · EN/PT/ES",font=font(22),fill=MUT)
    return im
os.makedirs(ROOT,exist_ok=True)
frame(1.0).save(os.path.join(ROOT,"print.png"))
frames=[frame(0.25+0.75*i/11) for i in range(12)]
frames[0].save(os.path.join(ROOT,"demo.gif"),save_all=True,append_images=frames[1:],duration=120,loop=0)
print("assets ok")
