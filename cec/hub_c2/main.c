/* SPDX-License-Identifier: GPL-3.0-only */
#include "cec_sdk.h"
#include "geo.h"
#define BASE RGB565(3,12,23)
#define TILE RGB565(15,36,57)
#define TEAL RGB565(34,225,193)
#define ICE RGB565(175,218,240)

static const char *const names[] = {"Comm","Receiver","Satellite","APRS","Settings","Web"};
static int focus, detail, selected;
static char chosen[12];
static int page_start;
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
static bool read_station(int i,cec_aprs_st_t *st) {
    if(i<0 || i>=count() || !aprs->heard(i,st)) return false;
    st->call[sizeof st->call-1]=0;
    st->comment[sizeof st->comment-1]=0;
    return st->call[0]!=0;
}
static bool positioned(const cec_aprs_st_t *st) {
    return st->has_pos && zl_valid(st->lat,st->lon);
}
static void select_station(int i) {
    cec_aprs_st_t st={0};
    selected=-1; chosen[0]=0;
    if(read_station(i,&st)) {
        selected=i;
        for(unsigned k=0;k<sizeof chosen;k++) chosen[k]=st.call[k];
    }
}
static void resolve_selection(int n) {
    cec_aprs_st_t st={0};
    if(chosen[0]) {
        if(read_station(selected,&st) && !strcmp(chosen,st.call)) return;
        for(int i=n-1;i>=0;i--) {
            if(read_station(i,&st) && !strcmp(chosen,st.call)) { selected=i; return; }
        }
    }
    selected=-1; // Don't silently replace a disappeared station.
}
static void station_row(int y,const char *s,bool sel) {
    uint16_t bg=sel?TEAL:BASE, fg=sel?BASE:ICE;
    gfx->canvas_open(0,240,y,y+24,bg);
    gfx->text_c(y+6,s,FONT12,bg,fg);
    gfx->canvas_flush();
}
static void page(void) {
    char b[48];
    int n=count();
    if(focus==3) {
        resolve_selection(n);
        if(selected>=0) page_start=((n-1-selected)/6)*6;
        else page_start=0;
    }
    band(72,n?"Heard stations":names[focus],TEAL);
    for(int j=0;j<6;j++) {
        const char *s="";
        if(focus==3 && available()) {
            if(!n && j==1) s="No stations heard";
            int i=n-1-page_start-j;
            if(i>=0 && n) {
                cec_aprs_st_t st={0};
                if(read_station(i,&st)) {
                    dk_sprintf(b,sizeof b,"%s  %us %s",st.call,(unsigned)st.age_s,positioned(&st)?"POS":"--");
                    s=b;
                } else s="Entry unavailable";
                station_row(96+24*j,s,i==selected);
                continue;
            }
        } else if(j==1) s=focus==5?"Web link planned":available()?"Dock module present":"Module unavailable";
        else if(j==3) s=focus==3?"":"Controls planned";
        band(96+24*j,s,ICE);
    }
    band(240,n?"UP/DOWN select":"",TEAL);
    band(264,focus==3 && available()?(n?"MENU detail  *refresh":"MENU refresh"):"",ICE);
    band(288,"EXIT back",ICE);
    gfx->fill(312,0,240,8,BASE);
    dk_log("page %d heard %d",focus,n);
}
static const char *observer(int32_t *lat,int32_t *lon,uint32_t *age,bool *age_valid) {
    cec_gps_t g={0};
    *age_valid=false;
    if(!gps) return 0;
    if(gps->get && gps->get(&g) && g.fix && zl_valid(g.lat,g.lon)) {
        *lat=g.lat; *lon=g.lon; return "Live GPS";
    }
    cec_where_t w={0};
    if(gps->h.ver<2 || !gps->where || !gps->where(&w) || !zl_valid(w.lat_e6,w.lon_e6)) return 0;
    const char *label=0;
    switch(w.src) {
    case CEC_WH_GPS: case CEC_WH_LAST_GPS: label="Last GPS"; break;
    case CEC_WH_MANAGER: label="Manager pos"; break;
    case CEC_WH_APRS: label="Fixed APRS"; break;
    case CEC_WH_APP: label="App pos"; break;
    case CEC_WH_LOCATOR: label="Locator pos"; break;
    default: return 0;
    }
    *lat=w.lat_e6; *lon=w.lon_e6;
    cec_clock_t c={0};
    if(w.unix_s && gps->clock && gps->clock(&c) && c.valid && c.unix_s>=w.unix_s) {
        *age=c.unix_s-w.unix_s; *age_valid=true;
    }
    return label;
}
static void coordinate(char *b,unsigned n,const char *label,int32_t v) {
    unsigned u=(unsigned)(v<0?-v:v);
    dk_sprintf(b,n,"%s %s%u.%06u",label,v<0?"-":"",u/1000000,u%1000000);
}
static void station_detail(void) {
    char b[48];
    cec_aprs_st_t st={0};
    resolve_selection(count());
    bool ok=read_station(selected,&st) && !strcmp(chosen,st.call);
    band(72,ok?st.call:"Station unavailable",TEAL);
    if(ok) dk_sprintf(b,sizeof b,"Heard %us",(unsigned)st.age_s);
    band(96,ok?b:"",ICE);
    bool pos=ok && positioned(&st);
    if(pos) coordinate(b,sizeof b,"Lat",st.lat);
    band(120,pos?b:"No valid position",ICE);
    if(pos) coordinate(b,sizeof b,"Lon",st.lon);
    band(144,pos?b:"",ICE);
    int32_t la=0,lo=0;
    uint32_t age=0;
    bool age_valid=false;
    const char *src=observer(&la,&lo,&age,&age_valid);
    if(src && age_valid) {
        dk_sprintf(b,sizeof b,"%s %um",src,(unsigned)(age/60));
        band(168,b,TEAL);
    } else band(168,src?src:"Observer unknown",TEAL);
    zl_result result={0};
    bool geo=false;
    if(pos && src && mathf && mathf->sinf && mathf->cosf && mathf->sqrtf && mathf->atan2f) {
        zl_math m={mathf->sinf,mathf->cosf,mathf->sqrtf,mathf->atan2f};
        geo=zl_geo(&m,la,lo,st.lat,st.lon,&result);
    }
    if(geo) dk_sprintf(b,sizeof b,"Dist %u.%03u km",(unsigned)(result.metres/1000),(unsigned)(result.metres%1000));
    band(192,geo?b:"Distance --",ICE);
    if(geo && result.bearing>=0) dk_sprintf(b,sizeof b,"Bearing %d deg T",result.bearing);
    band(216,geo && result.bearing>=0?b:"Bearing --",ICE);
    if(ok && st.course<=360) {
        dk_sprintf(b,sizeof b,"%u km/h  C%u",(unsigned)st.speed,(unsigned)st.course);
        band(240,b,ICE);
    } else band(240,ok?"Course unknown":"",ICE);
    band(264,"MENU refresh",TEAL);
    band(288,"EXIT back",ICE);
    gfx->fill(312,0,240,8,BASE);
    dk_log("station valid %d pos %d geo %d",ok,pos,geo);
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
            if(detail==2) { detail=1; page(); }
            else if(detail) { detail=0; home(); } else dk->quit();
            return;
        }
        if(type==EV_PRESS && key==K_MENU) {
            if(!detail) {
                detail=1; page_start=0;
                select_station(count()-1); page();
            } else if(detail==2) station_detail();
            else if(focus==3 && count()>0) {
                resolve_selection(count());
                if(selected>=0) { detail=2; station_detail(); }
                else page();
            } else page();
            return;
        }
        if(type==EV_PRESS && key==K_STAR && detail && focus==3) {
            if(detail==2) station_detail(); else page();
            return;
        }
        if(key==K_UP || key==K_DOWN) step=detail?(key==K_UP?-1:1):3;
        if(key==K_LEFT) step=-1;
        if(key==K_RIGHT) step=1;
    }
    if(!step) return;
    if(detail) {
        if(detail==1 && focus==3) {
            int n=count(); resolve_selection(n);
            int next=selected<0?n-1:selected-step;
            if(next>=0 && next<n) { select_station(next); page(); }
        }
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
    focus=detail=page_start=0;
    selected=-1; chosen[0]=0;
    gfx->canvas_open(0,240,20,72,BASE);
    gfx->text_c(34,"Z-Link Hub",FONT24,BASE,C_WHITE);
    gfx->hline(66,12,216,TEAL);
    gfx->canvas_flush();
    home();
    return &callbacks;
}
