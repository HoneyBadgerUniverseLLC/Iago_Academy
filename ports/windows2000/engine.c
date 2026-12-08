#include "engine.h"
void init(Board *b){int i;for(i=0;i<64;i++)b->cell[i]=0;b->cell[27]=b->cell[36]=-1;b->cell[28]=b->cell[35]=1;b->turn=1;}
int flips(const Board *b,int p,int side,int apply,Board *out){
 int dx,dy,x,y,k,n,total=0;
 if(p<0||p>=64||b->cell[p]|| (side!=1&&side!=-1))return 0;
 for(dy=-1;dy<=1;dy++)for(dx=-1;dx<=1;dx++){
 if(!dx&&!dy)continue;x=p%8+dx;y=p/8+dy;n=0;
 while(x>=0&&x<8&&y>=0&&y<8&&b->cell[y*8+x]==-side){n++;x+=dx;y+=dy;}
 if(n&&x>=0&&x<8&&y>=0&&y<8&&b->cell[y*8+x]==side){total+=n;
 if(apply)for(k=1;k<=n;k++)out->cell[p+k*(dy*8+dx)]=side;}}
 if(total&&apply)out->cell[p]=side;return total;
}
int available(const Board *b,int side){int i,n=0;for(i=0;i<64;i++)if(flips(b,i,side,0,0))n++;return n;}
int count(const Board *b,int side){int i,n=0;for(i=0;i<64;i++)if(b->cell[i]==side)n++;return n;}
int play(Board *b,int p){Board t=*b;int s=b->turn;if(!flips(b,p,s,1,&t))return 0;t.turn=-s;if(!available(&t,-s))t.turn=s;*b=t;return 1;}
static int eval(const Board *b,int s){int i,v=0;int w[64]={120,-25,20,5,5,20,-25,120,-25,-45,-5,-5,-5,-5,-45,-25,20,-5,15,3,3,15,-5,20,5,-5,3,3,3,3,-5,5,5,-5,3,3,3,3,-5,5,20,-5,15,3,3,15,-5,20,-25,-45,-5,-5,-5,-5,-45,-25,120,-25,20,5,5,20,-25,120};if(!available(b,1)&&!available(b,-1))return 1000*(count(b,s)-count(b,-s));for(i=0;i<64;i++)v+=b->cell[i]*s*w[i];return v+8*(available(b,s)-available(b,-s));}
static int search(const Board *b,int d,int s,int a,int z){int i,v,best,found=0,max=b->turn==s;Board t;if(!d)return eval(b,s);best=max?-100000:100000;for(i=0;i<64;i++){t=*b;if(!play(&t,i))continue;found=1;v=search(&t,d-1,s,a,z);if(max){if(v>best)best=v;if(best>a)a=best;}else{if(v<best)best=v;if(best<z)z=best;}if(a>=z)break;}return found?best:eval(b,s);}
int choose(const Board *b,int depth){int i,v,best=-100001,p=-1;Board t;if(depth<1)depth=1;if(depth>5)depth=5;for(i=0;i<64;i++){t=*b;if(!play(&t,i))continue;v=search(&t,depth-1,b->turn,best,100001);if(v>best){best=v;p=i;}}return p;}
