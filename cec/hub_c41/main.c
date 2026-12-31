/* SPDX-License-Identifier: GPL-3.0-only */
#include "cec_sdk.h"
#include "radar.h"
#define HUB_WRITE 0
#define BASE RGB565(3,12,23)
#define TILE RGB565(15,36,57)
#define TEAL RGB565(34,225,193)
#define ICE RGB565(175,218,240)

enum { NAV_LABEL, NAV_BODY, NAV_TITLE, NAV_NUM };
static cec_font_t nav_fonts[4];
static uint8_t nav_fonts_ready;
static const int nav_oem[]={FONT12,FONT16,FONT24,FONT24};
static void nav_fonts_init(void) {
    static const int ids[]={CEC_FONT_S11,CEC_FONT_S14,CEC_FONT_S20,CEC_FONT_M26};
    nav_fonts_ready=0;
    if(font && font->h.ver>=2 && font->open_std && font->width && font->text)
        for(int i=0;i<4;i++) if(font->open_std(&nav_fonts[i],ids[i])) nav_fonts_ready|=1u<<i;
    dk_log("nav std fonts %u",nav_fonts_ready);
}
static int nav_width(const char *s,int style) {
    return nav_fonts_ready&(1u<<style)?font->width(&nav_fonts[style],s):gfx->text_width(s,nav_oem[style]);
}
static int nav_height(int style) {
    return nav_fonts_ready&(1u<<style)?nav_fonts[style].height:nav_oem[style];
}
static void nav_text(int y,int x,const char *s,int style,uint16_t bg,uint16_t fg) {
    if(nav_fonts_ready&(1u<<style)) font->text(&nav_fonts[style],y,x,s,fg,bg);
    else gfx->text(y,x,s,nav_oem[style],bg,fg);
}
static void nav_right(int y,int right,const char *s,int style,uint16_t bg,uint16_t fg) {
    nav_text(y,right-nav_width(s,style),s,style,bg,fg);
}
// Shared typography for every Hub page: same standard fonts and sizing as navigation.
static void hub_center(int x,int top,int height,int max_width,const char *s,int style,uint16_t bg,uint16_t fg) {
    int w=nav_width(s,style);
    while(w>max_width && style>NAV_LABEL) {style--;w=nav_width(s,style);}
    if(w>max_width) return; // Known Hub strings fit; never draw across the neighboring tile.
    nav_text(top+(height-nav_height(style))/2,x-w/2,s,style,bg,fg);
}

