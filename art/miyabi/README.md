> Historical notes. The models, artwork and rendered clips were removed. The scripts require the original input assets.

# Hoshimi Miyabi Chibi • appearance review

Original model by **mghazytap**. Creative Commons Attribution (CC BY) per the supplied description. The ZIP contained only the GLB. It did not identify a license version or source URL. Verify those details before redistribution. The model in source/model.glb is unchanged.


The editable Blender 4.3.2 scene adds a front-projected palette, facial details, toon materials, soft area lighting and an orthographic camera. The floating figure uses an inferred cyan palette. No rig or animation has been added. The painted details are for the front camera and need further work for side views and deformation.

## Inspection

One mesh with 373,291 vertices and 746,652 triangular faces. No materials, textures, color attributes, UVs, armature, bones, actions, shape keys or vertex groups. Of 37 connected components, the character with sword accounts for 332,350 vertices and the floating figure for 40,194. The remaining 35 islands contain at most 321 vertices each. Separate geometry does not imply independent animation controls.

## Reproduction

Run from this directory on Linux with Blender 4.3 and Inkscape. The final command rebuilds the scene and replaces the working blend file. Save manual edits elsewhere first.

```sh
blender -b -P inspect_model.py
blender -b /tmp/raw.blend -P topology.py
inkscape palette.svg -w 2304 -o /tmp/palette.png
blender -b -P preview.py
```

To render directly from the saved scene with its embedded texture, run `blender -b Miyabi.blend -o //review_ -f 1`. Output is 384 × 384 RGBA with a 24 fps timeline. Frame 1 is a static preview. The alpha bounds leave 19 pixels above and below the figure.
