#include "../../../../benchmark.h"
#include <inttypes.h>

int main(int argc, char **argv) {
    size_t size = benchmark_size(argc, argv);
    int64_t total = 0;
    for (size_t index = 0; index < size; index++) {
        int64_t value = (int64_t)(index % 1000) - 500;
        total += value * value;
    }
    printf("%" PRId64 "\n", total);
    return 0;
}
