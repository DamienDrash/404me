import json,sys,pathlib
from PIL import Image, ImageStat, ImageChops
d=pathlib.Path(sys.argv[1]); out=sys.argv[2]; width=int(sys.argv[3]); fps=float(sys.argv[4]); q=int(sys.argv[5])
t=json.loads((d/"times.json").read_text())
ims=[]; durs=[]; last=None; lastt=None
for i,ts in enumerate(t):
    im=Image.open(d/f"f{i:04d}.jpg").convert("RGB")
    if not ims and ImageStat.Stat(im.convert("L")).mean[0] < 25: continue  # black reload frames
    if lastt is not None and ts-lastt < 1/fps: continue
    if width!=im.width: im=im.resize((width, round(im.height*width/im.width)), Image.LANCZOS)
    if last is not None and ImageChops.difference(im,last).getbbox() is None:
        durs[-1]+= (ts-lastt)*1000; lastt=ts; continue
    if ims: durs[-1]=(ts-lastt)*1000
    ims.append(im); durs.append(100); last=im; lastt=ts
durs[-1]=2200; durs[0]=max(durs[0],900)
ims[0].save(out, save_all=True, append_images=ims[1:], duration=[max(20,round(x)) for x in durs], loop=0, quality=q, method=6)
print(len(ims),"frames", round(sum(durs)/1000,1),"s", pathlib.Path(out).stat().st_size//1024,"KB")
