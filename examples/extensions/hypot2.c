#include "mex.h"
#include <math.h>
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    const double x = mxGetScalar(prhs[0]);
    const double y = mxGetScalar(prhs[1]);
    plhs[0] = mxCreateDoubleScalar(sqrt(x*x + y*y));
}
