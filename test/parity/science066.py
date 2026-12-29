"""Strict MATLAB parity on Statistics and Signal Toolbox expressions."""
from pathlib import Path
import subprocess
import sys
import tempfile

import numpy as np
from scipy import signal, stats, linalg
from scipy.spatial import distance
from scipy.io import loadmat, whosmat

from multirate057 import command

HERE = Path(__file__).resolve().parent


def local():
    grid = np.arange(1., 25.).reshape((2, 3, 4), order='F')
    x = np.array([[1.,2.,4.], [4.,2.,1.], [0.,3.,2.], [7.,6.,1.]])
    y = np.array([[1.,1.,2.], [3.,5.,7.]])
    t = np.array([1.,5.,3.,9.,4.,6.])
    windows = [t[max(j-1,0):j+2] for j in range(len(t))]
    c = np.array([2.,1.,.1,-.05])
    a = np.array([1.,-.75,.125])
    b = np.array([1.,.25,.125])
    s = np.array([[*b,*a],[1.,.1,0.,1.,-.15,0.]])
    # Full Yule-Walker equations with unit innovation variance.
    r = np.linalg.solve([[1.,-.75,.125],[-.75,1.125,0.],[.125,-.75,1.]], [1.,0.,0.])

    def solve(v):
        return np.r_[1., np.linalg.solve(linalg.toeplitz(v[:-1]), -v[1:])]

    def reflection(v):
        return np.array([solve(v[:i])[-1] for i in range(2,len(v)+1)])[:,None]

    def yule(v,p):
        corr = np.correlate(v,v,'full')[len(v)-1:]
        return solve(corr[:p+1])

    def burg(v,p):
        coeff = np.ones(1)
        for k in range(1,p+1):
            f = signal.lfilter(coeff, [1.], v)[k:]
            g = signal.lfilter(coeff[::-1], [1.], v)[k-1:-1]
            z = -2*(f@g)/(f@f+g@g)
            coeff = np.r_[coeff,0.] + z*np.r_[0.,coeff[::-1]]
        return coeff

    refs = [
        linalg.toeplitz([1, 2, 3]),  # r01
        linalg.toeplitz([1, 2, 3], [1, 4]),  # r02
        linalg.toeplitz([2, 1-2j, -3j]),  # r03
        linalg.hankel([2, 5, 7]),  # r04
        linalg.hankel([2, 5, 7], [7, 0, 2, 4]),  # r05
        np.vander([1, 2, 3, 6]),  # r06
        linalg.companion([2, 7, -1, 4]),  # r07
        [[8,1,6], [3,5,7], [4,9,2]],  # r08
        [[16,2,3,13], [5,11,10,8], [9,7,6,12], [4,14,15,1]],  # r09
        [[35,1,6,26,19,24],[3,32,7,21,23,25],[31,9,2,22,27,20],[8,28,33,17,10,15],[30,5,34,12,14,16],[4,36,29,13,18,11]],  # r10
        linalg.invhilbert(6),  # r11
        linalg.hadamard(8),  # r12
        np.diag([2,1,0,1,2])+np.eye(5,k=1)+np.eye(5,k=-1),  # r13
        np.kron([[1,3],[5,7]], [1j,-2]),  # r14
        linalg.block_diag([1,3],4,[[1],[2]]),  # r15
        True,  # r16
        True,  # r17
        False,  # r18
        9,  # r19
        np.tile([[1,2],[3,4]],(2,3)),  # r20
        np.tile(np.arange(1,3).reshape((2,1,1)),(1,3,2)),  # r21
        np.repeat([1,2,3],[2,0,3]),  # r22
        np.repeat(np.repeat([[1,2],[3,4]],[2,1],axis=0),2,axis=1),  # r23
        np.poly([1,-2,4]),  # r24
        np.poly([[1,2],[3,4]]),  # r25
        np.polyfit(np.arange(1.,6.), [1,5,9,2,8], 2),  # r26
        np.sort(np.roots([1,-6,11,-6]))[:,None],  # r27
        signal.deconvolve([1,5,8,6], [1,2])[0],  # r28
        6,  # r29
        [[.5],[3.]],  # r30
        [True, True, True, False],  # r31
        np.cov(x.T),  # r32
        np.cov(x.T,bias=True),  # r33
        np.cov([1,2,3],[2,3,7]),  # r34
        np.corrcoef(x.T),  # r35
        np.corrcoef([1,2,3],[2,3,7]),  # r36
        stats.spearmanr(x).statistic,  # r37
        np.corrcoef(x.T.tolist()+[[1,3,2,4]])[:3,3:],  # r38
        stats.rankdata([2,1,2,4,np.nan],nan_policy='omit'),  # r39
        np.quantile(x,[0,.25,.5,.75,1],axis=0,method='hazen'),  # r40
        np.percentile(x,[10,50,80],axis=1,method='hazen').T,  # r41
        np.percentile([1,4,5,6],[0,20,60,100],method='hazen'),  # r42
        distance.pdist(x),  # r43
        distance.pdist(x,'cityblock'),  # r44
        distance.pdist(x,'chebyshev'),  # r45
        distance.pdist(x,'minkowski',p=3),  # r46
        distance.pdist(x,'cosine'),  # r47
        distance.pdist(x,'correlation'),  # r48
        distance.pdist(x,'hamming'),  # r49
        distance.pdist([[0,1,0],[0,1,1],[1,1,1]],'jaccard'),  # r50
        distance.cdist(x,y),  # r51
        distance.cdist(x,y,'sqeuclidean'),  # r52
        distance.cdist(x,y,'cosine'),  # r53
        distance.squareform(distance.pdist(x)),  # r54
        distance.squareform([[0,2,1],[2,0,4],[1,4,0]]),  # r55
        np.unwrap([0,2,4,-2,0]),  # r56
        np.unwrap([[0,5,9],[-6,4,2]],axis=1),  # r57
        [np.prod(v) for v in windows],  # r58
        [np.median(v) for v in windows],  # r59
        [np.std(v,ddof=1) for v in windows],  # r60
        [np.var(v) for v in windows],  # r61
        [np.median(t[j:j+3]) for j in range(4)],  # r62
        [1,1.5,3,3],  # r63
        signal.medfilt(t,3),  # r64
        [np.median(v) for v in windows],  # r65
        np.tile(np.array([1,2],dtype='f'),(2,1)),  # r66
        np.array([np.median(v) for v in windows],dtype='f'),  # r67
        np.vander([1,2,3]).astype('f'),  # r68
        np.column_stack([np.var(x[:,max(j-1,0):j+2],axis=1,ddof=1) for j in range(3)]),  # r69
        np.concatenate([grid[:,:,:1],grid[:,:,1:]*grid[:,:,:-1]],axis=2),  # r70
        yule(t,3),  # r71
        np.array([yule(col,2) for col in x.T]),  # r72
        burg(t,2),  # r73
        yule(t,3),  # r74
        solve(c),  # r75
        solve(c[:3]),  # r76
        solve(c),  # r77
        reflection(c),  # r78
        reflection(r),  # r79
        [1,-.625,.25],  # r80
        [[2],[1],[.125]],  # r81
        r[:,None],  # r82
        signal.lfilter(b,a,np.ones(12))[:,None],  # r83
        signal.lfiltic(b,a,[2,1])[None,:],  # r84
        signal.lfiltic(b,a,[2,1],[3,4])[None,:],  # r85
        signal.sosfilt(s,t),  # r86
        signal.sosfilt(s,x,axis=0),  # r87
        signal.sosfilt(s,x,axis=1),  # r88
        signal.freqs([1,2],[1,3,2],[.1,1,2,3])[1][:,None],  # r89
        np.unwrap(np.angle(signal.freqz(b,a,16)[1]))[:,None],  # r90
        signal.group_delay((b,a),16)[1][:,None],  # r91
        signal.group_delay((b,a),16,whole=True)[1][:,None],  # r92
        np.correlate(t-t.mean(),t-t.mean(),'full')[3:8,None]/6,  # r93
        np.correlate(t-t.mean(),t-t.mean(),'full')[4:7,None]/np.array([[5],[6],[5]]),  # r94
        np.correlate(t,t,'full')[3:8,None]/(t@t),  # r95
        np.array([np.correlate(i,j,'full')[2:5] for i in x.T for j in x.T]).T/4,  # r96
        np.correlate([1,2,3],[3,2,1],'full')[1:4,None],  # r97
    ]
    arrays = [np.atleast_2d(v) for v in refs]
    return {f'r{i:02d}': a.astype(float) if a.dtype.kind in 'iu' else a
            for i, a in enumerate(arrays, 1)}


