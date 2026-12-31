% Pure script, run with the external caller preserving the initial rng state.
[I073,J073,K073]=ind2sub([2 3 4],reshape(1:24,4,6));
P073=sub2ind([2 3 4],I073,J073,K073);
R073=accumarray([2 2;1 1;2 2],[3;2;5],[2 3],@mean,-1);
S073=bsxfun(@plus,[1;2;3],[3 4 5 6]);
rng default;
T073=rand(3,5);
U073=randi(10,2,7);
rng(17,'twister');
V073=rand(17,21);
W073=randi([-7 12],3,4);
