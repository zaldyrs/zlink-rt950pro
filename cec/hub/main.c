/* SPDX-License-Identifier: GPL-3.0-only */
#include "cec_sdk.h"
#define BASE RGB565(3,12,23)
#define TILE RGB565(15,36,57)
#define TEAL RGB565(34,225,193)
#define ICE RGB565(175,218,240)

static const char *const names[] = {"Comm","Receiver","Satellite","APRS","Settings","Web"};
static int focus, detail, first;
static int available(void) {
    switch (focus) {
    case 0: case 1: return radio != 0;
    case 2: return sat != 0;
    case 3: return aprs && aprs->heard_count && aprs->heard;
    case 4: return sys != 0;
    default: return 0;
    }
}
static void symbol(int i, int x, int y, uint16_t ink) {
    switch (i) {
    case 0:
        gfx->rect(y-8,x-15,31,20,ink);
        gfx->vline(y-15,x-10,7,ink);
        gfx->circle(x-6,y+2,6,2,ink);
        for(int j=0;j<3;j++) gfx->hline(y-3+j*5,x+3,8,ink);
        break;
    case 1: {
        static const int heights[]={1,3,7,3,12,16,7,2,9,5,2};
        for(int j=0;j<11;j++) gfx->fill(y-heights[j],x-16+j*3,2,2*heights[j],ink);
        break;
    }
    case 2:
        gfx->fill(y-7,x-4,9,15,ink);
        for(int k=-1;k<=1;k+=2) {
            gfx->rect(y-5,x+12*k-5,11,11,ink);
            gfx->vline(y-5,x+12*k,11,ink);
        }
        gfx->hline(y,x-17,35,ink);
        gfx->vline(y+8,x,6,ink);
        break;
    case 3:
        gfx->circle(x,y,15,1,ink);
        gfx->circle(x,y,8,1,ink);
        gfx->circle(x+6,y-6,3,3,ink);
        gfx->vline(y-14,x,29,ink);
        gfx->hline(y,x-14,29,ink);
        break;
    case 4:
        for(int j=0;j<3;j++) {
            gfx->hline(y-10+10*j,x-15,31,ink);
            gfx->fill(y-13+10*j,x+(j==1?5:-9),6,7,ink);
        }
        break;
    default:
        gfx->circle(x,y,15,1,ink);
        gfx->hline(y,x-15,31,ink);
        gfx->hline(y-7,x-13,27,ink);
        gfx->hline(y+7,x-13,27,ink);
        gfx->vline(y-14,x-5,29,ink);
        gfx->vline(y-14,x+5,29,ink);
    }
}
static void row(int r) {
    int y=72+76*r;
    gfx->canvas_open(0,240,y,y+76,BASE);
    for(int j=0;j<3;j++) {
        int i=r*3+j, x=40+j*80;
        uint16_t bg=i==focus?TEAL:TILE, fg=i==focus?BASE:ICE;
        gfx->fill(y+3,x-37,74,69,bg);
        symbol(i,x,y+25,fg);
        gfx->text(y+48,x-gfx->text_width(names[i],FONT12)/2,names[i],FONT12,bg,fg);
    }
    gfx->canvas_flush();
}
static void band(int y,const char *s,uint16_t color) {
    gfx->canvas_open(0,240,y,y+24,BASE);
    gfx->text_c(y+4,s,FONT16,BASE,color);
    gfx->canvas_flush();
}
static int count(void) {
    int n=available() && focus==3 ? aprs->heard_count() : 0;
    return n>0?n:0;
}
static void page(void) {
    char b[32];
    int n=count();
    if(first>=n) first=0;
    band(72,n?"Heard stations":names[focus],TEAL);
    for(int j=0;j<6;j++) {
        const char *s="";
        if(focus==3 && available()) {
            if(!n && j==1) s="No stations heard";
            if(first+j<n) {
                cec_aprs_st_t st={0};
                if(aprs->heard(first+j,&st)) {
                    st.call[sizeof st.call-1]=0;
                    dk_sprintf(b,sizeof b,"%s  %us",st.call,(unsigned)st.age_s);
                    s=b;
                } else s="Entry unavailable";
            }
        } else if(j==1) s=focus==5?"Web link planned":available()?"Dock module present":"Module unavailable";
        else if(j==3) s=focus==3?"":"Controls planned";
        band(96+24*j,s,ICE);
    }
    band(240,n>6?"UP/DOWN page":"",TEAL);
    band(264,focus==3 && available()?"MENU refresh":"",ICE);
    band(288,"EXIT back",ICE);
    gfx->fill(312,0,240,8,BASE);
    dk_log("page %d heard %d",focus,n);
}
static void home(void) {
    row(0); row(1);
    band(224,"",ICE);
    band(248,"Arrows or dial",ICE);
    band(272,"MENU open",TEAL);
    band(296,"EXIT quit",ICE);
    dk_log("home %d",focus);
}
static void key_event(uint8_t type,uint8_t key) {
    int step=0;
    if(type==EV_ENC) {
        if(key==K_ENC_CW) step=1;
        if(key==K_ENC_CCW) step=-1;
    } else if(type==EV_PRESS || type==EV_REPEAT) {
        if(type==EV_PRESS && key==K_EXIT) {
            if(detail) { detail=0; home(); } else dk->quit();
            return;
        }
        if(type==EV_PRESS && key==K_MENU) {
            if(!detail) first=0;
            detail=1; page(); return;
        }
        if(key==K_UP || key==K_DOWN) step=detail?(key==K_UP?-1:1):3;
        if(key==K_LEFT) step=-1;
        if(key==K_RIGHT) step=1;
    }
    if(!step) return;
    if(detail) {
        int next=first+step*6;
        if(next>=0 && next<count()) { first=next; page(); }
        return;
    }
    int old=focus;
    focus=(focus+step+6)%6;
    if(old/3!=focus/3) row(old/3);
    row(focus/3);
    dk_log("focus %d",focus);
}
static const cec_app_cb_t callbacks={.key=key_event};
const void *dock_main(int entry) {
    dk_modules();
    focus=detail=first=0;
    gfx->canvas_open(0,240,20,72,BASE);
    gfx->text_c(34,"Z-Link Hub",FONT24,BASE,C_WHITE);
    gfx->hline(66,12,216,TEAL);
    gfx->canvas_flush();
    home();
    return &callbacks;
}