def read(path):
    data = loadmat(path)
    result = {}
    for key, shape, kind in whosmat(path):
        if not key.startswith('r'):
            continue
        assert kind in ('single', 'double', 'logical'), (key, kind)
        dtype = {'single':'f', 'double':'d', 'logical':'?'}[kind]
        a = data[key]
        assert a.shape == shape
        result[key] = a.astype(dtype.upper() if np.iscomplexobj(a) else dtype)
    return result


refs = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE
reference = local() if '--scipy' in sys.argv else read(refs / 'science066.mat')
with tempfile.TemporaryDirectory() as folder:
    tmp = Path(folder)
    dest = tmp / 'observed.mat'
    subprocess.check_output([*command(tmp), 'run', HERE / 'science066_cases.m', '--save', dest], timeout=90)
    observed = read(dest)
    assert set(observed) == set(reference) == {f'r{i:02d}' for i in range(1, 98)}
    worst, count = 0., 0
    for key, a in sorted(observed.items()):
        b = reference[key]
        assert a.shape == b.shape and a.dtype == b.dtype, (key, a.shape, b.shape, a.dtype, b.dtype)
        single = a.dtype.char in 'fF'
        np.testing.assert_allclose(a, b, atol=3e-12,
                                   rtol=2e-6 if single else 2e-11, equal_nan=True, err_msg=key)
        count += a.size
        mask = np.isfinite(b)
        err = np.max(np.abs(1.*a[mask]-b[mask]), initial=0.)
        worst = max(worst, err)
        print(f'{key} {a.shape} {a.dtype} {err:.6g}')
    print(f'science066: 97 outputs, {count} values, maximum absolute error {worst:.6g}')
