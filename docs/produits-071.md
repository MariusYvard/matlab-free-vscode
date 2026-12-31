# Progression observable par rubrique MathWorks · 0.71

Le [relevé du 23 décembre](produits-062.md) sert d’index documentaire R2026b. Le contrôle numérique utilise MATLAB R2025b. Les deux versions peuvent différer. Le tableau rattache les preuves sur les noms simples aux 142 rubriques, sans attribuer une fonction à une toolbox sur son seul nom. Un tiret indique un index des blocs indisponible. Un zéro dans une colonne de preuve indique une absence de résultat documenté dans cette grille.

Les mêmes sondes passent de 413 à 420 noms positifs. Les sept gains sont bitand, bitcmp, bitget, bitor, bitset, bitshift, bitxor. Aucun ancien nom positif ne disparaît. Les [niveaux documentés](signatures-071.md) ajoutent aux sondes les preuves des deux grilles. C3 dénombre les noms associés à des contrats Rust, C4 ceux qui obtiennent au moins un accord sur une entrée contre MATLAB. C5 demande également des limites, erreurs et projets qualifiés. Les colonnes se recoupent.

¹ Parmi les 268 noms avec au moins un accord, 89 apparaissent dans une seule rubrique et 179 sont partagés. La colonne C4 propre ne retient que les premiers. 54 rubriques contiennent au moins un nom C4, toutes homonymies comprises. Le total C4 par rubrique surestime donc la diversité réelle. Un nom unique ne prouve toujours pas la prise en charge de ses options et surcharges.

Les [deux modèles réels](simulation-071.md) ont une preuve distincte. Un nom de fonction partagé avec Simulink ou Simscape ne valide aucun bloc. Les dénominateurs de la couverture intégrale par produit, par modèle et par signature restent inconnus. Le fichier produits-071.csv de la livraison reprend la table. Le catalogue permet de retrouver les appels par rubrique.

