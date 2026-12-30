function [value,varargout] = route067(sample,mode)
% Route each channel and optionally return the complementary component.
switch mode
    case {0,2}
        value = sample/2;
    case {1,3}
        value = -sample;
    otherwise
        value = sample+1;
end
if nargout>1
    varargout{1} = sample-value;
end
end
