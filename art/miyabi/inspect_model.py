import bpy as b,os,json
b.ops.wm.read_factory_settings(use_empty=True)
b.ops.import_scene.gltf(filepath=os.path.abspath('source/model.glb'))
D=b.data
report=dict(vertices=sum(len(m.vertices) for m in D.meshes),polygons=sum(len(m.polygons) for m in D.meshes),materials={m.name:[list(n.inputs['Base Color'].default_value) for n in m.node_tree.nodes if n.type=='BSDF_PRINCIPLED'] for m in D.materials},images={i.name:list(i.size) for i in D.images},bones={a.name:[v.name for v in a.bones] for a in D.armatures},actions=list(D.actions.keys()),keys=list(D.shape_keys.keys()),objects={o.name:[o.type, list(o.material_slots.keys()),list(o.dimensions),len(o.vertex_groups)] for o in D.objects})
json.dump(report,open('inspection.json','w'),indent=2)
b.ops.wm.save_as_mainfile(filepath='/tmp/raw.blend')
