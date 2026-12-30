meter070 = Scaled070();
pair070 = repmat(meter070,1,2);
checks070 = double([isprop(meter070,'Sample') isprop(meter070,'Factor') ismethod(meter070,'read') ismethod(meter070,'raw') ismethod(meter070,'calibration') isprop(meter070,'Missing') isa(meter070,'Meter070') read(meter070)==15 isprop(pair070,'Sample')]);
