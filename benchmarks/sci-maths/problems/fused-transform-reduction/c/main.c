#include "../../../../benchmark.h"

int main(int argc, char **argv) {
    size_t size = benchmark_size(argc, argv);
    double total = 0.0;
    for (size_t index = 0; index < size; index++) {
        double value = (double)(index % 1000) / 100.0;
        double square = value * value;
        total += (square + 3.0 * value - 7.0) / (1.0 + square);
    }
    printf("%.17g\n", total);
    return 0;
}
