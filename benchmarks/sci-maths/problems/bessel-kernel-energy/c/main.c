#include "../../../../benchmark.h"
#include <math.h>

/* Scalar approximation from terrane/src/main.trn. */
static double bessel_j0(double argument) {
    double x = fabs(argument);
    if (x < 8.0) {
        double square = x * x;
        double numerator = 57568490574.0 + square * (-13362590354.0
            + square * (651619640.7 + square * (-11214424.18
            + square * (77392.33017 - square * 184.9052456))));
        double denominator = 57568490411.0 + square * (1029532985.0
            + square * (9494680.718 + square * (59272.64853
            + square * (267.8532712 + square))));
        return numerator / denominator;
    }

    double scale = 8.0 / x;
    double square = scale * scale;
    double phase = x - 0.785398164;
    double numerator = 1.0 + square * (-0.001098628627 + square * (0.00002734510407
        + square * (-0.000002073370639 + square * 0.0000002093887211)));
    double denominator = -0.01562499995 + square * (0.0001430488765
        + square * (-0.000006911147651 + square * (0.0000007621095161
        - square * 0.0000000934935152)));
    double amplitude = sqrt(0.636619772 / x);
    return amplitude * (cos(phase) * numerator - scale * sin(phase) * denominator);
}

static double coordinate(size_t index) {
    return (double)(((uint64_t)index * 37) % 1009) / 1009.0;
}

int main(int argc, char **argv) {
    size_t count = benchmark_size(argc, argv);
    double total = 0.0;
    for (size_t left = 0; left < count; left++) {
        double x = coordinate(left);
        for (size_t right = 0; right < count; right++) {
            double distance = fabs(x - coordinate(right));
            total += bessel_j0(18.0 * distance) / (1.0 + 4.0 * distance * distance);
        }
    }
    double pair_count = (double)((uint64_t)count * (uint64_t)count);
    printf("%.17g\n", total / pair_count);
    return 0;
}
