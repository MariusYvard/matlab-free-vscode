% Sensor072 contains a value object and inherits a shared accumulator.
cal072 = Calibration072(2,1);
sensor072 = Sensor072(cal072);
alias072 = sensor072;
cal072.Gain = 10;
totals072 = acquire072(alias072,[1 2 3]);
result072 = [totals072 sensor072.Count sensor072.Total cal072.apply(3)];
disp(result072);
