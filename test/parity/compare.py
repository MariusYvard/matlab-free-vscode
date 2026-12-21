"""Compare a trusted local CLI or VSIX build against fixed MATLAB/Simulink outputs."""
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile
import zipfile

import numpy as np
from scipy.io import loadmat

here = Path(__file__).resolve().parent
cli = Path(os.environ.get('MFV_CLI', here.parents[1] / 'core/target/release/mfv-core'))
refs = Path(sys.argv[1]) if len(sys.argv)>1 else here
groups = {
    'dsp': 'wide back packed analytic analyticPad analyticTrim mirror whole center inside separated complexConv tiny rectangularSvd complexProduct wideS wideRebuilt box trailing validBox complexBox d2 d3 tone biquad ending low high trail lead cleanMin cleanMax forward backwards unitPower rotated largeProduct zeroPhase fftProbe tileProduct packedPower pixels edgesImage smoothImage medianImage maskImage resizedImage levelImage grayImage negativeImage',
    'tensor': 'volumeFFT restored sized slices lanes centered reordered singleton',
    'arrays': 'solution singular inverseB determinant productAB complexInverse gram rounded rootscalar area sparseGram sparseRight sparseLeft sparseI sparseJ sparseV sparseSlice sparseFlags directSparse cgSolution cgFlag cgRelative cgIterations cgHistory pivotSolution rightSolution lowB lowA highB highA butterOutput bpB bpA bsB bsA bpOut fsRoot fitX fitNorm fitResidual',
    'spectrum': 'bins reconstruction response transfer frequencies impulses seconds bank delays part carry tail finalDelay',
    'control': 'openStep closedStep pulse Ad Bd Cd Dd outputs times states',
}
# Explicit opt-in only when replaying the previous 133-output reference set.
if os.environ.get('MFV_BASELINE_032') != '1':
    groups['imaging'] = ('filteredSame filteredFull filteredValid crossComplex autoComplex '
                         'evenCircular evenConv fullSymmetric fullConv clockwise halfTurn rotatePages '
                         'axesCross rowsCross')
    if os.environ.get('MFV_BASELINE_033') != '1':
        groups['timefreq'] = ('taper bell flat shortReal realHz realTimes realDensity '
                              'shortComplex complexHz complexTimes complexDensity '
                              'shortCenter centerHz centerTimes centerDensity '
                              'shortOdd oddHz oddTimes oddDensity')
        if os.environ.get('MFV_BASELINE_034') != '1':
            groups['svd_forms'] = ('spectrumA conditionA absoluteRank diagonalA updatedA updatedCondition '
                                   's restoredComplex columnGram rightGram wideLegacy wideEcon '
                                   'complexCondition diagonalSpectrum thresholdRank')
            if os.environ.get('MFV_BASELINE_035') != '1':
                groups['spectral_norm'] = ('initialSpectrum spectralNorm explicitNorm columnNorm rowNorm '
                                           'changedSpectrum wideSpectrum changedNorm complexNorms signalNorms '
                                           'smallestValues resolvedRanks')
if not any(os.environ.get(f'MFV_BASELINE_0{v}') == '1' for v in range(32, 37)):
    groups['spectral_cycle'] = ('firstA firstB firstC firstD revisited edited original '
                                'conditions orders scaledOrder')
if not any(os.environ.get(f'MFV_BASELINE_0{v}') == '1' for v in range(32, 38)):
    groups['norm_lanes'] = ('columnLength rowLength columnPeak fractionalOrder vectorOrder '
                            'pageReduction rowReduction outsideAxis nanLanes spectra returnNorms afterEdit')
if not any(os.environ.get(f'MFV_BASELINE_0{v}') == '1' for v in range(32, 39)):
    groups['norm_scale'] = ('standardized meanValues stdValues rowScores centeredValues scaledValues '
                            'unitRows phasePreserved unitRange unitPages rowVector newBatch')
if not any(os.environ.get(f'MFV_BASELINE_0{v}') == '1' for v in range(32, 40)):
    groups['derivatives'] = ('rowSlope colSlope complexSlope surfaceX surfaceY volumeX volumeY '
                             'volumeZ derivative primitive productSlope quotientTop quotientBottom flatSlope')
if not any(os.environ.get(f'MFV_BASELINE_0{v}') == '1' for v in range(32, 41)):
    groups['coordinates'] = ('sinDegrees cosDegrees radians backDegrees tanDegrees inverseTan inverseTanDegrees '
                             'inverseSin inverseCos inverseSinDegrees inverseCosDegrees quadrants directions radii '
                             'polarAngles polarRadii polarHeights planeX planeY planeZ azimuths elevations '
                             'distances volumeX volumeY volumeZ')
if not any(os.environ.get(f'MFV_BASELINE_0{v}') == '1' for v in range(32, 42)):
    groups['systems'] = ('directX complexX lowerX upperX adjointX lowOffset highOffset lowerA upperA flags '
                         'tallMin wideMin dependentMin complexMin limitedMin tallX tallRank')
if not any(os.environ.get(f'MFV_BASELINE_0{v}') == '1' for v in range(32, 43)):
    groups['orientations'] = ('mirrorLR mirrorUD flipDefault rowAuto rowNoop columnNoop pageReverse '
                              'singletonReverse secondAxis complexReverse rotatedComplex rollRows rollBoth '
                              'rollVector rollPage rollThird permutedPages restoredPages expandedAxes '
                              'permuteComplex logicalMirror logicalOrder')
