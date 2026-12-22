from pathlib import Path
import subprocess
src=Path('palette.svg').read_text()
a=src.index('<path fill="#fff9f4"')
b=src.index('</g>',a)
for i,scale in enumerate([1,.55,0]):
 eye='<path d="M245 360 Q270 377 300 361" stroke="#220e1b" stroke-width="6" stroke-linecap="round" fill="none"/>' if not scale else f'<g transform="translate(0 {363*(1-scale)}) scale(1 {scale})">'+src[a:b].replace('#8a2030','#86152a').replace('#370f21','#250c18').replace('3" d="M254','4" d="M254')+'<circle cx="264" cy="357" r="3.1" fill="#ffefe5"/><circle cx="270" cy="360" r="1.4" fill="#fdb9ab"/></g>'
 Path('/tmp/eye.svg').write_text(src[:a]+eye+src[b:])
 subprocess.run(['inkscape','/tmp/eye.svg','-w','2304','-o',f'/tmp/eye{i}.png'],check=True)
