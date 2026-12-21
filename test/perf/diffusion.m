u=sin((1:256)/23);
for step=1:12
    u=u+0.125*([u(256) u(1:255)]-2*u+[u(2:256) u(1)]);
end
answer=u;
