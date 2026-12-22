import bpy as b,os,sys
s=b.context.scene
os.makedirs('high',exist_ok=True)
for f in map(int,sys.argv[sys.argv.index('--')+1:]):
 s.frame_set(f);s.render.filepath=os.path.abspath(f'high/{f}.png');b.ops.render.render(write_still=True)
