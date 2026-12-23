#define _GNU_SOURCE
#include <dlfcn.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>

typedef int (*mem_info_fn)(size_t *, size_t *);
typedef int (*total_fn)(size_t *, int);
typedef int (*alloc_fn)(unsigned long long *, size_t);
typedef int (*pitch_fn)(unsigned long long *, size_t *, size_t, size_t,
                        unsigned);
typedef int (*proc_fn)(const char *, void **, int, unsigned long long, void *);
typedef int (*proc_v1_fn)(const char *, void **, int, unsigned long long);
typedef void *(*dlsym_fn)(void *, const char *);

typedef int (*create_fn)(unsigned long long *, size_t, const void *,
                         unsigned long long);

enum { OUT_OF_MEMORY = 2 };

static dlsym_fn real_dlsym(void) {
  static dlsym_fn real;
  if (!real) {
    real = (dlsym_fn)dlvsym(RTLD_NEXT, "dlsym", "GLIBC_2.34");
    if (!real)
      real = (dlsym_fn)dlvsym(RTLD_NEXT, "dlsym", "GLIBC_2.2.5");
  }
  return real;
}

static void *driver(const char *name) {
  static void *library;
  if (!library)
    library = dlopen("libcuda.so.1", RTLD_LAZY | RTLD_LOCAL);
  return real_dlsym()(library, name);
}

static size_t limit(void) {
  static size_t value;
  if (!value)
    value = strtoull(getenv("GGEN_VRAM_LIMIT_BYTES"), NULL, 10);
  return value;
}

int cuDeviceTotalMem_v2(size_t *bytes, int device) {
  int code = ((total_fn)driver("cuDeviceTotalMem_v2"))(bytes, device);
  if (!code && *bytes > limit())
    *bytes = limit();
  return code;
}

int cuMemGetInfo_v2(size_t *free, size_t *total) {
  size_t f, t;
  int code = ((mem_info_fn)driver("cuMemGetInfo_v2"))(&f, &t);
  if (code)
    return code;
  size_t hidden = t > limit() ? t - limit() : 0;
  if (free)
    *free = f > hidden ? f - hidden : 0;
  if (total)
    *total = t - hidden;
  return 0;
}

static int fits(size_t size) {
  size_t f;
  return cuMemGetInfo_v2(&f, NULL) || size <= f;
}

int cuMemAlloc_v2(unsigned long long *pointer, size_t size) {
  if (!fits(size))
    return OUT_OF_MEMORY;
  return ((alloc_fn)driver("cuMemAlloc_v2"))(pointer, size);
}

int cuMemAllocPitch_v2(unsigned long long *pointer, size_t *pitch, size_t width,
                       size_t height, unsigned element) {
  if (!fits(width * height))
    return OUT_OF_MEMORY;
  return ((pitch_fn)driver("cuMemAllocPitch_v2"))(pointer, pitch, width, height,
                                                  element);
}

int cuMemCreate(unsigned long long *handle, size_t size, const void *properties,
                unsigned long long flags) {
  if (!fits(size))
    return OUT_OF_MEMORY;
  return ((create_fn)driver("cuMemCreate"))(handle, size, properties, flags);
}

/* The WSL libcuda.so.1 forwards to the driver it finds with dlsym. */
static int from_driver(void *caller) {
  Dl_info info;
  return dladdr(caller, &info) && info.dli_fname &&
         strstr(info.dli_fname, "libcuda.so");
}

int cuGetProcAddress_v2(const char *, void **, int, unsigned long long, void *);
int cuGetProcAddress(const char *, void **, int, unsigned long long);

/* What replaces `function`, which the driver returned for `name`. */
static void *replacement(const char *name, void *function) {
  if (!strncmp(name, "cuGetProcAddress", 16))
    return function == driver("cuGetProcAddress_v2")
               ? (void *)cuGetProcAddress_v2
               : (void *)cuGetProcAddress;
  if (!strncmp(name, "cuMemGetInfo", 12))
    return (void *)cuMemGetInfo_v2;
  if (!strncmp(name, "cuDeviceTotalMem", 16))
    return (void *)cuDeviceTotalMem_v2;
  if (!strncmp(name, "cuMemAllocPitch", 15))
    return (void *)cuMemAllocPitch_v2;
  if (!strcmp(name, "cuMemAlloc") || !strcmp(name, "cuMemAlloc_v2"))
    return (void *)cuMemAlloc_v2;
  if (!strcmp(name, "cuMemCreate"))
    return (void *)cuMemCreate;
  return NULL;
}

int cuGetProcAddress_v2(const char *name, void **function, int version,
                        unsigned long long flags, void *status) {
  int code = ((proc_fn)driver("cuGetProcAddress_v2"))(name, function, version,
                                                      flags, status);
  void *mine = code ? NULL : replacement(name, *function);
  if (mine)
    *function = mine;
  return code;
}

int cuGetProcAddress(const char *name, void **function, int version,
                     unsigned long long flags) {
  int code =
      ((proc_v1_fn)driver("cuGetProcAddress"))(name, function, version, flags);
  void *mine = code ? NULL : replacement(name, *function);
  if (mine)
    *function = mine;
  return code;
}

void *dlsym(void *handle, const char *name) {
  if (from_driver(__builtin_return_address(0)))
    return real_dlsym()(handle, name);
  void *function = real_dlsym()(handle, name);
  void *mine =
      function && !strncmp(name, "cu", 2) ? replacement(name, function) : NULL;
  return mine ? mine : function;
}
