% Calibrer une série de mesures en conservant la variable de réglage.
clc
close all
if ~exist('sensorGain','var')
    sensorGain = 2;
end

%{
Le code entre ces marqueurs est désactivé.
sensorGain = 100;
%}
raw = [1 2 4 3 2];
offset046 = -1;
corrected = adjust(raw, sensorGain, offset046);
clearvars offset046
disp(corrected)
plot(1:5, corrected)
title('Mesures corrigées')

function y = adjust(x, varargin)
    narginchk(1, 3);
    y = x;
    if isempty(varargin)
        return
    end
    y = y .* varargin{1};
    if nargin == 3
        y = y + varargin{2};
    end
end
