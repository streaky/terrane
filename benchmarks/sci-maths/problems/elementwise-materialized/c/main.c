#include "../../../../benchmark.h"

int main(int argc, char **argv) {
    size_t size = benchmark_size(argc, argv);
    double *values = benchmark_values(size);
    for (size_t index = 0; index < size; index++) {
        double value = (double)(index % 1000) / 100.0;
        values[index] = value * value + 3.0 * value - 7.0;
    }
    double total = 0.0;
    for (size_t index = 0; index < size; index++) {
        total += values[index];
    }
    free(values);
    printf("%.17g\n", total);
    return 0;
}
