% Break on the result line. In the debugger set gain to 10 and A(2,1) to -4.5.
gain = 2;
A = [1 2; 3 4];
result = gain + A(2,1);
disp(result)
