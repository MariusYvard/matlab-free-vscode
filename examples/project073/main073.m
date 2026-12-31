% Sensor073 contains a value object and inherits a shared accumulator.
cal073 = units073.Calibration073(2,1);
sensor073 = devices073.acquisition.Sensor073(cal073);
alias073 = sensor073;
cal073.Gain = 10;
totals073 = devices073.acquire073(alias073,[1 2 3]);
result073 = [totals073 sensor073.Count sensor073.Total cal073.apply(3)];
disp(result073);
