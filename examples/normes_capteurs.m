% Trois axes d'accélération, un échantillon par colonne.
acceleration=[3 0 0 1;4 5 0 2;0 12 7 2];
amplitude=vecnorm(acceleration);
maximumParAxe=vecnorm(acceleration,Inf,2);
disp(amplitude)
disp(maximumParAxe)
plot(1:4,amplitude)
title('Amplitude résultante par échantillon')
