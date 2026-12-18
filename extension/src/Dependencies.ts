// Static hints only. A matching API name is not proof of a license requirement.
const catalog:Record<string,string>={
    'Control System Toolbox':'tf ss zpk pid bode nyquist margin step impulse lsim c2d d2c feedback rlocus dcgain freqresp ctrb obsv lqr place care tfdata ssdata',
    'Signal Processing Toolbox':'butter fir1 filtfilt spectrogram periodogram pwelch freqz hann hamming blackman xcorr findpeaks resample lowpass highpass bandpass designfilt',
    'DSP System Toolbox':'dsp.FIRFilter dsp.FFT dsp.IFFT dsp.SpectrumAnalyzer',
    'Image Processing Toolbox':'imresize imfilter imgaussfilt medfilt2 imshow imbinarize graythresh imrotate regionprops imadjust edge bwlabel imcomplement',
    'Optimization Toolbox':'fsolve fmincon fminunc linprog quadprog intlinprog lsqnonlin lsqcurvefit optimoptions',
    'Statistics and Machine Learning Toolbox':'fitlm fitcsvm fitctree fitcensemble kmeans pca normcdf normpdf ttest mvnrnd',
    'Symbolic Math Toolbox':'sym syms vpa simplify dsolve matlabFunction',
    'Communications Toolbox':'awgn qammod qamdemod pskmod pskdemod comm.AWGNChannel',
    'Robotics System Toolbox':'rigidBodyTree rigidBody importrobot inverseKinematics showdetails',
    'System Identification Toolbox':'iddata tfest ssest arx n4sid compare',
    'Curve Fitting Toolbox':'fittype fit fitoptions prepareCurveData',
    'Parallel Computing Toolbox':'gpuArray parpool gcp parfeval',
    'Simulink':'sim open_system load_system save_system close_system new_system add_block add_line find_system set_param get_param Simulink.SimulationInput',
    'Simscape':'ssc_build ssc_new simscape.Value'
}
const products=new Map<string,string>()
for(const [tool,names] of Object.entries(catalog))for(const name of names.split(' '))products.set(name,tool)

export class Dependencies {
    private calls=new Set<string>()
    truncated=false
    constructor(private fr:boolean){}
    observe(file:string,name:string,available:boolean,path?:string){
        const product=products.get(name)
        if(!product&&!path)return
        if(this.calls.size>=1000){this.truncated=true;return}
        const status=available?(this.fr?'catalogue partiel':'partial catalog'):(this.fr?'à vérifier':'review')
        const detail=path?name+' → '+path:product+' · '+name+' · '+status
        this.calls.add(file+' · '+detail)
    }
    summary(){
        if(!this.calls.size)return []
        const note=this.fr?
            'Dépendances possibles par fichier. Les noms de fonctions ne prouvent ni le besoin de licence ni la compatibilité des arguments.':
            'Possible dependencies by file. Function names cannot establish licensing requirements or argument compatibility.'
        return [note,...[...this.calls].sort()]
    }
}
