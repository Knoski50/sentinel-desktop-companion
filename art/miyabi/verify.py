import bpy as b,numpy as np
s=b.context.scene;o=b.data.objects['Mesh1.0'];r=b.data.objects['Miyabi Rig']
def verts():
 b.context.view_layer.update();m=o.evaluated_get(b.context.evaluated_depsgraph_get()).data
 a=np.empty((len(m.vertices),3),np.float32);m.vertices.foreach_get('co',a.ravel());return a
s.frame_set(1);v=verts();feet=v[:,2]<-.88
for f in [25,64,99,120]:
 s.frame_set(f);delta=np.linalg.norm(verts()-v,axis=1);print(f,delta.max(),delta[feet].max());assert delta[feet].max()<1e-5 and (delta.max()>.001 if f!=120 else delta.max()<1e-5)
s.frame_set(1)
for name in ['Sword','Spirit','Arm.L','Arm.R','Leg.L','Leg.R','Ear.R']:
 p=r.pose.bones[name];p.location.x=.01;delta=np.linalg.norm(verts()-v,axis=1);p.location.x=0;print(name,(delta>.0001).sum(),delta.max());assert delta.max()>.005
