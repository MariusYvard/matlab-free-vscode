% Optional calibration parameters, default settings and forwarding.
%{
Internal example omitted from execution.
bad = undefinedFunction(1);
%}
samples046 = [-2 0 1 4];
temporary046 = 99;
clearvars temporary046
workspace046 = [exist('samples046','var') exist('temporary046','var')];
default046 = calibrate046(samples046);
gain046 = calibrate046(samples046, 2);
[calibrated046, counts046] = calibrate046(samples046, 2, -3);
forwarded046 = forward046(samples046, -1, 4);

function y = forward046(x, varargin)
    y = calibrate046(x, varargin{:});
end

function [y, counts] = calibrate046(x, varargin)
    narginchk(1, 3);
    nargoutchk(1, 2);
    if isempty(varargin)
        y = x;
        return
    end
    y = x .* varargin{1};
    if numel(varargin) == 2
        y = y + varargin{2};
    end
    if nargout > 1
        counts = [nargin nargout size(varargin)];
    end
end
