# Projets MATLAB publics · 0.72.0

Sur 1 000 dépôts inventoriés, 139 ont fait l’objet d’un essai ciblé. Parmi eux, 35 produisent au moins une sortie observable ou une valeur conforme. Aucun projet tiers complet n’est qualifié. Les essais utilisent les moteurs WebAssembly extraits des deux VSIX portables. Le [projet d’objets](objets-072.md) et les [parcours sous VS Code](interface-072.md) sont indépendants de cet échantillon.

| Contrôle | 0.71.0 | 0.72.0 | Interprétation |
|---|---:|---:|---|
| Scripts isolés | 63 / 419 | 63 / 419 | Sortie observable, sans contrôle exhaustif de sa justesse |
| Appels de fonctions | 44 / 52 | 44 / 52 | Valeurs vérifiées sur les entrées choisies dans 21 dépôts |
| Sondes de signatures | 57 | 57 | Même décision pour chaque sonde |

Les statuts sont identiques ligne à ligne. Parmi les 356 scripts sans sortie qualifiée, 265 demandent une dépendance absente ou une opération non prise en charge, 43 signalent une erreur de syntaxe ou de validité, 43 une autre erreur, deux atteignent une limite, deux ne donnent que du texte et un échoue sur les données ou les dimensions. Un échec isolé peut venir de l’absence de contexte du projet.

Les huit appels en erreur concernent `tls`, `SigmaPoints`, `delta_disk_neighbors`, `get_torque`, `zeropad`, `LGR_nodes`, `lagrange_poly`, `isqrt32`. Les valeurs attendues de ce banc sont distinctes des [grilles MATLAB R2025b](six-072.md).

Les révisions et empreintes des fichiers testés sont conservées dans projects-072.zip, avec les commandes de reproduction et les résultats des deux versions. Le rapport interactif projets-072.html permet de filtrer les résultats et d’exporter les sélections. Les sources tierces ne sont pas redistribuées.

## Résultats par dépôt et révision

