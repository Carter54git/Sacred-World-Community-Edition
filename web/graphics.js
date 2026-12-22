export function supportsWebGL2() {
 const canvas=document.createElement('canvas')
 const gl=canvas.getContext('webgl2')
 if(!gl)return false
 gl.getExtension('WEBGL_lose_context')?.loseContext()
 return true
}
