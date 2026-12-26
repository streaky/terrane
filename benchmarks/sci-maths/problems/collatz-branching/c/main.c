#include "../../../../benchmark.h"
#include <inttypes.h>

int main(int argc, char **argv) {
    size_t size = benchmark_size(argc, argv);
    uint64_t total = 0;
    for (size_t index = 0; index < size; index++) {
        uint64_t value = (uint64_t)index + 1;
        uint64_t steps = 0;
        while (value != 1) {
            if (value % 2 == 0) {
                value /= 2;
            } else {
                value = 3 * value + 1;
            }
            steps++;
        }
        total += steps;
    }
    printf("%" PRIu64 "\n", total);
    return 0;
}
