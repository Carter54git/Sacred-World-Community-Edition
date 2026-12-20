"""Disambiguate the JS enum export of the second CPAL without touching code."""
import sys
from pathlib import Path
src,dst=map(Path,sys.argv[1:])
buf=bytearray(src.read_bytes())
start=buf.index(b'__wasm_bindgen_unstable')
needle=b'\x00\x01\x0cSampleFormat\x00'
if buf.count(needle,start)==2:
 pos=buf.rindex(needle,start)+3
 buf[pos:pos+12]=b'SampleFmtAlt'
needle=b'\x00\x01\x0cStreamConfig\x03'
if buf.count(needle,start)==2:
 pos=buf.rindex(needle,start)+3
 buf[pos:pos+12]=b'StreamCfgAlt'
dst.write_bytes(buf)
