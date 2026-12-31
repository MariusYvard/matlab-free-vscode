function result = acquire072(sensor,samples)
    result = zeros(1,numel(samples));
    for k = 1:numel(samples)
        result(k) = sensor.record(samples(k));
    end
end
