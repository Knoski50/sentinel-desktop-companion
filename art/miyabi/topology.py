import bpy,numpy as np,bmesh,json
o=bpy.data.objects['Mesh1.0'];m=o.data
v=np.empty((len(m.vertices),3),np.float32);m.vertices.foreach_get('co',v.ravel());v=v@np.array(o.matrix_world)[:3,:3].T+np.array(o.matrix_world)[:3,3]
np.save('/tmp/v',v);print(v.min(0),v.max(0),len(m.uv_layers),len(m.color_attributes),o.matrix_world)
bm=bmesh.new();bm.from_mesh(m)
counts=[]
for u in bm.verts:
 if u.tag:continue
 u.tag=True;q=[u]
 for x in q:
  for e in x.link_edges:
   w=e.other_vert(x)
   if not w.tag:w.tag=True;q.append(w)
 if len(q)>300:
  a=v[[t.index for t in q]];print(len(q),a.min(0),a.max(0))
 counts.append(len(q))
print(len(counts),sorted(counts,reverse=True)[:25])