if not any(os.environ.get(f'MFV_BASELINE_0{v}') == '1' for v in range(32, 44)):
    groups['cumulative'] = ('highColumns lowColumns highRows lowRows backHigh backLow backSum '
                            'backProduct pageHigh pageLow pageSum pageProduct middleHigh autoSum '
                            'complexHigh complexLow logicalHigh logicalLow lineHigh unchanged '
                            'missingHigh missingLow missingSum missingProduct')
if not any(os.environ.get(f'MFV_BASELINE_0{v}') == '1' for v in range(32, 45)):
    groups['reductions'] = ('sumDefault meanMiddle productPages sumPages meanPairs productPairs '
                            'sumMiddlePages sumAll meanAll productAll outside singleton '
                            'complexSum complexMean complexProduct maskCount maskAny maskAll '
                            'globalAny globalAll missingSum missingProduct missingMean missingAll')
if not any(os.environ.get(f'MFV_BASELINE_0{v}') == '1' for v in range(32, 46)):
    groups['scripts046'] = 'workspace046 default046 gain046 calibrated046 counts046 forwarded046'
if not any(os.environ.get(f'MFV_BASELINE_0{v}') == '1' for v in range(32, 47)):
    groups['scripts047'] = 'sorted047 order047 rows047 rowOrder047 matches047 lengths047 positions047'
if not any(os.environ.get(f'MFV_BASELINE_0{v}') == '1' for v in range(32, 49)):
    groups['feedback055'] = 'Y055 X055'
    groups['spectral055'] = 'a055 b055 c055 d055'
    groups['feedback054'] = 'low054 high054 spec054 disc054'
    groups['scripts054'] = 'mask054 same054 transformed054 numeric054'
    groups['loops053'] = 'static053 return053 response053 chain053'
    groups['scripts053'] = 'kinds053 lengths053 matches053 values053'
    groups['scripts052'] = 'nested052 series052 cells052 flags052 bins052 recover052 sv052'
    groups['scripts051'] = 'fields051 prefix051 suffix051 types051'
    groups['scripts050'] = 'split050 join050 values050 label050 cell050'
    groups['scripts049'] = 'concat049 cells049 fields049 runs049 raw049 ws049 delims049'
results = {}

def compare(name, expected, actual):
    x, y = np.asarray(expected), np.asarray(actual)
    assert x.shape == y.shape, (name, x.shape, y.shape)
    assert x.size and np.isfinite(x).all() and np.isfinite(y).all(), name
    diff = np.abs(x - y)
    results[name] = dict(shape=list(x.shape), count=int(x.size), maxAbs=float(diff.max()),
                         passed=bool(np.all(diff <= 2e-9 + 2e-7*np.abs(x))))
    print(f"{name:24s} {x.size:6d} values   max abs error {diff.max():.6g}   {results[name]['passed']}")

def main():
    with tempfile.TemporaryDirectory() as tmp:
        command = [cli]
        if 'MFV_VSIX' in os.environ:
            with zipfile.ZipFile(os.environ['MFV_VSIX']) as package:
                names = ['worker.js', 'mfv_core.wasm']
                if os.environ.get('MFV_EXPECT') in ('native','auto'):
                    names.append('mfv-worker.exe' if os.name == 'nt' else 'mfv-worker')
                for name in names:
                    (Path(tmp)/name).write_bytes(package.read('extension/out/'+name))
                    if name.startswith('mfv-worker'):
                        (Path(tmp)/name).chmod(0o700)
            command = ['node',here/'worker.cjs',Path(tmp)/'worker.js']
        def run(*args):
            return subprocess.check_output([*command,*args], timeout=30)

        for group, names in groups.items():
            dest = Path(tmp) / (group+'.mat')
            scripts = Path(os.environ.get('MFV_FORMATTED_SCRIPTS', here))
            run('run', scripts/(group+'.m'), '--save', dest)
            actual = loadmat(dest)
            expected = loadmat(refs/dest.name, variable_names=names.split())
            for key in names.split():
                compare(group+'.'+key,expected[key],actual[key])
        reference = loadmat(refs/'simulation.mat')
        sim = json.loads(run('simulate', refs/'mfv_decay.slx', '2', '0.01'))
        assert len(sim['traces']) == 1
        compare('simulink.time',reference['gridTime'],np.array(sim['time'])[:,None])
        compare('simulink.signal',reference['recorded'],np.array(sim['traces'][0]['values'])[:,None])
        for name, key, case, duration in [
            ('deadzone','band','simulink.deadzone','2'),
            ('diode','voltage','simscape.diode','0.2'),
            ('reverse','voltage','simscape.reverse','0.2'),
            ('limits','limited','simulink.dynamic','2'),
            ('pulse','pulses','simulink.pulse','2'),
            ('kilovolts','voltage','simscape.kilovolts','0.2'),
            ('divider','voltage','simscape.voltage','0.2'),
            ('ramp','rampArea','simulink.ramp','2'),
            ('ac','voltage','simscape.ac','0.2'),
            ('millivolts','voltage','simscape.millivolts','0.2'),
        ]:
            expected = loadmat(refs/(name+'_output.mat'))[key]
            result = json.loads(run('simulate', refs/('mfv_'+name+'.slx'),duration,'0.01'))
            assert len(result['traces']) == 1
            compare(case, expected, np.array(result['traces'][0]['values'])[:,None])
    print(f"{sum(v['passed'] for v in results.values())}/{len(results)} outputs, {sum(v['count'] for v in results.values())} elements")
    if not all(v['passed'] for v in results.values()):
        raise SystemExit('Numerical differences outside tolerance')

if __name__ == '__main__':
    try:
        main()
    finally:
        Path(os.environ.get('MFV_REPORT','comparison.json')).write_text(json.dumps(results,indent=2)+'\n', encoding='utf8')