| Rubrique | Entrées blocs | C0 | C1 | Sonde 0.70 | Sonde 0.71 | C2 | C3 | C4 | C4 propre¹ | C5 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| MATLAB | — | 2832 | 337 | 280 | 287 | 287 | 187 | 218 | 61 | 0 |
| Simulink | 524 | 700 | 16 | 15 | 15 | 15 | 9 | 13 | 0 | 0 |
| 5G Toolbox | 1 | 234 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Aerospace Blockset | 220 | 17 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Aerospace Toolbox | — | 266 | 13 | 12 | 12 | 12 | 9 | 9 | 0 | 0 |
| Antenna Toolbox | — | 305 | 8 | 7 | 7 | 7 | 6 | 7 | 0 | 0 |
| Audio Toolbox | 88 | 303 | 2 | 1 | 1 | 1 | 0 | 0 | 0 | 0 |
| Automated Driving Toolbox | 38 | 653 | 10 | 8 | 8 | 8 | 5 | 5 | 0 | 0 |
| AUTOSAR Blockset | 30 | 73 | 1 | 1 | 1 | 1 | 1 | 1 | 0 | 0 |
| Bioinformatics Toolbox | — | 357 | 3 | 3 | 3 | 3 | 3 | 3 | 0 | 0 |
| Bluetooth Toolbox | 1 | 90 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| C2000 Microcontroller Blockset | 118 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Cloud Integrations | — | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Communications Toolbox | 189 | 319 | 10 | 9 | 9 | 9 | 6 | 6 | 0 | 0 |
| Computer Vision Toolbox | 62 | 503 | 12 | 11 | 11 | 11 | 8 | 8 | 0 | 0 |
| Control System Toolbox | 25 | 350 | 34 | 29 | 29 | 29 | 13 | 13 | 0 | 0 |
| Cross-product categories | HTTP 404 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Curve Fitting Toolbox | — | 86 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Data Acquisition Toolbox | 6 | 70 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Database Toolbox | — | 118 | 1 | 1 | 1 | 1 | 1 | 1 | 0 | 0 |
| Datafeed Toolbox | — | 112 | 1 | 1 | 1 | 1 | 0 | 0 | 0 | 0 |
| DDS Blockset | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Deep Learning HDL Toolbox | 5 | 36 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Deep Learning Toolbox | 79 | 712 | 3 | 3 | 3 | 3 | 2 | 3 | 0 | 0 |
| DO Qualification Kit (for DO-178) | — | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| DSP HDL Toolbox | 18 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| DSP System Toolbox | 225 | 281 | 8 | 6 | 6 | 6 | 1 | 1 | 0 | 0 |
| Econometrics Toolbox | — | 132 | 8 | 6 | 6 | 6 | 6 | 6 | 0 | 0 |
| Embedded Coder | 137 | 368 | 2 | 1 | 1 | 1 | 1 | 1 | 0 | 0 |
| Financial Instruments Toolbox | — | 550 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Financial Toolbox | — | 394 | 4 | 4 | 4 | 4 | 1 | 1 | 0 | 0 |
| Fixed-Point Designer | 57 | 305 | 83 | 73 | 80 | 80 | 50 | 70 | 0 | 0 |
| Fuzzy Logic Toolbox | 19 | 78 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Global Optimization Toolbox | — | 51 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| GPU Coder | 2 | 22 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| HDL Coder | 118 | 149 | 1 | 1 | 1 | 1 | 0 | 0 | 0 | 0 |
| HDL Verifier | 4 | 41 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| IEC Certification Kit (for ISO 26262 and IEC 61508) | — | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Image Acquisition Toolbox | 1 | 40 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Image Processing Toolbox | — | 931 | 18 | 15 | 15 | 15 | 5 | 5 | 0 | 0 |
| Industrial Communication Toolbox | 6 | 91 | 9 | 9 | 9 | 9 | 3 | 9 | 0 | 0 |
| Installation and Licensing | — | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Instrument Control Toolbox | 10 | 147 | 2 | 2 | 2 | 2 | 2 | 2 | 0 | 0 |
| LTE Toolbox | 1 | 275 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Mapping Toolbox | — | 540 | 17 | 13 | 13 | 13 | 8 | 10 | 0 | 0 |
| MATLAB and Simulink Online Courses | — | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| MATLAB Coder | 36 | 175 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| MATLAB Compiler | — | 79 | 3 | 1 | 1 | 1 | 0 | 1 | 0 | 0 |
| MATLAB Compiler SDK | — | 71 | 1 | 1 | 1 | 1 | 1 | 1 | 0 | 0 |
| MATLAB Copilot | — | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| MATLAB Grader | — | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| MATLAB Mobile | — | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| MATLAB Parallel Server | — | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| MATLAB Production Server | — | 33 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| MATLAB Report Generator | — | 65 | 2 | 1 | 1 | 1 | 1 | 1 | 0 | 0 |
| MATLAB Test | — | 17 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| MATLAB Web App Server | — | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Medical Imaging Toolbox | — | 171 | 6 | 5 | 5 | 5 | 0 | 0 | 0 | 0 |
| Mixed-Signal Blockset | 52 | 75 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Model Predictive Control Toolbox | 12 | 72 | 3 | 3 | 3 | 3 | 1 | 1 | 0 | 0 |
| Model-Based Calibration Toolbox | — | 139 | 2 | 2 | 2 | 2 | 2 | 2 | 0 | 0 |
| Motor Control Blockset | 103 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Navigation Toolbox | 11 | 470 | 11 | 10 | 10 | 10 | 5 | 5 | 0 | 0 |
| Optimization Toolbox | — | 69 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Parallel Computing Toolbox | — | 182 | 9 | 6 | 6 | 6 | 1 | 1 | 0 | 0 |
| Partial Differential Equation Toolbox | — | 207 | 2 | 2 | 2 | 2 | 0 | 2 | 0 | 0 |
| Phased Array System Toolbox | 82 | 174 | 2 | 1 | 1 | 1 | 0 | 0 | 0 | 0 |
| Point Cloud Toolbox | 2 | 233 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Polyspace Access | — | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Polyspace as You Code | — | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Polyspace Bug Finder | — | 246 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Polyspace Code Prover | — | 21 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Polyspace Copilot | — | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Polyspace Products for Ada | — | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Polyspace Test | — | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Powertrain Blockset | 65 | 57 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Predictive Maintenance Toolbox | — | 224 | 16 | 12 | 12 | 12 | 10 | 11 | 0 | 0 |
| Radar Toolbox | 31 | 324 | 10 | 9 | 9 | 9 | 5 | 5 | 0 | 0 |
| Raspberry Pi Blockset | 75 | 79 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Reinforcement Learning Toolbox | 2 | 162 | 2 | 2 | 2 | 2 | 0 | 0 | 0 | 0 |
| Requirements Toolbox | 2 | 208 | 1 | 1 | 1 | 1 | 1 | 1 | 0 | 0 |
| RF Blockset | 101 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| RF PCB Toolbox | — | 171 | 5 | 5 | 5 | 5 | 4 | 5 | 0 | 0 |
| RF Toolbox | — | 189 | 4 | 2 | 2 | 2 | 0 | 0 | 0 | 0 |
| Risk Management Toolbox | — | 112 | 1 | 1 | 1 | 1 | 1 | 1 | 0 | 0 |
| RoadRunner | — | 90 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| RoadRunner Scenario | — | 100 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Robotics System Toolbox | 60 | 289 | 9 | 8 | 8 | 8 | 5 | 5 | 0 | 0 |
| Robust Control Toolbox | 3 | 123 | 1 | 1 | 1 | 1 | 1 | 1 | 0 | 0 |
| ROS Toolbox | 37 | 235 | 9 | 8 | 8 | 8 | 5 | 5 | 0 | 0 |
| Satellite Communications Toolbox | 3 | 139 | 8 | 8 | 8 | 8 | 5 | 5 | 0 | 0 |
| Sensor Fusion and Tracking Toolbox | 20 | 478 | 10 | 8 | 8 | 8 | 5 | 5 | 0 | 0 |
| SerDes Toolbox | 19 | 44 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Signal Integrity Toolbox | 2 | 63 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Signal Processing Toolbox | — | 505 | 104 | 81 | 81 | 81 | 35 | 35 | 4 | 0 |
| SimBiology | — | 149 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| SimEvents | 29 | 57 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Simscape | 303 | 73 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Simscape Battery | 58 | 74 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Simscape Driveline | 101 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Simscape Electrical | 432 | 23 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Simscape Fluids | 227 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Simscape Multibody | 76 | 58 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Simscape Multibody Link | — | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Simulink 3D Animation | 36 | 84 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Simulink Check | — | 207 | 1 | 1 | 1 | 1 | 1 | 1 | 0 | 0 |
| Simulink Code Inspector | — | 37 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Simulink Coder | 142 | 139 | 1 | 1 | 1 | 1 | 1 | 1 | 0 | 0 |
| Simulink Compiler | — | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Simulink Control Design | 52 | 108 | 1 | 1 | 1 | 1 | 1 | 1 | 0 | 0 |
| Simulink Copilot | — | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Simulink Coverage | — | 47 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Simulink Design Optimization | 8 | 24 | 1 | 1 | 1 | 1 | 1 | 1 | 0 | 0 |
| Simulink Design Verifier | 10 | 25 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Simulink Desktop Real-Time | 20 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Simulink Fault Analyzer | 4 | 107 | 1 | 1 | 1 | 1 | 1 | 1 | 0 | 0 |
| Simulink FMU Builder | — | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Simulink PLC Coder | 52 | 13 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Simulink Real-Time | 86 | 187 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Simulink Report Generator | — | 25 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Simulink Test | 6 | 22 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Simulink Variant Manager | — | 34 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| SoC Blockset (for AMD) | 106 | 208 | 1 | 1 | 1 | 1 | 0 | 0 | 0 | 0 |
| Spreadsheet Link | — | 21 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Stateflow | 19 | 66 | 1 | 1 | 1 | 1 | 1 | 1 | 0 | 0 |
| Statistics and Machine Learning Toolbox | 39 | 961 | 93 | 73 | 73 | 73 | 38 | 46 | 22 | 0 |
| STM32 Microcontroller Blockset | 113 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Symbolic Math Toolbox | — | 375 | 114 | 113 | 113 | 113 | 98 | 104 | 2 | 0 |
| System Composer | 16 | 246 | 1 | 1 | 1 | 1 | 1 | 1 | 0 | 0 |
| System Identification Toolbox | 14 | 269 | 18 | 15 | 15 | 15 | 8 | 8 | 0 | 0 |
| Text Analytics Toolbox | — | 131 | 8 | 3 | 3 | 3 | 2 | 2 | 0 | 0 |
| ThingSpeak | — | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| UAV Toolbox | 81 | 222 | 10 | 8 | 8 | 8 | 5 | 5 | 0 | 0 |
| Vehicle Dynamics Blockset | 90 | 41 | 7 | 5 | 5 | 5 | 3 | 3 | 0 | 0 |
| Vehicle Network Toolbox | 31 | 112 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Vision HDL Toolbox | 37 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Visual Inspection Toolbox | — | 46 | 1 | 1 | 1 | 1 | 0 | 0 | 0 | 0 |
| Wavelet Toolbox | — | 367 | 13 | 13 | 13 | 13 | 10 | 10 | 0 | 0 |
| Wireless HDL Toolbox | 57 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Wireless Network Toolbox | — | 57 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Wireless Testbench | 2 | 57 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| WLAN Toolbox | 1 | 198 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
