#include <stdint.h>
#include <stddef.h>
#include <string.h>
extern void *__wbindgen_malloc(size_t,size_t);
extern void __wbindgen_free(void*,size_t,size_t);
typedef struct {void *base;size_t total;size_t size;} Header;
void *aligned_alloc(size_t alignment,size_t size){
    if (!alignment || (alignment&(alignment-1)))return 0;
    if(alignment<16)alignment=16;
    if(size>SIZE_MAX-alignment-sizeof(Header))return 0;
    size_t total=size+alignment+sizeof(Header);
    void *base=__wbindgen_malloc(total,16);
    if(!base)return 0;
    uintptr_t addr=((uintptr_t)base+sizeof(Header)+alignment-1)&~(alignment-1);
    Header *h=(Header*)addr-1;
    *h=(Header){base,total,size};
    return (void*)addr;
}
int posix_memalign(void **ptr,size_t align,size_t size){
    if(align<sizeof(void*) || (align&(align-1)))return 28;
    void *p=aligned_alloc(align,size);
    if(!p)return 48;
    *ptr=p;return 0;
}
void *malloc(size_t size){return aligned_alloc(16,size);}
void free(void *p){if(p){Header h=((Header*)p)[-1];__wbindgen_free(h.base,h.total,16);}}
void *calloc(size_t n,size_t size){
    if(size&&n>SIZE_MAX/size)return 0;
    void *p=malloc(n*size);if(p)memset(p,0,n*size);return p;
}
void *realloc(void *old,size_t size){
    if(!old)return malloc(size);
    if(!size){free(old);return 0;}
    void *p=malloc(size);
    if(p){size_t n=((Header*)old)[-1].size;memcpy(p,old,n<size?n:size);free(old);}
    return p;
}
void _abort_js(void){__builtin_trap();}
void *__libc_calloc(size_t n,size_t size){return calloc(n,size);}
