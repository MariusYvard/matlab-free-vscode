% Débit journalier, en litres. Deux lectures sont manquantes.
day = 1:8;
flow = [4 7 NaN 2 5 NaN 3 6];
delivered = cumsum(flow, 'omitnan');
remaining = cumsum(flow, 'reverse', 'omitnan');
maximum = cummax(flow);
minimum = cummin(flow);
disp(delivered(end))
disp(remaining(1))
disp(maximum(end) - minimum(end))
subplot(2, 1, 1)
plot(day, delivered)
subplot(2, 1, 2)
plot(day, remaining)
