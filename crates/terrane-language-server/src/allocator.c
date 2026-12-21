// tikv-jemallocator's prefixed startup hook is read before main. Compiler workers
// free large graphs in bursts; return unused pages even when those workers idle.
const char *_rjem_malloc_conf =
    "narenas:8,dirty_decay_ms:250,muzzy_decay_ms:0,thp:never";
