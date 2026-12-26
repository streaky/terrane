#ifndef TERRANE_BENCHMARK_H
#define TERRANE_BENCHMARK_H

#include <errno.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

// A 32-bit count keeps the integer reductions and HTTP checksum within 64 bits.
static inline size_t benchmark_size(int argc, char **argv) {
    if (argc == 2 && argv[1][0] >= '0' && argv[1][0] <= '9') {
        char *end;
        errno = 0;
        unsigned long size = strtoul(argv[1], &end, 10);
        if (errno == 0 && *end == '\0' && size > 0 && size <= UINT32_MAX) {
            return (size_t)size;
        }
    }
    fputs("expected exactly one positive 32-bit integer size\n", stderr);
    exit(2);
}

static inline double *benchmark_values(size_t size) {
    double *values = NULL;
    if (size <= SIZE_MAX / sizeof(*values)) {
        values = (double *)malloc(size * sizeof(*values));
    }
    if (!values) {
        fputs("cannot allocate benchmark values\n", stderr);
        exit(EXIT_FAILURE);
    }
    return values;
}

#endif
