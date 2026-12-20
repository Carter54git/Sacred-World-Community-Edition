"""Prepare the browser UI archive. Keep an untouched copy outside the mount."""
import io,sys,zipfile,shutil
from pathlib import Path
from fontTools.ttLib import TTFont
root=Path(sys.argv[1])
dst=root/'assets/ui.zip'
original=root/'ui-original.zip'
if not original.exists():shutil.copyfile(dst,original)
tmp=dst.with_suffix('.temp')
with zipfile.ZipFile(original) as src,zipfile.ZipFile(tmp,'w') as out:
 for entry in src.infolist():
  data=src.read(entry)
  if entry.filename=='ui/fonts/antqs__.ttf':
   font=TTFont(io.BytesIO(data),recalcTimestamp=False)
   for table,field in [('hhea','descent'),('OS/2','sTypoDescender')]:
    value=getattr(font[table],field)
    setattr(font[table],field,-abs(value))
   stream=io.BytesIO()
   font.save(stream)
   data=stream.getvalue()
  elif entry.filename=='ui/screens/loading0.ktx2':
   data=src.read('ui/screens/loadgame.ktx2')
  out.writestr(entry.filename,data,compress_type=entry.compress_type)
with zipfile.ZipFile(tmp) as z:assert z.testzip() is None
tmp.replace(dst)
