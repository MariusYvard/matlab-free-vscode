% The same assignment copies a value object and aliases a handle.
import lab062.Sample062
import lab062.Counter062
a = Sample062(3);
b = a;
b.Value = 5;
samples = [a b; Sample062(7) Sample062(11)];
revised = samples;
revised(2,1).Value = 13;
revised(:,2) = [b; a];
values062 = [samples.Value];
copies062 = [revised.Value];
[first,second] = samples.Value;
column = samples(:,2);
column(end+1) = a;
summary062 = [first second samples.total() revised.total() size(column) column.total()];

counter = Counter062(10);
alias = counter;
independent = Counter062(10);
pair = [counter independent];
alias.add(4);
after = counter.increment();
pair(2).Amount = 20;
counter.Peer = independent;
independent.Peer = counter;
alias.Peer.Amount = 22;
handles062 = [after alias.Amount pair.Amount independent.Peer.Amount];
identity062 = [counter==alias counter~=independent isequal(counter,alias) isa(counter,'handle')];
delete(alias);
valid062 = [isvalid(counter) isvalid(pair) isvalid(independent.Peer)];
delete(independent);
disp(values062)
disp(copies062)
disp(handles062)
clear a b samples revised column alias counter independent pair
