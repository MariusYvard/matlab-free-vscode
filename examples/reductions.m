% Deux capteurs, trois heures de mesure, deux journées.
% Chaque colonne représente une heure, chaque page une journée.
samples = [18 20 24; 20 NaN 23; 19 21 21; 19 22 24];
temperatures = reshape(samples', 3, 2, 2);
hourly = mean(temperatures, [2 3], 'omitmissing');
daily = mean(temperatures, [1 2], 'omitmissing');
hot = reshape(samples' > 23, 3, 2, 2);
alert = any(hot, [2 3]);
disp(hourly')
disp(reshape(daily, 1, 2))
disp(alert')
plot(1:3, hourly)
