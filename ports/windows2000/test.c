#include "engine.h"
#include <assert.h>
#include <stdio.h>
int main(void){Board b,t;int i,p,n;init(&b);assert(available(&b,1)==4);assert(available(&b,-1)==4);assert(!play(&b,0));assert(play(&b,19));assert(count(&b,1)==4&&count(&b,-1)==1);for(i=0;i<8;i++){init(&b);n=0;while(available(&b,b.turn)){t=b;p=choose(&b,1+i%3);assert(p>=0);assert(play(&b,p));assert(count(&b,1)+count(&b,-1)==count(&t,1)+count(&t,-1)+1);assert(++n<=60);}assert(!available(&b,1)&&!available(&b,-1));}puts("Iago engine checks passed");return 0;}
