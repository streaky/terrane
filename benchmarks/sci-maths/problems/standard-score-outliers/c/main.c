#include "../../../../benchmark.h"

int main(int argc, char **argv) {
    size_t size = benchmark_size(argc, argv);
    double *values = benchmark_values(size);
    for (size_t index = 0; index < size; index++) {
        double raw = (double)(index % 200) - 100.0;
        values[index] = 0.01 * raw * raw + (double)(index % 7) - 3.0;
    }

    double sum = 0.0;
    for (size_t index = 0; index < size; index++) {
        sum += values[index];
    }
    double mean = sum / (double)size;
    double squared_sum = 0.0;
    for (size_t index = 0; index < size; index++) {
        double difference = values[index] - mean;
        squared_sum += difference * difference;
    }
    double variance = squared_sum / (double)size;
    size_t outliers = 0;
    for (size_t index = 0; index < size; index++) {
        double difference = values[index] - mean;
        if (difference * difference > 2.5 * variance) {
            outliers++;
        }
    }
    free(values);
    printf("%zu\n", outliers);
    return 0;
}
