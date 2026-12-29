/* SPDX-License-Identifier: GPL-3.0-only */
#include "cec_sdk.h"
#include "radar.h"
#define BASE RGB565(3,12,23)
#define TILE RGB565(15,36,57)
#define TEAL RGB565(34,225,193)
#define ICE RGB565(175,218,240)

static const char *const names[] = {"Comm","Receiver","Satellite","APRS","Settings","Web"};
static int focus, detail, selected;
static char chosen[12];
static int page_start;
static int zoom=3, from_radar;
static const unsigned ranges[]={250,500,1000,2000,5000,10000,20000,50000,100000,200000};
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
    band(264,focus==3 && available()?(n?"MENU detail *ref #radar":"MENU refresh #radar"):"",ICE);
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
/* Radar snapshots dot positions before drawing; never redraw a station at a
   fabricated position or clip an out-of-range station onto the rim. */
#define RADAR_MAX 48
#define CX 120
#define CY 146
#define RING RGB565(65,142,158)
#define SELECTED_RGB RGB565(255,191,75)
typedef struct { uint8_t x,y,selected; } radar_dot;
static bool nav_math(zl_math *m) {
    if(!mathf || !mathf->sinf || !mathf->cosf || !mathf->sqrtf || !mathf->atan2f) return false;
    *m=(zl_math){mathf->sinf,mathf->cosf,mathf->sqrtf,mathf->atan2f};return true;
}
static void dot_line(int x,int y,int left,int right,int top,int bottom,uint16_t ink) {
    if(y>=top && y<bottom && x+left>=0 && x+right<240)
        gfx->hline(y,x+left,right-left+1,ink);
}
static void radar_band(int top,int bottom,const radar_dot *dots,int used,unsigned range) {
    gfx->canvas_open(0,240,top,bottom,BASE);
    static const int rings[]={21,42,ZL_RADAR_R};
    for(unsigned ring=0;ring<sizeof rings/sizeof rings[0];ring++) {
        int r=rings[ring];
        int rr=r*r;
        // Compute endpoints for each row; never draw a primitive outside this canvas.
        for(int y=top;y<bottom;y++) {
            int dy=y-CY;
            if(dy < -r || dy>r) continue;
            int lo=0,hi=r+1;
            while(hi-lo>1) {int mid=(lo+hi)/2;if(mid*mid+dy*dy<=rr) lo=mid;else hi=mid;}
            int xx=lo;
            dot_line(CX,y,-xx,-xx,top,bottom,RING);
            dot_line(CX,y,xx,xx,top,bottom,RING);
        }
    }
    for(int y=top;y<bottom;y++) if(y>=CY-ZL_RADAR_R && y<=CY+ZL_RADAR_R && y%4==0)
        dot_line(CX,y,0,0,top,bottom,RING);
    if(CY>=top && CY<bottom)
        for(int x=CX-ZL_RADAR_R;x<=CX+ZL_RADAR_R;x+=4) dot_line(x,CY,0,0,top,bottom,RING);
    if(top==44) {
        char scale[24];unsigned half=range/2;
        if(half<1000) dk_sprintf(scale,sizeof scale,"1/2 %um",half);
        else if(half%1000) dk_sprintf(scale,sizeof scale,"1/2 %u.%ukm",half/1000,(half%1000)/100);
        else dk_sprintf(scale,sizeof scale,"1/2 %ukm",half/1000);
        gfx->text_c(44,"N",FONT16,BASE,TEAL);
        gfx->text(44,4,scale,FONT16,BASE,ICE);
    }
    if(top==112) {
        gfx->text(138,12,"W",FONT16,BASE,ICE);
        gfx->text(138,218,"E",FONT16,BASE,ICE);
    }
    if(top==180) gfx->text_c(232,"S",FONT16,BASE,ICE);
    // Own reference, then ordinary points, then selected point on top.
    for(int y=CY-4;y<=CY+4;y++) dot_line(CX,y,y==CY?-4:0,y==CY?4:0,top,bottom,TEAL);
    for(int pass=0;pass<2;pass++) for(int i=0;i<used;i++) {
        if(dots[i].selected!=pass) continue;
        int x=dots[i].x,y=dots[i].y;
        uint16_t ink=pass?SELECTED_RGB:ICE;
        int radius=pass?5:3;
        for(int dy=-radius;dy<=radius;dy++) {
            int w=radius-(dy<0?-dy:dy);
            if(pass && w>0 && dy!=0) {
                dot_line(x,y+dy,-w,-w,top,bottom,ink);
                dot_line(x,y+dy,w,w,top,bottom,ink);
            } else dot_line(x,y+dy,-w,w,top,bottom,ink);
        }
    }
    gfx->canvas_flush();
}
typedef struct {
    radar_dot dots[RADAR_MAX];
    int used,off,missing,capped;
    unsigned range;
    bool have;
    char heading[48],call[12],distance[12],bearing[8],status[24],counts[48];
} radar_frame;
static radar_frame shown,pending;
static unsigned paint_mask;
static uint32_t last_poll;
static void radar_build(radar_frame *f) {
    memset(f,0,sizeof *f);
    f->range=ranges[zoom];
    int n=count();
    int32_t la=0,lo=0;uint32_t age=0;bool age_valid=false;
    const char *src=observer(&la,&lo,&age,&age_valid);
    zl_math m;
    f->have=src && nav_math(&m);
    resolve_selection(n);
    if(!chosen[0] && n>0) select_station(n-1);
    zl_result selected_geo={0};bool selected_valid=false;
    for(int pass=0;pass<2;pass++) for(int i=n-1;i>=0;i--) {
        if((i==selected)!=(pass==0)) continue;
        cec_aprs_st_t st={0};zl_result result; zl_dot dot;
        if(!read_station(i,&st) || !positioned(&st) || !f->have ||
                !zl_geo(&m,la,lo,st.lat,st.lon,&result)) {f->missing++;continue;}
        if(i==selected) {selected_geo=result;selected_valid=true;}
        if(!zl_plot(&m,result,f->range,&dot)) {f->off++;continue;}
        if(f->used>=RADAR_MAX) {f->capped++;continue;}
        f->dots[f->used++]=(radar_dot){(uint8_t)(CX+dot.x),(uint8_t)(CY+dot.y),(uint8_t)(i==selected)};
    }
    if(f->range<1000) dk_sprintf(f->heading,sizeof f->heading,"%um  %s",f->range,f->have?src:"No reference");
    else dk_sprintf(f->heading,sizeof f->heading,"%ukm  %s",f->range/1000,f->have?src:"No reference");
    if(chosen[0]) dk_sprintf(f->call,sizeof f->call,"%s",chosen);
    else dk_sprintf(f->call,sizeof f->call,"APRS");
    if(selected_valid) {
        unsigned metres=(unsigned)selected_geo.metres;
        if(metres<1000) dk_sprintf(f->distance,sizeof f->distance,"%um",metres);
        else dk_sprintf(f->distance,sizeof f->distance,"%u.%02ukm",metres/1000,(metres%1000)/10);
        if(selected_geo.bearing>=0) dk_sprintf(f->bearing,sizeof f->bearing,"%03dT",selected_geo.bearing);
        else dk_sprintf(f->bearing,sizeof f->bearing,"--T");
    } else if(chosen[0]) dk_sprintf(f->status,sizeof f->status,"%s",selected<0?"Station unavailable":"No position");
    else dk_sprintf(f->status,sizeof f->status,"%s",n?"Select station":"No stations heard");
    dk_sprintf(f->counts,sizeof f->counts,"In %d Out %d ?%d +%d",f->used,f->off,f->missing,f->capped);
}
static void radar_paint(const radar_frame *f,unsigned part) {
    if(part==0) band(20,f->heading,TEAL);
    else if(part>=1 && part<=3) {
        int top=44+(int)(part-1)*68;
        if(f->have) radar_band(top,top+68,f->dots,f->used,f->range);
        else {
            gfx->canvas_open(0,240,top,top+68,BASE);
            if(part==2) gfx->text_c(138,"Observer unavailable",FONT16,BASE,ICE);
            gfx->canvas_flush();
        }
    } else if(part==4) band(248,f->call,SELECTED_RGB);
    else if(part==5) {
        gfx->canvas_open(0,240,272,296,BASE);
        if(f->status[0]) gfx->text_c(276,f->status,FONT16,BASE,ICE);
        else {
            int dw=gfx->text_width(f->distance,FONT24),bw=gfx->text_width(f->bearing,FONT24);
            gfx->text(272,72-dw/2,f->distance,FONT24,BASE,ICE);
            gfx->vline(276,145,16,RING);
            gfx->text(272,193-bw/2,f->bearing,FONT24,BASE,SELECTED_RGB);
        }
        gfx->canvas_flush();
    } else if(part==6) band(296,f->counts,TEAL);
}
static void radar_log(const radar_frame *f) {
    dk_log("radar range %u plots %d out %d missing %d capped %d ref %d",f->range,f->used,f->off,f->missing,f->capped,f->have);
}
static void radar(void) {
    paint_mask=0;
    radar_build(&shown);
    for(unsigned i=0;i<7;i++) radar_paint(&shown,i);
    last_poll=dk->millis();
    radar_log(&shown);
}
static void radar_tick(void) {
    if(detail!=3 || focus!=3) {paint_mask=0;return;}
    if(paint_mask) {
        for(unsigned i=0;i<7;i++) if(paint_mask&(1u<<i)) {
            radar_paint(&pending,i);paint_mask&=~(1u<<i);break;
        }
        if(!paint_mask) {shown=pending;radar_log(&shown);dk_log("radar auto updated");}
        return;
    }
    uint32_t now=dk->millis();
    if(now-last_poll<1000u) return;
    last_poll=now;
    radar_build(&pending);
    if(strcmp(shown.heading,pending.heading)) paint_mask|=1u;
    if(shown.have!=pending.have || shown.used!=pending.used ||
        memcmp(shown.dots,pending.dots,sizeof shown.dots)) paint_mask|=14u;
    if(strcmp(shown.call,pending.call)) paint_mask|=16u;
    if(strcmp(shown.distance,pending.distance) || strcmp(shown.bearing,pending.bearing) || strcmp(shown.status,pending.status)) paint_mask|=32u;
    if(strcmp(shown.counts,pending.counts)) paint_mask|=64u;
    // Unchanged frames cause no redraw, no repeated full-screen flashes.
}
static void draw_title(void) {
    gfx->canvas_open(0,240,20,72,BASE);
    gfx->text_c(34,"Z-Link Hub",FONT24,BASE,C_WHITE);
    gfx->hline(66,12,216,TEAL);
    gfx->canvas_flush();
}
static void observer_page(void) {
    draw_title();
    char b[48];int32_t lat=0,lon=0;uint32_t age=0;bool av=false;
    const char *src=observer(&lat,&lon,&age,&av);
    band(72,"Observer position",TEAL);
    band(96,src?src:"Observer unknown",ICE);
    if(src) coordinate(b,sizeof b,"Lat",lat);
    band(120,src?b:"",ICE);
    if(src) coordinate(b,sizeof b,"Lon",lon);
    band(144,src?b:"",ICE);
    if(av) dk_sprintf(b,sizeof b,"Age %us",(unsigned)age);
    band(168,av?b:"",ICE);
    band(192,"North-up / true",TEAL);band(216,"No compass heading",ICE);
    band(240,"",ICE);band(264,"MENU refresh",TEAL);band(288,"EXIT radar",ICE);
    gfx->fill(312,0,240,8,BASE);
    dk_log("observer page valid %d",src!=0);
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
            if(detail==4) {detail=3;radar();}
            else if(detail==3) {detail=1;draw_title();page();}
            else if(detail==2) {detail=from_radar?3:1;if(from_radar) radar();else page();}
            else if(detail) { detail=0; home(); } else dk->quit();
            return;
        }
        if(type==EV_PRESS && key==K_MENU) {
            if(!detail) {
                detail=1; page_start=0; from_radar=0;
                select_station(count()-1); page();
            } else if(detail==4) observer_page();
            else if(detail==3) {
                resolve_selection(count());
                if(selected>=0) {from_radar=1;detail=2;draw_title();station_detail();} else radar();
            } else if(detail==2) station_detail();
            else if(focus==3 && count()>0) {
                resolve_selection(count());
                if(selected>=0) { from_radar=0; detail=2; station_detail(); }
                else page();
            } else page();
            return;
        }
        if(type==EV_PRESS && key==K_STAR && detail && focus==3) {
            if(detail==4) observer_page(); else if(detail==3) radar(); else if(detail==2) station_detail(); else page();
            return;
        }
        if(type==EV_PRESS && key==K_HASH && focus==3) {
            if(detail==1) {detail=3;radar();return;}
            if(detail==3) {detail=4;observer_page();return;}
        }
        if(detail==3 && (key==K_1 || key==K_2)) {
            int z=zoom+(key==K_2?1:-1);
            if(z>=0 && z<(int)(sizeof ranges/sizeof ranges[0])) {zoom=z;radar();}
            return;
        }
        if(key==K_UP || key==K_DOWN) step=detail?(key==K_UP?-1:1):3;
        if(key==K_LEFT) step=-1;
        if(key==K_RIGHT) step=1;
    }
    if(!step) return;
    if(detail) {
        if((detail==1 || detail==3) && focus==3) {
            int n=count(); resolve_selection(n);
            int next=selected<0?n-1:selected-step;
            if(detail==3 && n>1 && selected>=0) next=(next+n)%n;
            if(detail==3 && n==1 && selected==0) return;
            if(next>=0 && next<n) { select_station(next); if(detail==3) radar(); else page(); }
        }
        return;
    }
    int old=focus;
    focus=(focus+step+6)%6;
    if(old/3!=focus/3) row(old/3);
    row(focus/3);
    dk_log("focus %d",focus);
}
static const cec_app_cb_t callbacks={.key=key_event,.tick=radar_tick};
const void *dock_main(int entry) {
    dk_modules();
    focus=detail=page_start=from_radar=0; zoom=3;
    selected=-1; chosen[0]=0;paint_mask=0;last_poll=0;
    draw_title();
    home();
    return &callbacks;
}
