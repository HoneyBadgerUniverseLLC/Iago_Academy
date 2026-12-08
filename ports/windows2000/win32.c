#define WINVER 0x0500
#include <windows.h>
#include <stdio.h>
#include "engine.h"
static Board b;static int depth=2,computer=1;
static void reply(HWND h){int p;if(computer&&b.turn==-1&&available(&b,-1)){p=choose(&b,depth);if(p>=0)play(&b,p);InvalidateRect(h,0,TRUE);if(b.turn==-1&&available(&b,-1))PostMessage(h,WM_APP,0,0);}}
static LRESULT CALLBACK proc(HWND h,UINT m,WPARAM w,LPARAM l){PAINTSTRUCT ps;HDC dc;RECT r,c;int x,y,i,p,s;HBRUSH green,disc,old;char msg[128];
switch(m){case WM_CREATE:init(&b);return 0;
case WM_COMMAND:if(LOWORD(w)==1){init(&b);InvalidateRect(h,0,TRUE);}else if(LOWORD(w)==2){computer=!computer;reply(h);InvalidateRect(h,0,TRUE);}else if(LOWORD(w)>=10&&LOWORD(w)<=14){depth=LOWORD(w)-9;InvalidateRect(h,0,TRUE);}return 0;
case WM_APP:reply(h);return 0;
case WM_LBUTTONDOWN:x=(short)LOWORD(l)-16;y=(short)HIWORD(l)-16;if(x>=0&&x<320&&y>=0&&y<320&&(!computer||b.turn==1)){p=y/40*8+x/40;if(play(&b,p)){InvalidateRect(h,0,TRUE);PostMessage(h,WM_APP,0,0);}}return 0;
case WM_PAINT:dc=BeginPaint(h,&ps);green=CreateSolidBrush(RGB(32,120,72));old=(HBRUSH)SelectObject(dc,green);for(i=0;i<64;i++){x=16+i%8*40;y=16+i/8*40;Rectangle(dc,x,y,x+40,y+40);s=b.cell[i];if(s){disc=CreateSolidBrush(s==1?RGB(24,24,24):RGB(245,245,245));SelectObject(dc,disc);Ellipse(dc,x+4,y+4,x+36,y+36);SelectObject(dc,green);DeleteObject(disc);}else if(flips(&b,i,b.turn,0,0)){SetPixel(dc,x+20,y+20,RGB(255,255,255));}}SelectObject(dc,old);DeleteObject(green);GetClientRect(h,&r);c=r;c.left=16;c.top=350;sprintf(msg,"Black %d   White %d   %s   Level %d",count(&b,1),count(&b,-1),!available(&b,1)&&!available(&b,-1)?"Game over":b.turn==1?"Black turn":"White turn",depth);DrawText(dc,msg,-1,&c,DT_LEFT|DT_SINGLELINE);EndPaint(h,&ps);return 0;
case WM_DESTROY:PostQuitMessage(0);return 0;}return DefWindowProc(h,m,w,l);}
int WINAPI WinMain(HINSTANCE h,HINSTANCE prev,LPSTR cmd,int show){WNDCLASS wc;HWND win;MSG msg;HMENU menu,game,levels;int i;char label[20];(void)prev;(void)cmd;ZeroMemory(&wc,sizeof(wc));wc.lpfnWndProc=proc;wc.hInstance=h;wc.hCursor=LoadCursor(0,IDC_ARROW);wc.hbrBackground=(HBRUSH)(COLOR_BTNFACE+1);wc.lpszClassName="Iago2000";if(!RegisterClass(&wc))return 1;menu=CreateMenu();game=CreatePopupMenu();levels=CreatePopupMenu();AppendMenu(game,MF_STRING,1,"New game");AppendMenu(game,MF_STRING,2,"Toggle computer");for(i=1;i<=5;i++){sprintf(label,"Level %d",i);AppendMenu(levels,MF_STRING,9+i,label);}AppendMenu(menu,MF_POPUP,(UINT_PTR)game,"Game");AppendMenu(menu,MF_POPUP,(UINT_PTR)levels,"Difficulty");win=CreateWindow("Iago2000","Iago Academy 2000",WS_OVERLAPPEDWINDOW,CW_USEDEFAULT,CW_USEDEFAULT,380,445,0,menu,h,0);if(!win)return 1;ShowWindow(win,show);UpdateWindow(win);while(GetMessage(&msg,0,0,0)>0){TranslateMessage(&msg);DispatchMessage(&msg);}return 0;}
