#include "mex.h"
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    const double *x = mxGetDoubles(prhs[0]);
    mwSize n = mxGetNumberOfElements(prhs[0]);
    plhs[0] = mxCreateDoubleMatrix(mxGetM(prhs[0]), mxGetN(prhs[0]), mxREAL);
    double *y = mxGetDoubles(plhs[0]);
    for (mwIndex i=0; i<n; ++i) {
        y[i] = x[i]*x[i] + 2.0*x[i] + 1.0;
    }
}
