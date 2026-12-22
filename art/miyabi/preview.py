import bpy as b,math,os,sys
from mathutils import Vector
b.ops.wm.read_factory_settings(use_empty=True)
b.ops.import_scene.gltf(filepath=os.path.abspath('source/model.glb'))
o=b.data.objects['Mesh1.0'];m=o.data
s=b.context.scene;s.render.engine='CYCLES';s.cycles.samples=12;s.cycles.use_denoising=False;s.render.film_transparent=True;s.render.resolution_percentage=100;s.render.resolution_x=s.render.resolution_y=384;s.render.fps=24
s.world=b.data.worlds.new('Fill');s.world.color=(.55,)*3
b.ops.object.camera_add(location=(0,-5,0),rotation=(math.pi/2,0,0));cam=s.camera=b.context.object;cam.data.type='ORTHO';cam.data.ortho_scale=2.12
for pos,power in [((-3,-4,5),550),((2,-3,1),130)]:
 b.ops.object.light_add(type='AREA',location=pos);a=b.context.object;a.data.energy=power;a.data.size=3;a.rotation_euler=(-Vector(pos)).to_track_quat('-Z','Y').to_euler()
import numpy as np
s.view_settings.view_transform='Standard'
s.render.image_settings.color_mode='RGBA'
s.cycles.max_bounces=1
v=np.empty((len(m.vertices),3),np.float32);m.vertices.foreach_get('co',v.ravel())
loop=np.empty(len(m.loops),np.int32);m.loops.foreach_get('vertex_index',loop)
uv=m.uv_layers.new(name='Front')
uv.data.foreach_set('uv',np.ascontiguousarray(.5+v[loop][:,[0,2]]/2.12).ravel())
p=v[loop].reshape(-1,3,3).mean(1);x=384+p[:,0]*768/2.12;y=384-p[:,2]*768/2.12;d=p[:,1]*768/2.12
idx=((d>0)&(y>420)&(y<653)&((x<248)|(x>407)) | ((d>-35)&(y<420)&(x<480))).astype(np.int32)
img=b.data.images.load('/tmp/palette.png');img.pack()
for name in ['Miyabi • front palette','Navy • rear locks']:
 mat=b.data.materials.new(name);m.materials.append(mat);mat.use_nodes=True
 nodes=mat.node_tree.nodes;link=mat.node_tree.links.new;nodes.clear()
 def node(t,x,y):
  n=nodes.new(t);n.location=x,y;return n
 tex=node('ShaderNodeTexImage',-850,400);tex.image=img
 geo=node('ShaderNodeNewGeometry',-850,0)
 dot=node('ShaderNodeVectorMath',-600,0);dot.operation='DOT_PRODUCT';dot.inputs[1].default_value=(-.32,-.74,.58);link(geo.outputs['Normal'],dot.inputs[0])
 ramp=node('ShaderNodeValToRGB',-400,0);ramp.color_ramp.interpolation='EASE'
 for el,t,c in [(ramp.color_ramp.elements[0],0,(.53,.54,.65,1)),(ramp.color_ramp.elements[1],.45,(1,1,1,1))]:el.position=t;el.color=c
 link(dot.outputs['Value'],ramp.inputs[0])
 mix=node('ShaderNodeMixRGB',-100,300);mix.blend_type='MULTIPLY';mix.inputs[0].default_value=1;link(ramp.outputs[0],mix.inputs[2])
 if len(m.materials)==1:link(tex.outputs[0],mix.inputs[1])
 else:mix.inputs[1].default_value=(.009,.015,.044,1)
 emit=node('ShaderNodeEmission',120,300);link(mix.outputs[0],emit.inputs[0]);emit.inputs[1].default_value=.74
 diff=node('ShaderNodeBsdfDiffuse',120,100);link(mix.outputs[0],diff.inputs[0]);diff.inputs[1].default_value=.7
 add=node('ShaderNodeMixShader',350,200);add.inputs[0].default_value=.23;link(emit.outputs[0],add.inputs[1]);link(diff.outputs[0],add.inputs[2])
 out=node('ShaderNodeOutputMaterial',570,200);link(add.outputs[0],out.inputs[0])
m.polygons.foreach_set('material_index',idx)
m.polygons.foreach_set('use_smooth',np.ones(len(idx),bool))
s.render.filepath='//preview.png'
b.ops.wm.save_as_mainfile(filepath=os.path.abspath('Miyabi.blend'),compress=True)
b.ops.render.render(write_still=True)
