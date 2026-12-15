#include "mex.h"
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    const double *x = mxGetDoubles(prhs[0]);
    const double *b = mxGetDoubles(prhs[1]);
    mwSize n = mxGetNumberOfElements(prhs[0]);
    plhs[0] = mxCreateDoubleMatrix(mxGetM(prhs[0]), mxGetN(prhs[0]), mxREAL);
    double *y = mxGetDoubles(plhs[0]);
    for (mwIndex i=0; i<n; ++i) {
        y[i] = 0.25*x[i] + 0.75*b[i];
    }
}
