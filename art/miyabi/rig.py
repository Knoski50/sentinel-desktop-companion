import bpy as b,numpy as np,os,math,bmesh
s=b.context.scene;o=b.data.objects['Mesh1.0'];m=o.data
s.render.resolution_x=s.render.resolution_y=768;s.render.fps=24
s.cycles.samples=4;s.render.use_persistent_data=True;s.cycles.filter_width=1.25
s.render.image_settings.color_mode='RGBA';s.render.film_transparent=True
images=[b.data.images.load('/tmp/eye%d.png'%i) for i in range(3)]
for im in images:im.pack()
for mat in m.materials:
 n=mat.node_tree.nodes;link=mat.node_tree.links.new
 n['Mix Shader'].inputs[0].default_value=.065
 n['Emission'].inputs[1].default_value=.91
 ramp=n['Color Ramp'].color_ramp
 ramp.elements[0].color=(.44,.46,.61,1);ramp.elements[1].position=.54
 tex=n['Image Texture'];tex.image=images[0]
 if mat==m.materials[0]:
  for i in (1,2):
   t=n.new('ShaderNodeTexImage');t.image=images[i];t.location=(-1300,900+i*350)
   mix=n.new('ShaderNodeMixRGB');mix.location=(-600+i*185,680)
   link(tex.outputs[0],mix.inputs[1]);link(t.outputs[0],mix.inputs[2])
   for f,w in [(48,0),(49,1 if i==1 else 0),(50,1),(51,1),(52,1 if i==1 else 0),(53,0)]:
    mix.inputs[0].default_value=w;mix.inputs[0].keyframe_insert('default_value',frame=f)
   tex=mix
  link(tex.outputs[0],n['Mix (Legacy)'].inputs[1])
v=np.empty((len(m.vertices),3),np.float32);m.vertices.foreach_get('co',v.ravel())
x,d,y=v.T*768/2.12;x=x+384;y=384-y
bm=bmesh.new();bm.from_mesh(m);bm.verts.ensure_lookup_table()
q=[bm.verts[int(d.argmin())]];q[0].tag=True
for u in q:
 for e in u.link_edges:
  w=e.other_vert(u)
  if not w.tag:w.tag=True;q.append(w)
assert len(q)==40194
sp=np.zeros(len(v),bool);sp[[u.index for u in q]]=True;del q;bm.free()
arm=b.data.armatures.new('Controls');r=b.data.objects.new('Miyabi Rig',arm);s.collection.objects.link(r);r.show_in_front=True;arm.display_type='STICK'
b.context.view_layer.objects.active=r;b.ops.object.mode_set(mode='EDIT')
def bone(name,X,Y,parent=None,D=0):
 a=arm.edit_bones.new(name);a.head=((X-384)*2.12/768,D*2.12/768,(384-Y)*2.12/768);a.tail=a.head.copy();a.tail.z+=.15
 if parent:a.parent=arm.edit_bones[parent]
bone('Root',327,729);bone('Chest',327,556,'Root');bone('Head',327,428,'Chest')
for side,X in [('L',394),('R',260)]:
 bone('Ear.'+side,X,183,'Head');bone('Arm.'+side,X,460,'Chest');bone('Leg.'+side,327+(X-327)*.54,643,'Root')
bone('Spirit',555,350,'Root',-120);bone('Sword',374,541,'Chest',-120)
b.ops.object.mode_set(mode='OBJECT')
def smooth(t):
 t=np.clip(t,0,1);return t*t*(3-2*t)
left=x>327
head=np.maximum(smooth((458-y)/41),smooth((d-5)/65)*smooth((625-y)/210))
ear=smooth((196-y)/59)*smooth((abs(x-327)-25)/40)
sword=smooth((23-abs(y-541-(x-374)*.29))/11)*smooth((-d-65)/33)*smooth((x-260)/19)
chest=smooth((584-y)/58)
legs=smooth((y-626)/41)
arms=smooth((abs(x-327)-38)/40)*smooth((y-438)/32)*smooth((570-y)/50)*smooth((-d-15)/40)
weights={'Spirit':sp.astype(float),'Head':head*(1-ear),'Sword':sword,'Chest':chest*(1-head)*(1-arms),'Root':(1-chest)*(1-legs)*(1-head)}
for side,mask in [('L',left),('R',~left)]:
 weights['Ear.'+side]=ear*mask;weights['Arm.'+side]=arms*mask*(1-head)*chest;weights['Leg.'+side]=legs*mask
for name,w in weights.items():
 if name!='Spirit':w*=~sp;w[:]=w if name=='Sword' else w*(1-weights['Sword'])
 g=o.vertex_groups.new(name=name);bins=np.rint(w*128).astype(int)
 for k in np.unique(bins):
  if k:g.add(np.where(bins==k)[0].tolist(),k/128,'REPLACE')
mod=o.modifiers.new('Skin','ARMATURE');mod.object=r
for name,keys in {'Chest':[(1,1),(25,1.023),(48,1)],'Ear.L':[(60,0),(64,-10),(68,4),(72,-3),(77,0)],'Head':[(84,0),(99,6),(105,6),(120,0)]}.items():
 p=r.pose.bones[name];p.rotation_mode='XYZ'
 for f,val in keys:
  if name=='Chest':p.scale.y=val;p.keyframe_insert('scale',frame=f)
  else:p.rotation_euler.z=math.radians(val);p.keyframe_insert('rotation_euler',frame=f)
s.frame_end=120;s.frame_set(1)
for name,f in [('Breath',1),('Blink',49),('Twitch',60),('Tilt',84)]:s.timeline_markers.new(name,frame=f)
b.ops.wm.save_as_mainfile(filepath=os.path.abspath('Rig.blend'),compress=True)