static const char *const names[] = {"Comm","Receiver","Satellite","APRS","Settings","Web"};
static int focus, detail, selected;
static char chosen[12];
static int page_start;
static uint8_t message_index;
static int zoom=3, from_radar;
static bool course_mode=true;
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
// Original high-contrast 40 px glyphs; no third-party icon assets.
static void symbol(int i,int x,int y,uint16_t ink,uint16_t bg) {
    switch(i) {
    case 0: // handheld radio
        gfx->fill(y-15,x-12,24,31,ink);
        gfx->fill(y-11,x-9,18,17,bg);
        gfx->rect(y-9,x-7,14,9,ink);
        gfx->fill(y+8,x-8,16,5,bg);
        gfx->fill(y-22,x-9,4,8,ink);
        gfx->fill(y-19,x+3,6,4,ink);
        for(int j=0;j<3;j++) gfx->hline(y+3+j*3,x-6,12,bg);
        break;
    case 1: {
        static const int h[]={3,8,12,5,17,21,10,5,15,8,3};
        for(int j=0;j<11;j++) gfx->fill(y-h[j],x-20+j*4,3,2*h[j],ink);
        break;
    }
    case 2: // satellite with solar panels
        gfx->fill(y-11,x-5,11,22,ink);
        gfx->fill(y-8,x-3,7,10,bg);
        gfx->hline(y,x-22,45,ink);
        for(int k=-1;k<=1;k+=2) {
            int left=x+k*15-7;
            gfx->rect(y-9,left,15,19,ink);
            gfx->vline(y-9,left+7,19,ink);
            gfx->hline(y,left,15,ink);
        }
        gfx->vline(y+11,x,7,ink);
        gfx->hline(y+17,x-5,11,ink);
        break;
    case 3: // navigation radar
        gfx->circle(x,y,20,2,ink);
        gfx->circle(x,y,11,1,ink);
        gfx->vline(y-18,x,37,ink);
        gfx->hline(y,x-18,37,ink);
        gfx->circle(x+10,y-9,4,3,ink);
        gfx->fill(y-2,x-2,5,5,ink);
        break;
    case 4: // controls
        for(int j=0;j<3;j++) {
            int yy=y-13+13*j,xx=x+(j==1?9:-8);
            gfx->fill(yy-1,x-20,41,3,ink);
            gfx->fill(yy-5,xx-5,11,11,bg);
            gfx->circle(xx,yy,5,2,ink);
        }
        break;
    default: // globe
        gfx->circle(x,y,20,2,ink);
        gfx->circle(x,y,11,1,ink);
        gfx->hline(y,x-19,39,ink);
        gfx->hline(y-10,x-16,33,ink);
        gfx->hline(y+10,x-16,33,ink);
        gfx->vline(y-19,x,39,ink);
        break;
    }
}
static void row(int r) {
    static const uint16_t accents[]={RGB565(104,205,240),RGB565(144,222,161),RGB565(255,205,109),
        RGB565(83,222,210),RGB565(192,183,242),RGB565(124,199,246)};
    int y=24+84*r;
    // SDK canvas has 76 rows: one row of two cards fits exactly.
    gfx->canvas_open(0,240,y,y+76,BASE);
    for(int j=0;j<2;j++) {
        int i=r*2+j,x=60+j*120;
        bool sel=i==focus;
        uint16_t bg=sel?RGB565(24,65,78):TILE,fg=sel?TEAL:accents[i];
        gfx->fill(y+3,x-55,110,70,bg);
        gfx->fill(y,x-51,102,76,bg);
        if(sel) {
            gfx->hline(y,x-51,102,TEAL);
            gfx->hline(y+75,x-51,102,TEAL);
            gfx->vline(y+4,x-55,68,TEAL);
            gfx->vline(y+4,x+54,68,TEAL);
        }
        symbol(i,x,y+28,fg,bg);
        hub_center(x,y+49,24,102,names[i],NAV_TITLE,bg,C_WHITE);
    }
    gfx->canvas_flush();
}
static void band(int y,const char *s,uint16_t color) {
    gfx->canvas_open(0,240,y,y+24,BASE);
    hub_center(120,y,24,228,s,y==72?NAV_TITLE:NAV_BODY,BASE,color);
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
    hub_center(120,y,24,228,s,NAV_BODY,bg,fg);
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
    band(264,focus==3?(n?"MENU detail *ref #radar":"MENU or # navigation"):"",ICE);
    band(288,"EXIT back",ICE);
    gfx->fill(312,0,240,8,BASE);
    dk_log("page %d heard %d",focus,n);
}
static const char *observer_sample(int32_t *lat,int32_t *lon,uint32_t *age,bool *age_valid,int *course) {
    if(course) *course=-1;
    cec_gps_t g={0};
    *age_valid=false;
    if(!gps) return 0;
    if(gps->get && gps->get(&g) && g.fix && zl_valid(g.lat,g.lon)) {
        *lat=g.lat; *lon=g.lon;
        // Course over ground only while moving; never imply a stationary compass.
        if(course && g.speed_kn10>=10 && g.course<360) *course=g.course;
        return "Live GPS";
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
static const char *observer(int32_t *lat,int32_t *lon,uint32_t *age,bool *age_valid) {
    return observer_sample(lat,lon,age,age_valid,0);
}
static void coordinate(char *b,unsigned n,const char *label,int32_t v) {
    unsigned u=(unsigned)(v<0?-v:v);
    dk_sprintf(b,n,"%s %s%u.%06u",label,v<0?"-":"",u/1000000,u%1000000);
}
// Six-character Maidenhead locator, derived only from a validated station position.
static bool station_grid(int32_t lat,int32_t lon,char out[7]) {
    if(!zl_valid(lat,lon)) return false;
    uint32_t x=(uint32_t)(lon+180000000),y=(uint32_t)(lat+90000000);
    if(x==360000000) x--;
    if(y==180000000) y--;
    out[0]='A'+x/20000000;out[1]='A'+y/10000000;
    x%=20000000;y%=10000000;
    out[2]='0'+x/2000000;out[3]='0'+y/1000000;
    out[4]='a'+(x%2000000)*12/1000000;out[5]='a'+(y%1000000)*24/1000000;
    out[6]=0;return true;
}
static void detail_row(int y,const char *label,const char *value) {
    gfx->canvas_open(0,240,y,y+20,BASE);
    nav_text(y+(20-nav_height(NAV_BODY))/2,8,label,NAV_BODY,BASE,ICE);
    int w=nav_width(value,NAV_BODY);
    if(w<=142) nav_right(y+(20-nav_height(NAV_BODY))/2,232,value,NAV_BODY,BASE,C_WHITE);
    else if(nav_width(value,NAV_LABEL)<=142) nav_right(y+(20-nav_height(NAV_LABEL))/2,232,value,NAV_LABEL,BASE,C_WHITE);
    gfx->canvas_flush();
}
static void detail_heading(int y,const char *label) {
    gfx->canvas_open(0,240,y,y+18,BASE);
    nav_text(y+(18-nav_height(NAV_BODY))/2,8,label,NAV_BODY,BASE,TEAL);
    gfx->canvas_flush();
}
// Wrap at words when possible, never split a word unless it is wider than the screen.
static void detail_text(int y,const char *text,int rows) {
    unsigned i=0;
    for(int row=0;row<rows;row++) {
        char line[68];unsigned n=0,last_space=0,start=i;
        while(text[i]==' ') i++;
        start=i;
        while(text[i] && n<sizeof line-1) {
            unsigned char c=(unsigned char)text[i];
            line[n++]=c>=32 && c<=126?(char)c:'?';line[n]=0;
            if(nav_width(line,NAV_BODY)>224) {line[--n]=0;break;}
            if(c==' ') last_space=n;
            i++;
        }
        line[n]=0;
        if(text[i] && last_space && row<rows-1) {
            // Revisit the last partial word on the next line.
            i=start+last_space;n=last_space-1;line[n]=0;
        }
        while(n && line[n-1]==' ') line[--n]=0;
        if(row==rows-1 && text[i]) {
            while(n && (n>sizeof line-4 || nav_width(line,NAV_BODY)>224-nav_width("...",NAV_BODY))) line[--n]=0;
            line[n++]='.';line[n++]='.';line[n++]='.';line[n]=0;
        }
        gfx->canvas_open(0,240,y,y+18,BASE);
        nav_text(y+(18-nav_height(NAV_BODY))/2,8,line,NAV_BODY,BASE,C_WHITE);
        gfx->canvas_flush();y+=18;
    }
}
static int station_messages(const char *call,int pick,cec_aprs_msg_t *out) {
    if(!aprs || !aprs->msg_count || !aprs->msg) return -1;
    int n=aprs->msg_count(),matches=0;
    if(n>8) n=8; // Documented Dock inbox capacity.
    for(int i=0;i<n;i++) {
        cec_aprs_msg_t m={0};
        if(!aprs->msg(i,&m)) continue;
        m.from[sizeof m.from-1]=0;m.text[sizeof m.text-1]=0;
        if(strcmp(call,m.from)) continue;
        if(matches==pick) *out=m;
        matches++;
    }
    return matches;
}
static void station_detail(void) {
    char b[48],grid[7]={0};
    cec_aprs_st_t st={0};
    resolve_selection(count());
    bool ok=read_station(selected,&st) && !strcmp(chosen,st.call);
    bool pos=ok && positioned(&st),geo=false;
    zl_result result={0};
    int32_t la=0,lo=0;uint32_t age=0;bool age_valid=false;
    const char *src=observer(&la,&lo,&age,&age_valid);
    gfx->canvas_open(0,240,20,68,BASE);
    hub_center(120,20,27,224,ok?st.call:"Station unavailable",NAV_TITLE,BASE,C_WHITE);
    if(ok) {
        if(src && age_valid) dk_sprintf(b,sizeof b,"Heard %us | %s %um",(unsigned)st.age_s,src,(unsigned)(age/60));
        else dk_sprintf(b,sizeof b,"Heard %us | %s",(unsigned)st.age_s,src?src:"No reference");
        hub_center(120,47,19,224,b,NAV_BODY,BASE,TEAL);
    }
    gfx->hline(67,8,224,TEAL);
    gfx->canvas_flush();
    if(!ok) {
        for(int y=68;y<296;y+=20) gfx->fill(y,0,240,y+20<=296?20:296-y,BASE);
        gfx->canvas_open(0,240,296,320,BASE);
        hub_center(120,296,24,224,"MENU refresh  EXIT back",NAV_BODY,BASE,ICE);
        gfx->canvas_flush();
        dk_log("station valid 0 pos 0 geo 0");return;
    }
    detail_row(68,"Grid",pos && station_grid(st.lat,st.lon,grid)?grid:"--");
    if(pos && src && mathf && mathf->sinf && mathf->cosf && mathf->sqrtf && mathf->atan2f) {
        zl_math m={mathf->sinf,mathf->cosf,mathf->sqrtf,mathf->atan2f};
        geo=zl_geo(&m,la,lo,st.lat,st.lon,&result);
    }
    if(geo) dk_sprintf(b,sizeof b,"%u.%03u km",(unsigned)(result.metres/1000),(unsigned)(result.metres%1000));
    detail_row(88,"Distance",geo?b:"--");
    if(geo && result.bearing>=0) dk_sprintf(b,sizeof b,"%03d deg T",result.bearing);
    detail_row(108,"Bearing",geo && result.bearing>=0?b:"--");
    int y=128;
    if(st.course<360) {
        dk_sprintf(b,sizeof b,"%u km/h  C%u",(unsigned)st.speed,(unsigned)st.course);
        detail_row(y,"Motion",b);y+=20;
    }
    cec_aprs_msg_t msg={0};
    int n=station_messages(st.call,message_index,&msg);
    if(n>0 && message_index>=n) {message_index=0;n=station_messages(st.call,0,&msg);}
    if(st.comment[0]) {
        detail_heading(y,"Comment");y+=18;
        detail_text(y,st.comment,3);y+=54;
    }
    if(n>0) {
        if(n>1) dk_sprintf(b,sizeof b,"Message %u/%d  UP/DOWN",(unsigned)message_index+1,n);
        else dk_sprintf(b,sizeof b,"Message");
        detail_heading(y,b);y+=18;
        detail_text(y,msg.text,3);y+=54;
    }
    if(!st.comment[0] && n<=0) {
        detail_heading(y,n<0?"Inbox unavailable":"No comment or message");y+=18;
    }
    while(y<296) {
        int h=296-y<20?296-y:20;
        gfx->canvas_open(0,240,y,y+h,BASE);gfx->canvas_flush();y+=h;
    }
    gfx->canvas_open(0,240,296,320,BASE);
    hub_center(120,296,24,224,"MENU refresh  EXIT back",NAV_BODY,BASE,ICE);
    gfx->canvas_flush();
    dk_log("station grid %s",pos?grid:"--");
    dk_log("station packet comment %d",st.comment[0]!=0);
    dk_log("station messages %d index %u",n,(unsigned)message_index);
    dk_log("station valid %d pos %d geo %d",ok,pos,geo);
}
/* Radar snapshots dot positions before drawing; never redraw a station at a
   fabricated position or clip an out-of-range station onto the rim. */
#define RADAR_MAX 48
#define CX 120
#define CY 156
// Four original modes share the same snapshot, projection and selection.
static uint8_t nav_mode;
#define NAV_BG (nav_mode==2?RGB565(229,236,223):RGB565(12,21,31))
#define NAV_PANEL (nav_mode==2?RGB565(202,219,207):RGB565(24,42,54))
#define NAV_FIELD (nav_mode==2?RGB565(216,227,210):RGB565(20,35,44))
#define RING (nav_mode==2?RGB565(63,88,77):RGB565(118,145,157))
#define SELECTED_RGB (nav_mode==2?RGB565(153,70,12):RGB565(255,195,85))
#define NAV_OWN (nav_mode==2?RGB565(30,72,144):RGB565(85,217,243))
#define NAV_STATION (nav_mode==2?RGB565(35,78,133):RGB565(121,183,218))
#define NAV_LIVE (nav_mode==2?RGB565(20,100,45):RGB565(115,223,152))
#define NAV_INK (nav_mode==2?RGB565(20,42,36):ICE)
#define NAV_WHITE (nav_mode==2?RGB565(15,30,28):C_WHITE)
#define NAV_ACCENT (nav_mode==2?RGB565(0,90,72):TEAL)
static const char *const mode_names[]={"A RADAR","B DIRECT","C DAYLIGHT","D VEHICLE"};
// A character-step marquee avoids negative drawing coordinates or canvas spill.
// Reused by later APRS editor stages, never while a radar tick is active.
#if HUB_WRITE
static union {
    char ticker[112];
    struct {char text[68],to[12],call[7];cec_input_req_t req;uint32_t freq;uint8_t slot,ssid,value;} edit;
} ui_scratch;
#define ticker_text ui_scratch.ticker
#else
static char ticker_text[112];
#endif
static char ticker_call[12];
static uint8_t ticker_offset;
static uint32_t ticker_at;
static void ticker_paint(void) {
    char line[112]; unsigned n=0;
    const char *p=ticker_text+ticker_offset;
    while(*p && n<sizeof line-1) {
        line[n++]=*p++;line[n]=0;
        if(nav_width(line,NAV_BODY)>228) {line[--n]=0;break;}
    }
    line[n]=0;
    gfx->canvas_open(0,240,300,320,NAV_PANEL);
    gfx->hline(300,0,240,RING);
    nav_text(303,6,line,NAV_BODY,NAV_PANEL,NAV_ACCENT);
    gfx->canvas_flush();
}
static void ticker_tick(uint32_t now) {
    const char *p=ticker_text+ticker_offset;
    int width=nav_width(p,NAV_BODY);
    if(!ticker_offset && width<=228) return;
    uint32_t delay=(!ticker_offset || width<=228)?1400u:220u;
    if(now-ticker_at<delay) return;
    if(width<=228) ticker_offset=0;
    else if(ticker_text[ticker_offset]) ticker_offset++;
    ticker_at=now;ticker_paint();
}
static void ticker_update(const cec_aprs_st_t *near,const zl_result *geo,bool have,bool live,
                          int n,uint32_t now) {
    char next[112],bearing[12],dist[16],call[12]="";
    if(!n) dk_sprintf(next,sizeof next,"No stations heard");
    else if(!have) dk_sprintf(next,sizeof next,"Nearest: no GPS reference");
    else if(!near->call[0]) dk_sprintf(next,sizeof next,"Nearest: no station position");
    else {
        dk_sprintf(call,sizeof call,"%s",near->call);
        if(geo->metres<1000) dk_sprintf(dist,sizeof dist,"%um",(unsigned)geo->metres);
        else dk_sprintf(dist,sizeof dist,"%u.%02ukm",(unsigned)(geo->metres/1000),(unsigned)(geo->metres%1000/10));
        if(geo->bearing>=0) dk_sprintf(bearing,sizeof bearing,"%03dT",geo->bearing);
        else dk_sprintf(bearing,sizeof bearing,"--T");
        dk_sprintf(next,sizeof next,"NEAR %s %s %s %us%s | %s",call,dist,bearing,
            (unsigned)near->age_s,live?"":" cached",near->comment);
        for(unsigned i=0;next[i];i++) if((unsigned char)next[i]<32 || (unsigned char)next[i]>126) next[i]='?';
    }
    if(strcmp(ticker_call,call)) {
        dk_sprintf(ticker_call,sizeof ticker_call,"%s",call);
        ticker_offset=0;ticker_at=now;dk_log("nearest %s",call[0]?call:"none");
    }
    if(strcmp(ticker_text,next)) {
        dk_sprintf(ticker_text,sizeof ticker_text,"%s",next);
        if(ticker_offset>=strlen(ticker_text)) ticker_offset=0;
        ticker_paint();
    }
}
static int gps_used(bool live) {
    if(!gps) return -1;
    cec_gps_info_t info={0};
    if(gps->info && gps->info(&info) && info.nmea_lines) return live?info.sats_used:0;
    cec_gps_t g={0};
    if(live && gps->get && gps->get(&g) && g.fix) return g.sats;
    return -1;
}
typedef struct { uint8_t x,y,selected; } radar_dot;
static bool nav_math(zl_math *m) {
    if(!mathf || !mathf->sinf || !mathf->cosf || !mathf->sqrtf || !mathf->atan2f) return false;
    *m=(zl_math){mathf->sinf,mathf->cosf,mathf->sqrtf,mathf->atan2f};return true;
}
static void dot_line(int x,int y,int left,int right,int top,int bottom,uint16_t ink) {
    if(y>=top && y<bottom && x+left>=0 && x+right<240)
        gfx->hline(y,x+left,right-left+1,ink);
}
// All primitives honor the SDK canvas; band clipping is explicit for raster strokes.
static void nav_line(int x0,int y0,int x1,int y1,int top,int bottom,uint16_t ink,bool dashed) {
    int dx=x1-x0,dy=y1-y0; int ax=dx<0?-dx:dx,ay=dy<0?-dy:dy;
    int n=ax>ay?ax:ay;if(!n) n=1;
    for(int i=0;i<=n;i++) if(!dashed || i%7<4)
        dot_line(x0+dx*i/n,y0+dy*i/n,0,0,top,bottom,ink);
}
static void nav_xy(int deg,int r,int *x,int *y) {
    float a=deg*0.017453292519943295f;
    *x=CX+(int)(r*mathf->sinf(a));*y=CY-(int)(r*mathf->cosf(a));
}
// Key hints occupy only the unused upper corners, outside the compass rim.
static void nav_key_guide(void) {
    static const char *const left[]={"1/2 Zoom","3.Mode 4.Up"};
    static const char *const right[]={"Arrow Sel","5.APRS 0.Bcn"};
    for(int i=0;i<2;i++) {
        int y=61+12*i;
        if(nav_width(left[i],NAV_LABEL)<=65)
            nav_text(y,4,left[i],NAV_LABEL,NAV_BG,NAV_INK);
        if(nav_width(right[i],NAV_LABEL)<=65)
            nav_right(y,236,right[i],NAV_LABEL,NAV_BG,NAV_INK);
    }
}
static void radar_band(int top,int bottom,const radar_dot *dots,int used,int rotation,int course,unsigned range,int target) {
    gfx->canvas_open(0,240,top,bottom,NAV_BG);
    // Filled map field with two rings, solid major ticks and minor tick marks.
    for(int y=top;y<bottom;y++) {
        int dy=y-CY;if(dy < -ZL_RADAR_R || dy>ZL_RADAR_R) continue;
        int lo=0,hi=ZL_RADAR_R+1;
        while(hi-lo>1) {int mid=(lo+hi)/2;if(mid*mid+dy*dy<=ZL_RADAR_R*ZL_RADAR_R) lo=mid;else hi=mid;}
        dot_line(CX,y,-lo,lo,top,bottom,NAV_FIELD);
    }
    gfx->circle(CX,CY,ZL_RADAR_R,1,RING);
    if(nav_mode!=1) gfx->circle(CX,CY,ZL_RADAR_R/2,1,nav_mode==2?RING:RGB565(58,79,91));
    for(int a=0;a<360;a+=10) {
        int x0,y0,x1,y1;nav_xy(a-rotation,ZL_RADAR_R-(a%30?4:8),&x0,&y0);
        nav_xy(a-rotation,ZL_RADAR_R-1,&x1,&y1);
        nav_line(x0,y0,x1,y1,top,bottom,RING,false);
    }
    // Draw rotated cardinal glyphs with tiny 5x7 patterns, clipped row by row.
    static const uint8_t glyph[4][7]={{17,25,21,19,17,17,17},{31,16,16,30,16,16,31},{15,16,16,14,1,1,30},{17,17,17,21,21,27,17}};
    for(int k=0;k<4;k++) {
        int x,y;nav_xy(k*90-rotation,ZL_RADAR_R+8,&x,&y);
        if(nav_fonts_ready&(1u<<NAV_BODY)) {
            static const char *const cardinals[]={"N","E","S","W"};
            int h=nav_height(NAV_BODY),yy=y-h/2;
            if(yy<bottom && yy+h>top) nav_text(yy,x-nav_width(cardinals[k],NAV_BODY)/2,cardinals[k],NAV_BODY,CEC_BG_CANVAS,k==0?NAV_ACCENT:NAV_INK);
            continue;
        }
        for(int j=0;j<7;j++) for(int bit=0;bit<5;bit++) if(glyph[k][j]&(1u<<(4-bit)))
            for(int dy=0;dy<2;dy++) dot_line(x,y+2*j-7+dy,2*bit-5,2*bit-4,top,bottom,k==0?NAV_ACCENT:NAV_INK);
    }
    if(nav_mode!=1) {
    for(int i=0;i<used;i++) if(dots[i].selected)
        nav_line(CX,CY,dots[i].x,dots[i].y,top,bottom,SELECTED_RGB,true);
    for(int pass=0;pass<2;pass++) for(int i=0;i<used;i++) {
        if(dots[i].selected!=pass) continue;
        int x=dots[i].x,y=dots[i].y,r=pass?3:2; // Compact received-station markers; own-position arrow unchanged.
        for(int dy=-r;dy<=r;dy++) {
            int w=0;while((w+1)*(w+1)+dy*dy<=r*r) w++;
            dot_line(x,y+dy,-w,w,top,bottom,pass?SELECTED_RGB:NAV_STATION);
        }
    }
    }
    // Direct mode: true bearing rotated into screen coordinates, including off-range targets.
    if(nav_mode==1 && target>=0) {
        int tipx,tipy,lx,ly,rx,ry,bx,by;
        nav_xy(target-rotation,56,&tipx,&tipy);
        nav_xy(target-rotation+110,24,&lx,&ly);
        nav_xy(target-rotation-110,24,&rx,&ry);
        nav_xy(target-rotation+180,34,&bx,&by);
        uint16_t arrow=RGB565(165,223,88);
        for(int j=0;j<=24;j++) {
            nav_line(tipx,tipy,lx+(rx-lx)*j/24,ly+(ry-ly)*j/24,top,bottom,arrow,false);
            nav_line(bx,by,lx+(rx-lx)*j/24,ly+(ry-ly)*j/24,top,bottom,arrow,false);
        }
        nav_line(tipx,tipy,lx,ly,top,bottom,NAV_WHITE,false);
        nav_line(tipx,tipy,rx,ry,top,bottom,NAV_WHITE,false);
    } else if(nav_mode!=1 && course>=0) {
        int x,y,lx,ly,rx,ry;nav_xy(course-rotation,12,&x,&y);
        nav_xy(course-rotation+145,9,&lx,&ly);nav_xy(course-rotation-145,9,&rx,&ry);
        for(int i=0;i<=8;i++) {
            nav_line(x,y,CX+(lx-CX)*i/8,CY+(ly-CY)*i/8,top,bottom,NAV_OWN,false);
            nav_line(x,y,CX+(rx-CX)*i/8,CY+(ry-CY)*i/8,top,bottom,NAV_OWN,false);
        }
        nav_line(x,y,lx,ly,top,bottom,NAV_WHITE,false);nav_line(x,y,rx,ry,top,bottom,NAV_WHITE,false);
    } else for(int y=CY-3;y<=CY+3;y++) dot_line(CX,y,-3,3,top,bottom,NAV_OWN);
    if(top==188) {
        char scale[16];if(range<1000) dk_sprintf(scale,sizeof scale,"%u m",range);
        else dk_sprintf(scale,sizeof scale,"%u km",range/1000);
        gfx->fill(229,6,68,20,NAV_PANEL);nav_text(231,12,scale,NAV_BODY,NAV_PANEL,NAV_INK);
        if(nav_mode==3) {
            char cog[24];
            if(course>=0) dk_sprintf(cog,sizeof cog,"COG %03dT",course);
            else dk_sprintf(cog,sizeof cog,"COG --");
            gfx->fill(229,155,79,20,NAV_PANEL);
            nav_right(231,230,cog,NAV_BODY,NAV_PANEL,NAV_INK);
        }
    }
    if(top==60) nav_key_guide();
    gfx->canvas_flush();
}
typedef struct {
    radar_dot dots[RADAR_MAX];
    int used,off,missing,capped;
    unsigned range;
    bool have;
    int16_t rotation,course,sat_used,target,speed;
    uint8_t metres_unit; char cardinal[4];
    char heading[24],call[12],distance[12],bearing[8],status[24];
} radar_frame;
static radar_frame shown,pending;
static unsigned paint_mask;
static uint32_t last_poll;
static void radar_build(radar_frame *f) {
    memset(f,0,sizeof *f);
    f->range=ranges[zoom];
    int n=count();
    int32_t la=0,lo=0;uint32_t age=0;bool age_valid=false;
    int course=-1;
    const char *src=observer_sample(&la,&lo,&age,&age_valid,&course);
    f->target=-1;f->speed=-1;
    cec_gps_t g={0};
    if(src && !strcmp(src,"Live GPS") && gps && gps->get && gps->get(&g) && g.fix && g.speed_kn10!=0xffff)
        f->speed=(int16_t)(((uint32_t)g.speed_kn10*1852u+5000u)/10000u);
    f->course=course; f->rotation=course_mode && course>=0?course:0;
    f->sat_used=gps_used(src && !strcmp(src,"Live GPS"));
    zl_math m;
    f->have=src && nav_math(&m);
    resolve_selection(n);
    if(!chosen[0] && n>0) select_station(n-1);
    zl_result selected_geo={0},nearest_geo={0};bool selected_valid=false;
    cec_aprs_st_t nearest={0};
    for(int pass=0;pass<2;pass++) for(int i=n-1;i>=0;i--) {
        if((i==selected)!=(pass==0)) continue;
        cec_aprs_st_t st={0};zl_result result; zl_dot dot;
        if(!read_station(i,&st) || !positioned(&st) || !f->have ||
                !zl_geo(&m,la,lo,st.lat,st.lon,&result)) {f->missing++;continue;}
        if(!nearest.call[0] || result.metres<nearest_geo.metres ||
            (result.metres==nearest_geo.metres && st.age_s<nearest.age_s)) {
            nearest=st;nearest_geo=result;
        }
        if(i==selected) {selected_geo=result;selected_valid=true;}
        zl_result plot=result;
        if(plot.bearing>=0) plot.bearing=(plot.bearing-f->rotation+360)%360;
        if(!zl_plot(&m,plot,f->range,&dot)) {f->off++;continue;}
        if(f->used>=RADAR_MAX) {f->capped++;continue;}
        f->dots[f->used++]=(radar_dot){(uint8_t)(CX+dot.x),(uint8_t)(CY+dot.y),(uint8_t)(i==selected)};
    }
    dk_sprintf(f->heading,sizeof f->heading,"%s",f->have?src:"No reference");
    if(chosen[0]) dk_sprintf(f->call,sizeof f->call,"%s",chosen);
    else dk_sprintf(f->call,sizeof f->call,"APRS");
    if(selected_valid) {
        f->target=(int16_t)selected_geo.bearing;
        unsigned metres=(unsigned)selected_geo.metres;
        f->metres_unit=metres<1000;
        if(f->metres_unit) dk_sprintf(f->distance,sizeof f->distance,"%u",metres);
        else dk_sprintf(f->distance,sizeof f->distance,"%u.%02u",metres/1000,(metres%1000)/10);
        if(selected_geo.bearing>=0) {
            static const char *const card[]={"N","NNE","NE","ENE","E","ESE","SE","SSE","S","SSW","SW","WSW","W","WNW","NW","NNW"};
            dk_sprintf(f->bearing,sizeof f->bearing,"%03dT",selected_geo.bearing);
            dk_sprintf(f->cardinal,sizeof f->cardinal,"%s",card[((selected_geo.bearing*16+180)/360)%16]);
        }
        else dk_sprintf(f->bearing,sizeof f->bearing,"--T");
    } else if(chosen[0]) dk_sprintf(f->status,sizeof f->status,"%s",selected<0?"Station unavailable":"No position");
    else dk_sprintf(f->status,sizeof f->status,"%s",n?"Select station":"No stations heard");
    ticker_update(&nearest,&nearest_geo,f->have,src && !strcmp(src,"Live GPS"),n,dk->millis());
}
static void nav_center(int x,int y,const char *s,int style,uint16_t bg,uint16_t ink) {
    int w=nav_width(s,style);
    if(w>112 && style==NAV_NUM) {style=NAV_TITLE;w=nav_width(s,style);}
    if(w>112 && style==NAV_TITLE) {style=NAV_BODY;w=nav_width(s,style);}
    nav_text(y,x-w/2,s,style,bg,ink);
}
static void radar_paint(const radar_frame *f,unsigned part) {
    if(part==0 || part==4) {
        gfx->canvas_open(0,240,20,60,NAV_PANEL);
        char gps_line[42];
        if(f->sat_used>=0) dk_sprintf(gps_line,sizeof gps_line,"%s | SAT %u",f->heading,(unsigned)f->sat_used);
        else dk_sprintf(gps_line,sizeof gps_line,"%s | SAT --",f->heading);
        nav_text(21,6,mode_names[nav_mode],NAV_LABEL,NAV_PANEL,NAV_INK);
        nav_right(21,234,gps_line,NAV_LABEL,NAV_PANEL,!strcmp(f->heading,"Live GPS")?NAV_LIVE:SELECTED_RGB);
        nav_text(35,6,f->call,NAV_TITLE,NAV_PANEL,NAV_WHITE);
        const char *mode=course_mode && f->course>=0?"COURSE UP":"NORTH UP";
        nav_right(40,234,mode,NAV_LABEL,NAV_PANEL,NAV_ACCENT);
        gfx->canvas_flush();
    } else if(part>=1 && part<=3) {
        int top=60+(int)(part-1)*64;
        if(f->have) radar_band(top,top+64,f->dots,f->used,f->rotation,f->course,f->range,f->target);
        else {
            gfx->canvas_open(0,240,top,top+64,NAV_BG);
            if(part==1) nav_key_guide();
            if(part==2) nav_text(143,120-nav_width("Observer unavailable",NAV_BODY)/2,"Observer unavailable",NAV_BODY,NAV_BG,NAV_INK);
            gfx->canvas_flush();
        }
    } else if(part==5 || part==6) {
        gfx->canvas_open(0,240,252,300,NAV_PANEL);
        char unit[16],speed[12];
        dk_sprintf(unit,sizeof unit,"DISTANCE %s",f->metres_unit?"m":"km");
        nav_center(60,253,unit,NAV_LABEL,NAV_PANEL,NAV_INK);
        nav_center(180,253,nav_mode==3?"SPEED km/h":"TRUE BEARING",NAV_LABEL,NAV_PANEL,NAV_INK);
        if(f->status[0] && nav_mode!=3) {
            nav_text(270,120-nav_width(f->status,NAV_BODY)/2,f->status,NAV_BODY,NAV_PANEL,NAV_INK);
        } else {
            gfx->vline(253,120,44,RING);
            char bearing[8];const char *value=f->bearing;
            if((nav_fonts_ready&(1u<<NAV_NUM)) && f->target>=0) {
                bearing[0]=f->bearing[0];bearing[1]=f->bearing[1];bearing[2]=f->bearing[2];
                bearing[3]=(char)0xc2;bearing[4]=(char)0xb0;bearing[5]=0;value=bearing;
            }
            if(nav_mode==3) {
                if(f->speed>=0) dk_sprintf(speed,sizeof speed,"%d",f->speed);
                else dk_sprintf(speed,sizeof speed,"--");
                value=speed;
            }
            nav_center(60,269,f->status[0]?"--":f->distance,NAV_NUM,NAV_PANEL,NAV_WHITE);
            nav_center(180,269,value,NAV_NUM,NAV_PANEL,SELECTED_RGB);
        }
        gfx->canvas_flush();
    }
}
static void radar_log(const radar_frame *f) {
    dk_log("radar range %u plots %d out %d missing %d capped %d ref %d",f->range,f->used,f->off,f->missing,f->capped,f->have);
    dk_log("nav rotation %d course %d",f->rotation,f->course);
    dk_log("nav satellites used %d",f->sat_used);
}
static void radar(void) {
    paint_mask=0;
    ticker_offset=0;ticker_at=dk->millis();ticker_text[0]=0;ticker_call[0]=0;
    radar_build(&shown);
    for(unsigned i=0;i<6;i++) if(i!=4) radar_paint(&shown,i);
    last_poll=dk->millis();
    ticker_paint();
    radar_log(&shown);dk_log("nav mode %u",nav_mode);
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
    ticker_tick(now);
    if(now-last_poll<1000u) return;
    last_poll=now;
    radar_build(&pending);
    if(strcmp(shown.heading,pending.heading) || shown.course!=pending.course || shown.sat_used!=pending.sat_used || strcmp(shown.call,pending.call)) paint_mask|=1u;
    if(shown.have!=pending.have || shown.used!=pending.used || shown.rotation!=pending.rotation || shown.course!=pending.course || shown.target!=pending.target ||
        memcmp(shown.dots,pending.dots,sizeof shown.dots)) paint_mask|=14u;
    if(strcmp(shown.distance,pending.distance) || strcmp(shown.bearing,pending.bearing) || strcmp(shown.status,pending.status) || shown.metres_unit!=pending.metres_unit || shown.speed!=pending.speed || strcmp(shown.cardinal,pending.cardinal)) paint_mask|=32u;

    if(!paint_mask) shown=pending;
    // Unchanged frames cause no redraw, no repeated full-screen flashes.
}
static void draw_title(void) {
    gfx->canvas_open(0,240,20,72,BASE);
    hub_center(120,20,46,228,"Z-Link Hub",NAV_TITLE,BASE,C_WHITE);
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
    band(192,"GPS course when moving",TEAL);
    band(216,gps && gps->is_on && gps->is_on()?"GPS powered":"GPS power unknown/off",ICE);
    int ns=gps_used(src && !strcmp(src,"Live GPS"));
    if(ns>=0) dk_sprintf(b,sizeof b,"Satellites used %d",ns);
    band(240,ns>=0?b:"Satellites unknown",ICE);band(264,"MENU refresh",TEAL);band(288,"EXIT radar",ICE);
    gfx->fill(312,0,240,8,BASE);
    dk_log("observer page valid %d",src!=0);
}
static void home(void) {
    gfx->fill(20,0,240,300,BASE);
    row(0); row(1); row(2);
    band(272,"Arrows / dial - MENU open",TEAL);
    band(296,"EXIT quit",ICE);
    dk_log("home %d",focus);
}
#include "aprs_ui.h"
static void key_event(uint8_t type,uint8_t key) {
    if(detail==5){ui_key(type,key);return;}
    if(type==EV_PRESS&&focus==3&&(detail==1||detail==3)&&(key==K_5||key==K_0)){ui_open(key==K_5?UI_MENU:UI_BEACON);return;}
    int step=0;
    if(type==EV_ENC) {
        if(key==K_ENC_CW) step=1;
        if(key==K_ENC_CCW) step=-1;
    } else if(type==EV_PRESS || type==EV_REPEAT) {
        if(type==EV_PRESS && key==K_EXIT) {
            if(detail==4) {detail=3;radar();}
            else if(detail==3) {detail=1;draw_title();page();}
            else if(detail==2) {detail=from_radar?3:1;if(from_radar) radar();else {draw_title();page();}}
            else if(detail) { detail=0; home(); } else dk->quit();
            return;
        }
        if(type==EV_PRESS && key==K_MENU) {
            if(!detail) {
                detail=1; page_start=0; from_radar=0;
                select_station(count()-1);
                if(focus==3 && count()==0) {detail=3;radar();}
                else {draw_title();page();}
            } else if(detail==4) observer_page();
            else if(detail==3) {
                resolve_selection(count());
                if(selected>=0) {from_radar=1;detail=2;message_index=0;station_detail();} else radar();
            } else if(detail==2) station_detail();
            else if(focus==3 && count()==0) {detail=3;radar();}
            else if(focus==3 && count()>0) {
                resolve_selection(count());
                if(selected>=0) { from_radar=0; detail=2; message_index=0;station_detail(); }
                else page();
            } else page();
            return;
        }
        if(type==EV_PRESS && key==K_STAR && detail && focus==3) {
            if(detail==4) observer_page(); else if(detail==3) radar(); else if(detail==2) station_detail(); else page();
            return;
        }
        if(type==EV_PRESS && key==K_HASH && focus==3) {
            if(detail==0 || detail==1) {detail=3;radar();return;}
            if(detail==3) {detail=4;observer_page();return;}
        }
        if(detail==2) {
            if(key==K_UP || key==K_DOWN) {
                cec_aprs_msg_t m={0};int n=station_messages(chosen,0,&m);
                if(n>1) {message_index=(message_index+n+(key==K_DOWN?1:-1))%n;station_detail();}
            }
            return;
        }
        if(detail==3 && type==EV_PRESS && key==K_3) {nav_mode=(nav_mode+1u)%4u;radar();return;}
        if(detail==3 && type==EV_PRESS && key==K_4) {course_mode=!course_mode;radar();return;}
        if(detail==3 && (key==K_1 || key==K_2)) {
            int z=zoom+(key==K_2?1:-1);
            if(z>=0 && z<(int)(sizeof ranges/sizeof ranges[0])) {zoom=z;radar();}
            return;
        }
        if(key==K_UP || key==K_DOWN) step=detail?(key==K_UP?-1:1):(key==K_UP?-2:2);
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
    if(old/2!=focus/2) row(old/2);
    row(focus/2);
    dk_log("focus %d",focus);
}
static const cec_app_cb_t callbacks={.key=key_event,.tick=radar_tick,.event=ui_event};
const void *dock_main(int entry) {
    dk_modules();
    nav_fonts_init();
    focus=detail=page_start=from_radar=0; zoom=3;course_mode=true;nav_mode=0;
    selected=-1; chosen[0]=0;paint_mask=0;last_poll=0;
    home();
    return &callbacks;
}
