# Présence des blocs dans les modèles de référence

L’[inventaire documentaire](blocs-065.md) conserve ses 4 952 lignes, y compris les extensions matérielles. Le [relevé enrichi](benchmark-blocs-066.json.gz) croise les intitulés avec les 25 archives SLX du [workflow MathWorks](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52516826499). Il distingue la présence dans un modèle, le chemin de code partiel et les autres entrées non évaluées. Les anciens liens de code pointent vers leur révision R3 et les tests locaux hérités sont historiques.

Le relevé extrait les éléments Block de system_root.xml et la dernière partie de SourceBlock pour les références de bibliothèque. Il normalise espaces et casse. Le produit à entrée unique du [modèle vectoriel](../test/parity/sim066.m) a été rattaché à [Product of Elements](https://www.mathworks.com/help/simulink/slref/productofelements.html). Les sous-systèmes ne sont pas développés dans ce décompte. Les chiffres après × sont les occurrences dans le modèle, préfixe mfv_ omis.

Les deux nouveaux modèles contiennent 27 intitulés distincts à la racine. Le banc [compare leurs sorties](simulation-066.md). La présence d'un composant dans un ensemble dont les valeurs concordent ne certifie pas son comportement isolé, toutes ses options ou la résolution générale des équations du modèle. En particulier, les objectifs de 300 blocs et 120 composants qualifiés individuellement restent ouverts.

| Produit | Intitulé documentaire | Modèles et occurrences |
|---|---|---|
| simscape | [Controlled Voltage Source](https://www.mathworks.com/help/simscape/ref/controlledvoltagesource.html) | joule061 × 1, joule062 × 1, joule063 × 2, joule064 × 2, joule065 × 3, thermal_sim066 × 3 |
| simscape | [Current Sensor](https://www.mathworks.com/help/simscape/ref/currentsensor.html) | joule060 × 1, joule061 × 1, joule062 × 1, joule063 × 3, joule064 × 5, joule065 × 6, thermal_sim066 × 6 |
| simscape | [Electrical Reference](https://www.mathworks.com/help/simscape/ref/electricalreference.html) | ac × 1, diode × 1, divider × 1, joule060 × 1, joule061 × 1, joule062 × 1, joule063 × 1, joule064 × 1, joule065 × 2, kilovolts × 1, millivolts × 1, reverse × 1, thermal_sim066 × 2 |
| simscape | [Heat Flow Rate Sensor](https://www.mathworks.com/help/simscape/ref/heatflowratesensor.html) | joule060 × 1, joule061 × 1, joule062 × 4, joule063 × 4, joule064 × 4, joule065 × 5, thermal_sim066 × 5 |
| simscape | [PS-Simulink Converter](https://www.mathworks.com/help/simscape/ref/pssimulinkconverter.html) | ac × 1, diode × 1, divider × 1, joule060 × 3, joule061 × 4, joule062 × 10, joule063 × 16, joule064 × 23, joule065 × 30, kilovolts × 1, millivolts × 1, reverse × 1, thermal_sim066 × 33 |
| simscape | [Simulink-PS Converter](https://www.mathworks.com/help/simscape/ref/simulinkpsconverter.html) | joule061 × 1, joule062 × 1, joule063 × 2, joule064 × 2, joule065 × 3, thermal_sim066 × 3 |
| simscape | [Solver Configuration](https://www.mathworks.com/help/simscape/ref/solverconfiguration.html) | ac × 1, diode × 1, divider × 1, joule060 × 1, joule061 × 1, joule062 × 1, joule063 × 1, joule064 × 1, joule065 × 2, kilovolts × 1, millivolts × 1, reverse × 1, thermal_sim066 × 2 |
| simscape | [Temperature Sensor](https://www.mathworks.com/help/simscape/ref/temperaturesensor.html) | joule060 × 1, joule061 × 2, joule062 × 4, joule063 × 6, joule064 × 8, joule065 × 11, thermal_sim066 × 14 |
| simscape | [Temperature Source](https://www.mathworks.com/help/simscape/ref/temperaturesource.html) | joule060 × 1, joule061 × 1, joule062 × 1, joule063 × 1, joule064 × 1, joule065 × 2, thermal_sim066 × 2 |
| simscape | [Thermal Mass](https://www.mathworks.com/help/simscape/ref/thermalmass.html) | joule061 × 1, joule062 × 2, joule063 × 2, joule064 × 2, joule065 × 3, thermal_sim066 × 3 |
| simscape | [Thermal Reference](https://www.mathworks.com/help/simscape/ref/thermalreference.html) | joule060 × 1, joule061 × 1, joule062 × 1, joule063 × 1, joule064 × 1, joule065 × 2, thermal_sim066 × 2 |
| simscape | [Thermal Resistance](https://www.mathworks.com/help/simscape/ref/thermalresistance.html) | joule060 × 1, joule061 × 2, joule062 × 6, joule063 × 10, joule064 × 15, joule065 × 18, thermal_sim066 × 23 |
| simscape | [Thermal Resistor](https://www.mathworks.com/help/simscape/ref/thermalresistor.html) | joule060 × 1, joule061 × 1, joule062 × 1, joule063 × 3, joule064 × 5, joule065 × 7, thermal_sim066 × 7 |
| simscape | [Voltage Sensor](https://www.mathworks.com/help/simscape/ref/voltagesensor.html) | ac × 1, diode × 1, divider × 1, joule062 × 1, joule063 × 3, joule064 × 5, joule065 × 7, kilovolts × 1, millivolts × 1, reverse × 1, thermal_sim066 × 7 |
| simulink | [Bias](https://www.mathworks.com/help/simulink/slref/bias.html) | sim066 × 1 |
| simulink | [Constant](https://www.mathworks.com/help/simulink/slref/constant.html) | decay × 1, events065 × 1, filter061 × 2, filter062 × 3, limits × 2, sim066 × 1 |
| simulink | [Demux](https://www.mathworks.com/help/simulink/slref/demux.html) | sim066 × 2 |
| simulink | [Detect Change](https://www.mathworks.com/help/simulink/slref/detectchange.html) | events065 × 1, sim066 × 1 |
| simulink | [Dot Product](https://www.mathworks.com/help/simulink/slref/dotproduct.html) | sim066 × 1 |
| simulink | [Gain](https://www.mathworks.com/help/simulink/slref/gain.html) | sim066 × 1 |
| simulink | [MinMax](https://www.mathworks.com/help/simulink/slref/minmax.html) | sim066 × 1 |
| simulink | [Mux](https://www.mathworks.com/help/simulink/slref/mux.html) | filter062 × 2, sim066 × 1 |
| simulink | [Outport](https://www.mathworks.com/help/simulink/slref/outport.html) | ac × 1, diode × 1, divider × 1, events065 × 13, filter060 × 2, filter061 × 1, filter062 × 1, filter063 × 2, filter064 × 2, joule060 × 3, joule061 × 4, joule062 × 10, joule063 × 16, joule064 × 24, joule065 × 31, kilovolts × 1, millivolts × 1, reverse × 1, sim066 × 10, thermal_sim066 × 34 |
| simulink | [Product of Elements](https://www.mathworks.com/help/simulink/slref/productofelements.html) | sim066 × 1 |
| simulink | [Step](https://www.mathworks.com/help/simulink/slref/step.html) | events065 × 17, filter060 × 1, filter061 × 2, filter062 × 4, filter063 × 4, filter064 × 20, joule061 × 1, joule062 × 1, joule063 × 2, joule064 × 2, joule065 × 2, sim066 × 4, thermal_sim066 × 2 |
| simulink | [Sum](https://www.mathworks.com/help/simulink/slref/sum.html) | events065 × 1, filter064 × 3, sim066 × 3 |
| simulink | [Unit Delay](https://www.mathworks.com/help/simulink/slref/unitdelay.html) | sim066 × 1 |
| simscape | [AC Voltage Source](https://www.mathworks.com/help/simscape/ref/acvoltagesource.html) | ac × 1, kilovolts × 1 |
| simscape | [DC Voltage Source](https://www.mathworks.com/help/simscape/ref/dcvoltagesource.html) | diode × 1, divider × 1, joule060 × 1, millivolts × 1, reverse × 1 |
| simscape | [Diode](https://www.mathworks.com/help/simscape/ref/diode.html) | diode × 1 |
| simscape | [Resistor](https://www.mathworks.com/help/simscape/ref/resistor.html) | ac × 2, diode × 1, divider × 2, kilovolts × 2, millivolts × 2, reverse × 2 |
| simulink | [Clock](https://www.mathworks.com/help/simulink/slref/clock.html) | limits × 1 |
| simulink | [Compare To Zero](https://www.mathworks.com/help/simulink/slref/comparetozero.html) | events065 × 1 |
| simulink | [Coulomb and Viscous Friction](https://www.mathworks.com/help/simulink/slref/coulombandviscousfriction.html) | events065 × 1 |
| simulink | [Dead Zone](https://www.mathworks.com/help/simulink/slref/deadzone.html) | deadzone × 1 |
| simulink | [Detect Decrease](https://www.mathworks.com/help/simulink/slref/detectdecrease.html) | events065 × 1 |
| simulink | [Detect Fall Negative](https://www.mathworks.com/help/simulink/slref/detectfallnegative.html) | events065 × 1 |
| simulink | [Detect Fall Nonpositive](https://www.mathworks.com/help/simulink/slref/detectfallnonpositive.html) | events065 × 1 |
| simulink | [Detect Increase](https://www.mathworks.com/help/simulink/slref/detectincrease.html) | events065 × 1 |
| simulink | [Detect Rise Nonnegative](https://www.mathworks.com/help/simulink/slref/detectrisenonnegative.html) | events065 × 1 |
| simulink | [Detect Rise Positive](https://www.mathworks.com/help/simulink/slref/detectrisepositive.html) | events065 × 1 |
| simulink | [Discrete Filter](https://www.mathworks.com/help/simulink/slref/discretefilter.html) | filter060 × 2, filter061 × 1, filter062 × 1, filter063 × 2 |
| simulink | [Integrator](https://www.mathworks.com/help/simulink/slref/integrator.html) | ramp × 1 |
| simulink | [Interval Test](https://www.mathworks.com/help/simulink/slref/intervaltest.html) | events065 × 1 |
| simulink | [Interval Test Dynamic](https://www.mathworks.com/help/simulink/slref/intervaltestdynamic.html) | events065 × 1 |
| simulink | [Polynomial](https://www.mathworks.com/help/simulink/slref/polynomial.html) | events065 × 1 |
| simulink | [Pulse Generator](https://www.mathworks.com/help/simulink/slref/pulsegenerator.html) | pulse × 1 |
| simulink | [Ramp](https://www.mathworks.com/help/simulink/slref/ramp.html) | deadzone × 1, ramp × 1 |
| simulink | [Saturation Dynamic](https://www.mathworks.com/help/simulink/slref/saturationdynamic.html) | limits × 1 |
| simulink | [Subsystem](https://www.mathworks.com/help/simulink/slref/subsystem.html) | filter064 × 1 |
| simulink | [To Workspace](https://www.mathworks.com/help/simulink/slref/toworkspace.html) | deadzone × 1, decay × 1, limits × 1, pulse × 1, ramp × 1 |
| simulink | [Transfer Fcn](https://www.mathworks.com/help/simulink/slref/transferfcn.html) | decay × 1 |
| simulink | [Wrap To Zero](https://www.mathworks.com/help/simulink/slref/wraptozero.html) | events065 × 1 |
