u=reshape(1:3072,3,1024);
v=reshape(cos(1:3072),3,1024);
answer=cross(u,v,1);
