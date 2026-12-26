#include "../../../../benchmark.h"
#include <math.h>

/* Scalar approximations and convergence criteria from terrane/src/main.trn. */
static const double tolerance = 3e-14;

static double log_gamma(double value) {
    static const double coefficients[] = {
        76.18009172947146, -86.50532032941677, 24.01409824083091,
        -1.231739572450155, 0.001208650973866179, -0.000005395239384953,
    };
    double shifted = value + 5.5;
    double adjusted = shifted - (value + 0.5) * log(shifted);
    double series = 1.000000000190015;
    double y = value;
    for (size_t i = 0; i < sizeof(coefficients) / sizeof(coefficients[0]); i++) {
        y += 1.0;
        series += coefficients[i] / y;
    }
    return -adjusted + log(2.5066282746310005 * series / value);
}

static double lower_gamma_ratio(double shape, double observation, double scale) {
    double current_shape = shape;
    double term = 1.0 / shape;
    double total = term;
    for (int iteration = 1; iteration <= 100; iteration++) {
        current_shape += 1.0;
        term = term * observation / current_shape;
        total += term;
        if (fabs(term) < fabs(total) * tolerance) {
            break;
        }
    }
    return total * scale;
}

static double upper_gamma_ratio(double shape, double observation, double scale) {
    const double floor_value = 1e-30;
    double offset = observation + 1.0 - shape;
    double reciprocal_floor = 1.0 / floor_value;
    double denominator = 1.0 / offset;
    double product = denominator;
    for (double iteration = 1.0; iteration <= 100.0; iteration++) {
        double numerator = -iteration * (iteration - shape);
        offset += 2.0;
        denominator = numerator * denominator + offset;
        if (fabs(denominator) < floor_value) {
            denominator = floor_value;
        }
        reciprocal_floor = offset + numerator / reciprocal_floor;
        if (fabs(reciprocal_floor) < floor_value) {
            reciprocal_floor = floor_value;
        }
        denominator = 1.0 / denominator;
        double correction = denominator * reciprocal_floor;
        product *= correction;
        if (fabs(correction - 1.0) < tolerance) {
            break;
        }
    }
    return scale * product;
}

static double gamma_survival(double shape, double observation) {
    double scale = exp(shape * log(observation) + (-observation - log_gamma(shape)));
    if (observation < shape + 1.0) {
        return 1.0 - lower_gamma_ratio(shape, observation, scale);
    }
    return upper_gamma_ratio(shape, observation, scale);
}

int main(int argc, char **argv) {
    size_t count = benchmark_size(argc, argv);
    double total = 0.0;
    for (size_t index = 0; index < count; index++) {
        double shape = 1.25 + (double)(index % 17) * 0.125;
        double observation = 0.5 + (double)(index % 101) * 0.05;
        double target = 0.2 + (double)(index % 7) * 0.1;
        double survival = gamma_survival(shape, observation);
        double residual = survival - target;
        total += residual * residual;
    }
    printf("%.17g\n", total / (double)count);
    return 0;
}
