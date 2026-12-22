set -e
frames=$(python -c 'from pathlib import Path; print(*[i for i in [*range(1,26),49,50,*range(61,77),*range(85,100)] if not Path(f"high/{i}.png").exists()])')
if [ -n "$frames" ]; then
 blender -b Rig.blend -t 3 -P render.py -- $frames
fi
python export_tests.py
python export_tests.py --solo
