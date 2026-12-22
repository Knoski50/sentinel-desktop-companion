> Historical notes. The models, artwork and rendered clips were removed. The scripts require the original input assets.

# Miyabi rig review

Original model by **mghazytap**, CC Attribution per supplied description. See README.md for license status. Modifications include projected artwork, shader changes, a weighted skeleton and four test motions. The original GLB and approved static scene remain intact.

## Review

Open with-spirit/review.apng or solo/review.apng in an animated PNG viewer. Each six-second loop plays breathing, blinking, ear twitching and head tilt in sequence. Individual clips are also included. Standalone numbered PNGs and timing.json store each unique render once. A player should sample the frame ID array at 24 Hz. APNG delays alternate between 41 and 42 ms with rounding to cumulative time.

In tests.json set show_spirit to false and run Python export_tests.py to export the solo variant. The option is consumed at export time. No Sentinel app source or pack loader is present here. These are test assets only. Keep them outside an installed character directory until integration. Spirit removal uses the isolated alpha component at the current fixed coordinates, with a size check that rejects overlaps. Moving the spirit in future shots will require separate render passes or changing the mask.

## Blender 4.3.2

Open Rig.blend and select Miyabi Rig in Pose Mode. The armature controls Root, Chest, Head, both ears, both arms and legs, Sword and Spirit. Torso stretch is inherited by the head. The head rotates around the collar. The spirit has its own rigid weighting. The sword uses a local blend of weights through the grip and scabbard. It is fused into the original geometry. Restrict movement to small gestures until the hand and sword are remodeled for independent extraction. Limb controls are experimental, especially near sleeves and overlapping accessories. Eyes use material keyframes with open, partially closed and shut textures. There is no eyelid geometry. The front UV projection is intended for this fixed camera.

The timeline marks breathing from 1, blink at 49, ear at 60 and tilt at 84. For perfect return paths the review exporter reverses the rising breath and tilt frames. Marker timing differs slightly from the padded review loops.

### Reproduce from this folder on Linux

Install Blender, Inkscape and Python with Pillow, numpy and scipy. For the supplied rig only the last two commands are needed. Clear or move the high directory before rerendering changes. The first two commands rebuild Rig.blend from the approved static scene and overwrite any rig edits.

```sh
python eyes.py
blender -b Miyabi.blend -P rig.py
blender -b Rig.blend -P verify.py
bash remaining.sh
```

Blender Cycles renders 768 × 768 transparent images. The exporter resamples premultiplied RGBA using Lanczos at 384 × 384. The exported images are regular straight-alpha RGBA. These scripts run offline. No 3D runtime is required.
