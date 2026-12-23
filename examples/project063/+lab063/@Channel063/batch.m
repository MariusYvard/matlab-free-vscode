function batch(obj,varargin)
assert(numel(obj) == numel(varargin))
[obj.Value] = deal(varargin{:});
end
