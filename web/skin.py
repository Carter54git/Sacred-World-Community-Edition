"""Stage the player's local menu assets. Never include them in a release."""
from pathlib import Path
import shutil,zipfile

def install(root):
    dest=Path(__file__).parent/'skin'
    dest.mkdir(exist_ok=True)
    masters=root/'masters'
    names=['gui_main_01','gui_main_12','gui_main_logo','gui_main_ornament','mouse_main']
    names.extend('gui_char_%02d'%i for i in range(1,13))
    for name in names:
        source=next((masters/'textures'/'texture').glob('*-'+name+'.png'),None)
        if source:shutil.copyfile(source,dest/(name+'.png'))
    for name in ('mainmenu.png','options.png','saves.png'):
        source=masters/'ui'/'screens'/name
        if source.exists():shutil.copyfile(source,dest/name)
    with zipfile.ZipFile(root/'assets'/'ui.zip') as z:
        for name in ('antqs__.ttf','caroling.ttf'):
            key='ui/fonts/'+name
            if key in z.namelist():(dest/name).write_bytes(z.read(key))

if __name__=='__main__':
    import sys
    install(Path(sys.argv[1]))
