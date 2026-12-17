% Alignement des mesures d'un capteur retourné et décalé dans le temps.
% Une ligne par instant et une colonne par canal.
reference = reshape(1:24, 8, 3);
raw = circshift(fliplr(reference), 2, 1);
corrected = fliplr(circshift(raw, -2, 1));
disp(norm(corrected - reference, 'fro'))
% Deux acquisitions sur le dernier axe. Le canal devient le premier axe.
bank = cat(3, raw, corrected);
channels = permute(bank, [2 1 3]);
disp(size(channels))
subplot(2, 1, 1)
plot(1:8, raw(:, 1))
subplot(2, 1, 2)
plot(1:8, corrected(:, 1))