| Dépôt | Scripts avec sortie / essayés | Fonctions conformes / appels |
|---|---:|---:|
| [a2ray/transD_AEM](https://github.com/a2ray/transD_AEM/tree/d2fe084ab5be56c1e8fa04c98258029518d0aaeb) | 0 / 1 | — |
| [adikhosla/mturkMatlab](https://github.com/adikhosla/mturkMatlab/tree/4e933ce4c785ca0edf2225dabc687c415df9e4af) | 0 / 1 | — |
| [alandominguezmontero/rotordynamics](https://github.com/alandominguezmontero/rotordynamics/tree/af8c9f148a3c233de5ea44a66f99368050543c03) | 3 / 4 | 0 / 1 |
| [alexanderlerch/ACA-Code](https://github.com/alexanderlerch/ACA-Code/tree/9874ce88bb719c2c2d16bc19dccb47e23b80be03) | 0 / 1 | 4 / 4 |
| [aloisiohks/A123_26650_ExtendedKalmanFilter_EKF](https://github.com/aloisiohks/A123_26650_ExtendedKalmanFilter_EKF/tree/951df66e31c996a64ade00232872623c8777c908) | — | 1 / 1 |
| [Alyssonmach/calculo-numerico](https://github.com/Alyssonmach/calculo-numerico/tree/8186029832673c781740b20f8dd90065139ee365) | 0 / 1 | — |
| [AmoliR/rank1-svd-update](https://github.com/AmoliR/rank1-svd-update/tree/04de3cfd2eb9f3ff833d946570766243f9983282) | 0 / 1 | — |
| [anton-dudarev/power-query](https://github.com/anton-dudarev/power-query/tree/008fcd20cf8229f85348f1f26802029d52b9fa7b) | 0 / 16 | — |
| [aparek/LowRankMatrix_ImageDenoising](https://github.com/aparek/LowRankMatrix_ImageDenoising/tree/bf0b844ae4346df667a76b0c14fc02708d07a33c) | — | 1 / 1 |
| [arvin2079/PSO-on-TSP-in-matlab](https://github.com/arvin2079/PSO-on-TSP-in-matlab/tree/dea307c2a25d71312cb93007d14c54bec4d62ccb) | 0 / 1 | — |
| [AsaqeLee/NOMA](https://github.com/AsaqeLee/NOMA/tree/096ff6311f575feb0e409f9b5a47deacacd036e2) | 0 / 1 | — |
| [baddoo/piDMD](https://github.com/baddoo/piDMD/tree/743d8cbc5267799ed9f32145e2b5854f07960a20) | 0 / 1 | 2 / 3 |
| [bewimm/kinodynamic_rrt_star](https://github.com/bewimm/kinodynamic_rrt_star/tree/158857656224e99bd4009de52b66057c0ee5a641) | 1 / 1 | — |
| [BookIndRandSamplingMethods/code](https://github.com/BookIndRandSamplingMethods/code/tree/d8f003622017278a8db6c890b3a48853f978564b) | 0 / 3 | — |
| [boranzhao/robust_ccm_tube](https://github.com/boranzhao/robust_ccm_tube/tree/f28723f44773d71ddffaf5e46381cd7476811d43) | 0 / 2 | — |
| [caesarcai/AccAltProj_for_RPCA](https://github.com/caesarcai/AccAltProj_for_RPCA/tree/4ee256f66aab1aeae21ca0201ad92d66975f6206) | 0 / 1 | — |
| [cdoersch/contextprediction](https://github.com/cdoersch/contextprediction/tree/c1ab527e6a0b1923c458e3b6ff144a395ac5b68e) | 0 / 1 | — |
| [ChangjingLiu/Data_Fusion_Course](https://github.com/ChangjingLiu/Data_Fusion_Course/tree/d310f2b12b8dd9cb2fb0e7deaa8278fe40661e06) | 1 / 4 | 2 / 2 |
| [changxuding/Proportionate_Adaptive_Filter_AEC](https://github.com/changxuding/Proportionate_Adaptive_Filter_AEC/tree/77efe7ccd498e2d4a7c117ff35485d9e4a23b1be) | 0 / 1 | — |
| [CMU-MBL/IMUVisionBiomechanics](https://github.com/CMU-MBL/IMUVisionBiomechanics/tree/69ca1fe49ecdf5473481045f791799715775e5ce) | 1 / 6 | — |
| [DaiLuyaoME/Auto-tuning-of-model-based-feedforward-controller-in-ultraprecision-motion-systems](https://github.com/DaiLuyaoME/Auto-tuning-of-model-based-feedforward-controller-in-ultraprecision-motion-systems/tree/05efbdbd0e853b2d2ef3a15581306367d41388a3) | 0 / 4 | — |
| [DaiLuyaoME/disturbanceFittingSimulink](https://github.com/DaiLuyaoME/disturbanceFittingSimulink/tree/7912a3d1250035cff12cf9a2fa889d5a517c74f1) | 0 / 8 | — |
| [daviddmc/numerical-analysis-toolbox](https://github.com/daviddmc/numerical-analysis-toolbox/tree/aa17a3913143446a7edb12dfbe5a92705ca7ac6f) | 0 / 1 | 7 / 7 |
| [dazedsheep/FEMHelmholtzSolver](https://github.com/dazedsheep/FEMHelmholtzSolver/tree/45be516266626d52f06fd4f81dd1d70fb683f555) | — | 1 / 1 |
| [decatur/ansatz27](https://github.com/decatur/ansatz27/tree/d21f61d9755abb797c053d3e4118cae2d59bf5dd) | 40 / 73 | — |
| [dgoodwin208/Registration](https://github.com/dgoodwin208/Registration/tree/35edee641f59e717d7a733b1cccc772c3d6b5086) | 0 / 1 | — |
| [em22ad/CSI-Fingerprint-Indoor-Localization](https://github.com/em22ad/CSI-Fingerprint-Indoor-Localization/tree/90aff4ac22ae1417a098bd65349234586a8d1737) | 0 / 2 | — |
| [fergarciadlc/FFT-conv-decv](https://github.com/fergarciadlc/FFT-conv-decv/tree/fee5dc6cfc42e29bb94465803c92a9de555947b3) | 0 / 1 | — |
| [FlorianTseng/OFDR-DeskewFilter-Simulation](https://github.com/FlorianTseng/OFDR-DeskewFilter-Simulation/tree/f22b4a6b9bf2ad1d3803e1122b840b15c4d28e14) | 1 / 6 | — |
| [FrancescoRegazzoni/model-learning](https://github.com/FrancescoRegazzoni/model-learning/tree/88998825275cc2823dba39c7c8ca4d017bd40586) | 0 / 6 | — |
| [gajduk/link-prediction-with-supervised-random-walks](https://github.com/gajduk/link-prediction-with-supervised-random-walks/tree/d22a109c64d2129759b1d3144ddf27e584e073ac) | 0 / 1 | — |
| [geospace-code/matlab-rinex-reader](https://github.com/geospace-code/matlab-rinex-reader/tree/f0fd483b91e3c5897632c6710be5edb8710a9914) | 0 / 2 | — |
| [gfxdisp/stelaCSF](https://github.com/gfxdisp/stelaCSF/tree/052b15e7ace33d5bacc30cc346be1dd91b2d5ef7) | 0 / 1 | — |
| [giangtle/heat2cool](https://github.com/giangtle/heat2cool/tree/54db4c3f7c2e085718b2ee4e00b50a9966687043) | — | 1 / 1 |
| [GKalliatakis/Fourier-Analysis-Digital-Images](https://github.com/GKalliatakis/Fourier-Analysis-Digital-Images/tree/53849ec7170953be09ff95704cb3fba5ef9d6af2) | — | 1 / 1 |
| [gtfactslab/Banks_ICRA_2021](https://github.com/gtfactslab/Banks_ICRA_2021/tree/af9f5d041ae1af4e084b24dd476b73b96667f3ca) | 1 / 2 | — |
| [hari-govind/DSP-Lab](https://github.com/hari-govind/DSP-Lab/tree/20c04b8c685036d568ec123c9b717fc1a05d66b5) | 3 / 8 | — |
| [HarveyLab/Acquisition2P_class](https://github.com/HarveyLab/Acquisition2P_class/tree/a366a2af6741a8e552b3ce10a32dd7134ae78dbd) | 0 / 1 | — |
| [HauLiang/Acoustic-Beamforming-Advanced](https://github.com/HauLiang/Acoustic-Beamforming-Advanced/tree/03ae6de96e0627ec03654eb8afa4826f4894895f) | — | 0 / 1 |
| [hfawzi/cvxquad](https://github.com/hfawzi/cvxquad/tree/711e565ca7ab1deaa158608d784fbcb61de3a5b2) | 0 / 2 | — |
| [hli2020/zoom_network](https://github.com/hli2020/zoom_network/tree/a59f1c6b14cdbcf6124692bde4315ee8ab8bc961) | 0 / 1 | — |
| [hovo/DSP-DTFT](https://github.com/hovo/DSP-DTFT/tree/9dcc6a639a8cfd86aa25b4629a9e9197c0d13a82) | 0 / 12 | — |
| [hsc1993/kMC-DD-HEA-edge-dislocation](https://github.com/hsc1993/kMC-DD-HEA-edge-dislocation/tree/d0ebf61db8200de9c6d6bac2e3a7d55243e7007b) | 0 / 1 | — |
| [integrableFluid/iFluidMatlab](https://github.com/integrableFluid/iFluidMatlab/tree/7bf71b231b631805b6d56cf42bdf82c5be743e52) | 0 / 1 | — |
| [jackmaxg/FPGA_FOC_hardware](https://github.com/jackmaxg/FPGA_FOC_hardware/tree/3bf845ea6468ce47e75a3d01b520a177ad0113f5) | 0 / 1 | — |
| [JcZou/matlab_quadsim](https://github.com/JcZou/matlab_quadsim/tree/b660293968141449345c0074e1e4ed80e9cf1b58) | 1 / 6 | 5 / 6 |
| [jgillis/simscape2casadi](https://github.com/jgillis/simscape2casadi/tree/e6e3899539ee370e49d37f1e25cda88cce3c2717) | 5 / 5 | — |
| [jirimilos/802.11ah-af-phy-sim](https://github.com/jirimilos/802.11ah-af-phy-sim/tree/0270e8ca191b1c65ae549131644fb27d4c7d0897) | 0 / 1 | — |
| [jishnurajendran/Numerical-analysis](https://github.com/jishnurajendran/Numerical-analysis/tree/31a6840fdad9687c37d69a472528ea9da36ce216) | — | 0 / 1 |
| [jkirkby3/PROJ_Option_Pricing_Matlab](https://github.com/jkirkby3/PROJ_Option_Pricing_Matlab/tree/8fd82b2567dfeb76a6f74cc579005d8999736179) | 0 / 2 | — |
| [jluttine/matlab](https://github.com/jluttine/matlab/tree/63406c7782b0869948f06e1dbc594460c165d24e) | 0 / 1 | — |
| [jmxpearson/matlab-neurobio](https://github.com/jmxpearson/matlab-neurobio/tree/a76dd8685291aaf3bbb57df7f5c4b79b099df5e4) | 0 / 2 | — |
| [joao-semedo/communication-subspace](https://github.com/joao-semedo/communication-subspace/tree/fd0e408ba2244d9369bda59f326480386c770e5c) | 0 / 1 | — |
| [JohnJohnZhou/mmWave-Tensor-Channel-Estimation](https://github.com/JohnJohnZhou/mmWave-Tensor-Channel-Estimation/tree/cc8106f1f9b99ff0664c787ebb1c4961e19a7a8a) | 0 / 3 | — |
| [jrmout/lpv-em](https://github.com/jrmout/lpv-em/tree/13445927e534e33884727f063aae313f001bd143) | 0 / 2 | — |
| [k-lak/cascade_extended_state_observer](https://github.com/k-lak/cascade_extended_state_observer/tree/13a3cf21eb3215a99d7b0710079ce193d7f311c5) | 0 / 1 | — |
| [kakearney/boundedline-pkg](https://github.com/kakearney/boundedline-pkg/tree/1e5a7067098ad7ce32887e2ff7bd673bce2f0eae) | 0 / 2 | — |
| [KamitaniLab/GenericObjectDecoding](https://github.com/KamitaniLab/GenericObjectDecoding/tree/b0cecdc962e392d2d7c7eabee7eee6c95db516c4) | 0 / 1 | — |
| [kickooyoo/MRI_reconstruction_tools](https://github.com/kickooyoo/MRI_reconstruction_tools/tree/4ecaa30abd8a35340ec932492ad5dae2b6968522) | 0 / 1 | — |
| [konovalenko-iitp/proLab](https://github.com/konovalenko-iitp/proLab/tree/74000f79551ed79c995b15e966f36aa5e21f263e) | 0 / 2 | — |
| [kul-optec/risk-averse](https://github.com/kul-optec/risk-averse/tree/778f84d6e05eb4898b20aa9a33589f0f1dbf68b5) | 0 / 5 | — |
| [LaurentNevou/LaserDiode_Gain](https://github.com/LaurentNevou/LaserDiode_Gain/tree/1a146b1eec5b025dccaa1bbb5070ee356a93dee2) | 0 / 1 | — |
| [LaurentNevou/Light_WaveGuide2D](https://github.com/LaurentNevou/Light_WaveGuide2D/tree/0601635d0577c96c031e7cdac4e58eda71a5d299) | 0 / 2 | — |
| [LaurentNevou/Q_Schrodinger2D_demo](https://github.com/LaurentNevou/Q_Schrodinger2D_demo/tree/53a8a26f65b64c4950b5191d24b2fe889e1832d8) | 0 / 3 | — |
| [Lcrypto/Simple-platform-to-Study-5G-LDPC-codes-and-decoders](https://github.com/Lcrypto/Simple-platform-to-Study-5G-LDPC-codes-and-decoders/tree/2fde4c43bae04c0d8397b3e7e46eaa6070e16b3c) | 0 / 2 | — |
| [LenKerr/matlab-tsp-ga](https://github.com/LenKerr/matlab-tsp-ga/tree/3be93cb3130526fe91d4ee7f6190877318db8bfe) | 0 / 2 | — |
| [LoveDaisy/ColorScienceUtils](https://github.com/LoveDaisy/ColorScienceUtils/tree/eeb2dccb2bc2324e642f4ea6ab0f0e96cd4fb51e) | 0 / 2 | — |
| [luwin1127/direct-method-for-optimal-control](https://github.com/luwin1127/direct-method-for-optimal-control/tree/84ca7f29e5f54de0461191da81589a0d3e12446a) | — | 0 / 1 |
| [maestro-project/maestro](https://github.com/maestro-project/maestro/tree/4eb08d17c87caf1ee3f3a351b10eb9b8ef70dd87) | 0 / 12 | — |
| [mahdieslaminet/lorawan-shabake-mokhaberat](https://github.com/mahdieslaminet/lorawan-shabake-mokhaberat/tree/f9df461f2d245e76f2a003a1f551769482cd7aef) | 0 / 1 | — |
| [malihamza/3dReconstruction](https://github.com/malihamza/3dReconstruction/tree/ccfe720b112b596d0e6b72ca100a3a10052f566e) | 0 / 2 | — |
| [MatthewPeterKelly/RangerSimulation](https://github.com/MatthewPeterKelly/RangerSimulation/tree/4243b9e635f644e01f44de984aacd95228fb1c16) | 0 / 2 | — |
| [matthewzhenggong/flight_qualities](https://github.com/matthewzhenggong/flight_qualities/tree/61247b35aaaa54424dff88d174849e707b7bb933) | 1 / 1 | — |
| [MelWe/rfw](https://github.com/MelWe/rfw/tree/25e751108e29ee4c04d046cbbcfcd4e8a7e36641) | 0 / 1 | — |
| [mhlabCodingTeam/SegEM](https://github.com/mhlabCodingTeam/SegEM/tree/a61ff23875ef36cf6c851ae3112cbdc640ece43f) | 0 / 1 | — |
| [MingzheLi-econ/RMTcode](https://github.com/MingzheLi-econ/RMTcode/tree/5bc4e734b19303af4c2ef862864a880cf3b44c91) | 1 / 12 | — |
| [MinjieWan/Infrared-image-enhancement-using-adaptive-histogram-partition-and-brightness-correction](https://github.com/MinjieWan/Infrared-image-enhancement-using-adaptive-histogram-partition-and-brightness-correction/tree/d6f7646d040ffbf9535c2c5ae810a5b24b465e25) | — | 1 / 1 |
| [mnansary/matSSTMMC](https://github.com/mnansary/matSSTMMC/tree/26b2b1dd7ec72cfffba081ab6a061ad9c17050ce) | 0 / 1 | — |
| [mofii/mofi_tools](https://github.com/mofii/mofi_tools/tree/19a046a153becaed443963e5f5e86f95b508799b) | 0 / 26 | — |
| [morriswmz/doa-tools](https://github.com/morriswmz/doa-tools/tree/76c1cb7f365615d719fbb050c7ea52b616a28c33) | 0 / 2 | — |
| [Mostafa-sh/numerical-methods](https://github.com/Mostafa-sh/numerical-methods/tree/2886e31b312e2369b81bcccc0863acd31adac0d2) | 0 / 1 | 2 / 2 |
| [mpariente/pystoi](https://github.com/mpariente/pystoi/tree/74872b000753a7a42ff51aa0868af8c82c7f9053) | — | 2 / 2 |
| [mriphysics/complexSVDShrinkageDWI](https://github.com/mriphysics/complexSVDShrinkageDWI/tree/79ef302718378a6030fe70c610e0d9525a2ff3bb) | 1 / 4 | — |
| [nikhilbhanu/fast-convolution](https://github.com/nikhilbhanu/fast-convolution/tree/04742b584f29daf34afd96bd8836291b2bf48c56) | 0 / 1 | — |
| [ohmdsp/LFM-Waveforms](https://github.com/ohmdsp/LFM-Waveforms/tree/ed93021d60c7b00186810f7b10b2e5f679639118) | 0 / 1 | — |
| [open-source-modelling/insurance_matlab](https://github.com/open-source-modelling/insurance_matlab/tree/97dc2165e75252089791d05756345d9c9a32d2c0) | 0 / 1 | — |
| [OsmanMalik/tr-als-sampled](https://github.com/OsmanMalik/tr-als-sampled/tree/7f536d3795f7c3436b1338c9e2c650f4b0667eff) | 0 / 1 | — |
| [ostrodmit/AdaFilter](https://github.com/ostrodmit/AdaFilter/tree/5f671af0d93ab79bf2984dc42bd72213dfc50d02) | 0 / 2 | — |
| [PacktPublishing/MATLAB-for-Machine-Learning](https://github.com/PacktPublishing/MATLAB-for-Machine-Learning/tree/d4b267dbdd58a26c2ae795ad853ec0aba8a5e325) | 0 / 1 | — |
| [PacktPublishing/Unleashing-Your-Data-with-Power-BI-Machine-Learning-and-OpenAI](https://github.com/PacktPublishing/Unleashing-Your-Data-with-Power-BI-Machine-Learning-and-OpenAI/tree/2450f02c31829019c1f01f583b8f11a52edd2c3f) | 0 / 1 | — |
| [pascal220/PMSM_Control](https://github.com/pascal220/PMSM_Control/tree/cb240eb35acf8238f7eb0b432dd0028dc9c25406) | 0 / 2 | 1 / 1 |
| [philbooks/Kalman-Filter-for-Beginners](https://github.com/philbooks/Kalman-Filter-for-Beginners/tree/1d97522ea4e4ae74ed8633e7f281c5a51861986d) | 0 / 1 | 5 / 6 |
| [phillipvu/radar_matlab](https://github.com/phillipvu/radar_matlab/tree/fad1cc6c32f1252b54fef61b430cc39552e9979a) | 0 / 3 | — |
| [phmferreira/project_ST_OS_ELMK](https://github.com/phmferreira/project_ST_OS_ELMK/tree/ec881962e610ad82bdb5455015b8702422e4bcfb) | 0 / 2 | — |
| [polossk/ezpde-solver](https://github.com/polossk/ezpde-solver/tree/3c81198d1a0d7de33497044a606747892c7abba0) | 0 / 1 | 1 / 1 |
| [PRML/PRMLT](https://github.com/PRML/PRMLT/tree/baac49f643db6b39e75307d3b21307b32b29a7a9) | 0 / 35 | 2 / 2 |
| [radusqrt/numerical-methods](https://github.com/radusqrt/numerical-methods/tree/5b92a72c7eb2a3bea9ccddd90d0c309e5d70146f) | 0 / 3 | — |
| [rasmusbrandt/tvt2015_distributed_CSI_acquisition](https://github.com/rasmusbrandt/tvt2015_distributed_CSI_acquisition/tree/02f0fced7f10f0d53dcee84e0266ba244e6c8f80) | 0 / 12 | — |
| [rayhaan08/Hybrid-Genetic-Algorithm-with-Adaptive-Crossover-for-Path-Planning](https://github.com/rayhaan08/Hybrid-Genetic-Algorithm-with-Adaptive-Crossover-for-Path-Planning/tree/181d22581611f35e1b0a2351fc1f387b1a3e06dd) | 0 / 1 | — |
| [Rc-W024/SAR_Ship_detection_CFAR](https://github.com/Rc-W024/SAR_Ship_detection_CFAR/tree/f2e4a7794a708f9b0756c8e374897af0cbfc1b90) | 0 / 1 | — |
| [rmgarnett/mgp](https://github.com/rmgarnett/mgp/tree/d8afc3d445258df35579fd87d86c92a989f10628) | 0 / 1 | — |
| [robotarium/robotarium-matlab-simulator](https://github.com/robotarium/robotarium-matlab-simulator/tree/e574a3d9e8f3525997dca56ec180f895ed94f76c) | — | 0 / 1 |
| [RogerFrigola/VGPSSM](https://github.com/RogerFrigola/VGPSSM/tree/968d24ceb9652d64a737575e0cd6b285762a9ecd) | 0 / 1 | — |
| [rpng/lips](https://github.com/rpng/lips/tree/a97157e586b509c9c2e3e01e64e4347f36d0b63e) | 0 / 1 | — |
| [rsignell-usgs/RPSstuff](https://github.com/rsignell-usgs/RPSstuff/tree/da0d2c703ecc0fa83948da03b177036e87b47826) | 0 / 5 | — |
| [RuttonSarker/Detection-of-Bone-Fracture-Using-Image-Processing-in-MATLAB](https://github.com/RuttonSarker/Detection-of-Bone-Fracture-Using-Image-Processing-in-MATLAB/tree/68b204e1203cf427371bf1e9a97cdda3ff847108) | 0 / 1 | — |
| [rvlasveld/ICSS](https://github.com/rvlasveld/ICSS/tree/eb3be0ab7fd501e33160f969a8d1215232549c18) | 0 / 1 | — |
| [sai-bi/PersonReidentification](https://github.com/sai-bi/PersonReidentification/tree/c9834f0942440f0f7f72d98feaf85011926fc935) | 0 / 1 | — |
| [sangmin-park0/BoundaryTest](https://github.com/sangmin-park0/BoundaryTest/tree/520ae91e669af58c22710a6b7eb21efa93125bed) | 0 / 1 | — |
| [SergiosKar/Robotic-Arm](https://github.com/SergiosKar/Robotic-Arm/tree/a469e971963fc52fee63fee60dc750a631caa30d) | 0 / 4 | — |
| [shengwen-tw/quadrotor-lqr-simulator](https://github.com/shengwen-tw/quadrotor-lqr-simulator/tree/56709c38c135dff628f21e7d4266663fcbc826e6) | — | 1 / 1 |
| [simorxb/robotic-arm-2dof-mpc](https://github.com/simorxb/robotic-arm-2dof-mpc/tree/ad77c298a3f521aff284607bbf29f83fe276a324) | 1 / 1 | — |
| [simorxb/taycan-MPC](https://github.com/simorxb/taycan-MPC/tree/4a4eb3d6e5509793e12da2a46c8a4031192a316d) | 0 / 1 | — |
| [SiqiLiOcean/matFVCOM](https://github.com/SiqiLiOcean/matFVCOM/tree/c94b43c81503593e5a080c13adc564583748f467) | 0 / 5 | — |
| [slimgroup/WAVEFORM](https://github.com/slimgroup/WAVEFORM/tree/6dcc7baf59a1d7f83516c1bad35fe46a8c6e3ab0) | 0 / 3 | — |
| [sorooshafiee/WKF](https://github.com/sorooshafiee/WKF/tree/7dd2374e9919cfbf86bf99cc69df5c4cf8db226c) | 0 / 1 | — |
| [SpaceTeam/TDoA_Analysis](https://github.com/SpaceTeam/TDoA_Analysis/tree/2be02dd61734e07ba6bdb793a8459d7f44d152bb) | 0 / 1 | — |
| [StanfordASL/unbalanced-opf-toolkit](https://github.com/StanfordASL/unbalanced-opf-toolkit/tree/3712cc427d3741d093e484e54d60aa7d80aa2e2b) | 0 / 1 | — |
| [tatha04/Numerical-Renormalization-Group](https://github.com/tatha04/Numerical-Renormalization-Group/tree/f9edc696f26bad341617332f32d3672e92b9ce0d) | 0 / 5 | — |
| [tavildar/Polar](https://github.com/tavildar/Polar/tree/bf88c1a95500e75db094ea3ed4fcb824227ef594) | 0 / 1 | — |
| [terencetaothucb/data-driven-catalyst-prediction-for-LiS-batteries](https://github.com/terencetaothucb/data-driven-catalyst-prediction-for-LiS-batteries/tree/bb3b0336349709af4dd29e9846f24bfbf825a291) | 0 / 1 | — |
| [thanhtbt/ATT-miss](https://github.com/thanhtbt/ATT-miss/tree/4fa928335f778022d251223eaf303e5e3d0957ff) | 0 / 1 | — |
| [THREAD-3-2/RKMK_Commutator_free_integrators](https://github.com/THREAD-3-2/RKMK_Commutator_free_integrators/tree/bee926a7ce9d6e7b3ed7df1cf6ae10e31d302e6c) | 0 / 1 | — |
| [timonviola/PSDC](https://github.com/timonviola/PSDC/tree/eeddaf47288dd68cae09e7ea8ec375ea780a55c3) | 0 / 1 | — |
| [tmills/ihmm](https://github.com/tmills/ihmm/tree/57eed72c7c2293c75ec3bd055a99ce9bbfc1bb48) | 0 / 2 | — |
| [tohid-yousefi/Meta-Heuristics](https://github.com/tohid-yousefi/Meta-Heuristics/tree/b5ff240d9d32da19c31ed558cbdbf10fe14114f2) | 0 / 1 | — |
| [toppeMRI/PulseGEq](https://github.com/toppeMRI/PulseGEq/tree/7b995b88560cb3c64a4cd9ecdaafa681c6ea0a1e) | 1 / 2 | — |
| [twgr/probabilistic_matlab](https://github.com/twgr/probabilistic_matlab/tree/e0d971a8b006830ec2345f9739834dbcde9997c3) | 0 / 1 | — |
| [VahanaOpenSource/vahanaTradeStudy](https://github.com/VahanaOpenSource/vahanaTradeStudy/tree/35d2e0bb7d475783cbc85ec1ceb5dd6948a5696b) | 1 / 1 | — |
| [vharivinay/postprocessing-topopt](https://github.com/vharivinay/postprocessing-topopt/tree/580700777c84a30ed1c65b37d40f9a2f32552320) | 0 / 1 | — |
| [vibhor98/Image-Compressor](https://github.com/vibhor98/Image-Compressor/tree/f7d261d9c01f6054affb1bc5f676ad6d056a066f) | — | 2 / 2 |
| [vuanhtuan1012/determining-optical-flow](https://github.com/vuanhtuan1012/determining-optical-flow/tree/2000df4fed2e541989660d7aa6a2cb5ff56ac624) | — | 1 / 1 |
| [wjstewart/Spectral-Profile-Tracking](https://github.com/wjstewart/Spectral-Profile-Tracking/tree/cc091ef26ac44549c7ea86ed31dc4af01aca5464) | 0 / 1 | — |
| [xiangrufan/DFTfun_A_density_functional_theory_solver](https://github.com/xiangrufan/DFTfun_A_density_functional_theory_solver/tree/d892fbe7336e2a98dfbf7cc61279cef43a8af817) | 0 / 1 | — |
| [xyyeh/rigid_body_dynamics_matlab](https://github.com/xyyeh/rigid_body_dynamics_matlab/tree/0b1d22b342c4490de43feeadd552d2f0c7bf72f6) | — | 1 / 1 |
| [Yellowbooker/Standard-Coupling-Matrix-Synthesis-Code](https://github.com/Yellowbooker/Standard-Coupling-Matrix-Synthesis-Code/tree/16986fdf9082573e2eed7076e8abbf50da642d09) | 0 / 2 | — |
| [yifan-hou/pub-icra19-hybrid-control](https://github.com/yifan-hou/pub-icra19-hybrid-control/tree/75f42e98f85ea6483ce182767bc1ff7abe287b28) | 0 / 1 | — |
| [Zheng-Meng/Tracking-Control](https://github.com/Zheng-Meng/Tracking-Control/tree/eb907dd07979744a16caa99d22d5b7095dd55bba) | 0 / 2 | — |
| [zygmuntszpak/estimating-multiple-homographies-with-full-consistency-constraints](https://github.com/zygmuntszpak/estimating-multiple-homographies-with-full-consistency-constraints/tree/bec8bcb382807db95e19eff246c9c3a486c119c1) | 0 / 1 | — |
