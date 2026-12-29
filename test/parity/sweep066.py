"""Curated expressions only. Type and dimensional variants are not new functions."""
from pathlib import Path
import json

HERE=Path(__file__).resolve().parent
shapes={
    'scalar':'0.75','row':'[0.25 0.5 0.75]','column':'[0.25;0.5;0.75]',
    'square':'[0.75 0.25;0.25 0.5]','rect':'[1 2 3;4 5 6]',
    'nd':'reshape(1:12,2,3,2)','empty':'[]'
}
types={'double':'{}','single':'single({})','complex':'({}+0.5i)',
       'logical':'logical({})','complexSingle':'single({}+0.5i)'}
unary="""abs acos acosd acosh acot acotd acoth acsc acscd acsch angle asec asecd asech asin asind asinh atan atand atanh
ceil conj cos cosd cosh cot cotd coth csc cscd csch exp expm1 fix floor imag log log1p log2 log10 real round sec secd sech
sign sin sind sinh sqrt tan tand tanh nextpow2 eps isfinite isnan isinf isreal islogical isnumeric isscalar isvector
isrow iscolumn ismatrix isfloat issparse isempty isdiag issymmetric ishermitian length numel ndims size double single logical
not transpose ctranspose uplus uminus rad2deg deg2rad sinc erf erfc erfinv erfcinv erfcx gamma gammaln psi factorial
normcdf normpdf norminv median std var sum prod mean all any max min range iqr skewness kurtosis geomean harmmean
diff cumsum cumprod cummin cummax sort flip fliplr flipud squeeze nnz nonzeros find diag tril triu trace rot90
fft ifft fftshift ifftshift fft2 ifft2 dct idct hilbert unwrap detrend rms rssq peak2peak vecnorm norm rank det inv pinv
cond rcond eig svd chol expm logm sqrtm poly roots vander toeplitz hankel compan cov corrcoef corr tiedrank
zscore unique cumtrapz trapz realmin realmax int8 uint8 int16 uint16 int32 uint32 isinteger ismissing""".split()
binary="""plus minus times rdivide ldivide power mtimes mrdivide mldivide mpower eq ne lt le gt ge and or xor
max min hypot atan2 atan2d mod rem complex dot kron blkdiag isequal isequaln ismember union intersect setdiff
setxor beta betaln nchoosek besselj bessely besseli besselk cart2pol pol2cart corr cov corrcoef conv
conv2 filter deconv xcorr normpdf normcdf norminv gammainc gammaincinv poisspdf poisscdf unifpdf unifcdf
expinv exppdf expcdf wblpdf wblcdf raylpdf raylcdf tpdf tcdf tinv chi2pdf chi2cdf chi2inv pdist2 polyarea""".split()
axis="""sum prod mean median any all cumsum cumprod cummin cummax flip sort fftshift ifftshift vecnorm diff
std var trapz cumtrapz movsum movmean movstd movvar movmedian movprod movmin movmax fft ifft dct idct circshift
tril triu diag rot90 quantile prctile""".split()


def cases():
    variants={}
    for dtype,fmt in types.items():
        for key,expr in shapes.items():
            if key=='empty' and 'complex' in dtype.lower():continue
            variants[dtype+':'+key]=fmt.format(expr)
    for k,arg in variants.items():
        for name in unary:
            yield name,k,f'{name}({arg})'
        for name in binary:
            for tag,b in [('double:scalar','2'),(k,arg)]:
                yield name,k+','+tag,f'{name}({arg},{b})'
        for name in axis:
            for dim in [1,2]:
                yield name,k+',option='+str(dim),f'{name}({arg},{dim})'


if __name__=='__main__':
    data={}
    for name,key,expr in cases():
        data.setdefault(expr,(name,key,expr))
    assert len(data)>5000
    (HERE/'sweep066.txt').write_text(''.join(f'{v[2]}\n' for v in data.values()))
    (HERE/'sweep066.json').write_text(json.dumps(list(data.values())))
    print(len(data),'expressions')
