%% Étalonnage et intervalle de mesure
sonde = Capteur(1.05,0.2);
copie = sonde.regler(0.95);
t = 0:0.5:6;
signal = 2+sin(t);
mesures = sonde.mesurer(signal);
autres = copie.mesurer(signal);
err = 0.1+0.03*abs(cos(t));
errorbar(t,mesures,err,1.5*err)
title('Étalonnage du capteur')
xlabel('Temps (s)')
ylabel('Tension (V)')
