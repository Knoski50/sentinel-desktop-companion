"""Export the requested tests from Cycles frames. No runtime dependency."""
from pathlib import Path
import json,sys
import numpy as np
from PIL import Image
from scipy.ndimage import label
cfg=json.loads(Path('tests.json').read_text())
spirit=cfg['show_spirit']
if '--solo' in sys.argv:spirit=False
out=Path('with-spirit' if spirit else 'solo')
out.mkdir(exist_ok=True)
fps=cfg['fps'];size=cfg['size']
# Both endpoints at rest. Mirror the rendered rise to close the cycle.
breath=list(range(1,26))+list(range(24,1,-1))
tilt=list(range(85,100))
seq={'breathing':breath,'blinking':[1]*10+[49,50,50,49]+[1]*10,
'ear-twitch':[1]*4+list(range(61,77))+[1]*4,
'head-tilt':[1]*5+tilt+[99]*7+tilt[::-1]+[1]*6}
cache={}
for f in sorted(set(sum(seq.values(),[]))):
 im=Image.open(f'high/{f}.png')
 assert im.mode=='RGBA' and im.size==(768,768)
 a=np.array(im)
 ids,n=label(a[:,:,3]>0)
 sid=ids[350,517]
 assert sid and 13000<(ids==sid).sum()<16000
 if not spirit:a[ids==sid]=0
 im=Image.fromarray(a).convert('RGBa').resize((size,size),Image.Resampling.LANCZOS).convert('RGBA')
 x,y,r,b=im.getbbox()
 assert min(x,y,size-r,size-b)>0
 assert b==365 or abs(b-365)<=3
 cache[f]=im
 im.save(out/f'{f}.png')
def clip(name,frames):
 images=[cache[i] for i in frames]
 durations=[round((i+1)*1000/fps)-round(i*1000/fps) for i in range(len(images))]
 dest=out/(name+'.apng')
 images[0].save(dest,format='PNG',save_all=True,append_images=images[1:],loop=0,duration=durations,disposal=0,blend=0)
 with Image.open(dest) as animation:
  ms=0
  for i in range(animation.n_frames):
   animation.seek(i);ms+=animation.info['duration']
  assert abs(ms-sum(durations))<1
 print(name,ms)
for name,frames in seq.items():clip(name,frames)
clip('review',sum(seq.values(),[]))
(out/'timing.json').write_text(json.dumps(dict(fps=fps,frames=seq),indent=2))
