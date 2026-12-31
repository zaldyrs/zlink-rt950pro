/* SPDX-License-Identifier: GPL-3.0-only */
/* Emulator-only package; never install on a physical radio. */
#define dock_main production_main
#include "../hub_c42/main.c"
#undef dock_main
static int total=9, offset=0, gps_mode=1;
static int32_t gps_lat,remote_delta;
static int motion_test;
static bool moving_course,rotation_test;
static int fake_sat_used=8;
static char prior_distance[12];
static radar_dot prior_selected,prior_other;
static int fixture_count(void) { return total; }
static bool fixture_heard(int i,cec_aprs_st_t *st) {
    if(i<0 || i>=total) return false;
    *st=(cec_aprs_st_t){0};
    dk_sprintf(st->call,sizeof st->call,"TEST%d",i+offset);
    st->age_s=20+i;
    st->has_pos=(i!=1);
    static const int32_t lats[]={0,0,0,10000,0,-10000,0,100000,10000};
    static const int32_t lons[]={0,0,181000000,0,10000,0,-10000,0,10000};
    st->lat=lats[i%9]+(i==8?remote_delta:0); st->lon=lons[i%9];
    st->course=90; st->speed=25;
    st->type='P'; st->symtab='/'; st->sym='>';
    if(i==0) dk_sprintf(st->comment,sizeof st->comment,"Nearest fixture comment: long text tests independent ticker movement");
    if(i==8) dk_sprintf(st->comment,sizeof st->comment,"Fixture comment: field radio status and test text");
    return true;
}
static bool fixture_gps(cec_gps_t *g) {
    *g=(cec_gps_t){.fix=gps_mode==1,.lat=gps_lat,.lon=0,.speed_kn10=moving_course?20:0,.course=90};
    return gps_mode!=0;
}
static bool fixture_info(cec_gps_info_t *info) {
    *info=(cec_gps_info_t){.fix_mode=gps_mode==1?3:1,.sats_used=gps_mode==1?fake_sat_used:0,.sats_view=14,.nmea_lines=20};
    return gps_mode!=0;
}
static bool fixture_where(cec_where_t *w) {
    *w=(cec_where_t){.src=CEC_WH_MANAGER,.lat_e6=0,.lon_e6=0,.unix_s=1000};
    return gps_mode==2;
}
static bool fixture_clock(cec_clock_t *c) {
    *c=(cec_clock_t){.valid=1,.unix_s=1120}; return true;
}
static int fixture_msg_count(void) {return 3;}
static bool fixture_msg(int i,cec_aprs_msg_t *m) {
    if(i<0 || i>2) return false;
    *m=(cec_aprs_msg_t){0};
    dk_sprintf(m->from,sizeof m->from,"%s",i==1?"OTHER":"TEST8");
    dk_sprintf(m->text,sizeof m->text,"%s",i==0?"First received test message":i==1?"Unrelated sender":"Second received test message");
    return true;
}
static const uint8_t fake_values[CEC_AS_N]={1,1,7,2,2,0,4,7,1,0,0,0};
#if HUB_WRITE
static uint8_t fake_ssid=7, fake_ack=0;
#endif
static int fixture_get(int id){
#if HUB_WRITE
    if(id==CEC_AS_SSID)return fake_ssid;
    if(id==CEC_AS_MSGACK)return fake_ack;
#endif
    return id>=0&&id<CEC_AS_N?fake_values[id]:-1;
}
static int fixture_text(int id,char *b,int n){if(id<0||id>1||n<1)return -1;dk_sprintf(b,n,"%s",id?"Fixture comment":"TEST1");return strlen(b);}
static int fixture_aprs_info(cec_aprsinfo_t *a){*a=(cec_aprsinfo_t){.on=1,.gps_fix=1,.heard=9};return 0;}
#if HUB_WRITE
static int fixture_set(int id,int v){if(id!=CEC_AS_SSID||v<0||v>15)return -1;fake_ssid=v;return 0;}
static int fixture_set_text(int id,const char *s){(void)id;(void)s;return -1;}
static int fixture_beacon(void){dk_log("fixture beacon queued");return 0;}
static int fixture_send(const char *to,const char *s){dk_log("fixture SMS queued %s %s",to,s);return 0;}
static int fixture_vfo(int slot,cec_vfo_cfg_t *v){if(slot!=1)return -1;*v=(cec_vfo_cfg_t){.rx_f10=14439000,.tx_f10=14439000,.power=PWR_LOW};return 0;}
static bool fixture_allowed(uint32_t f){return f==14439000;}
static const cec_radio_t fake_radio={.h={.ver=4},.vfo_get=fixture_vfo,.tx_allowed=fixture_allowed};
#endif
static const cec_aprs_t fake_aprs={.h={.ver=3},.get=fixture_get,.text=fixture_text,.info=fixture_aprs_info,
#if HUB_WRITE
.set=fixture_set,.set_text=fixture_set_text,.beacon_now=fixture_beacon,.send=fixture_send,
#endif
.heard_count=fixture_count,.heard=fixture_heard,.msg_count=fixture_msg_count,.msg=fixture_msg};
static const cec_gps_mod_t fake_gps={.h={.ver=2},.get=fixture_gps,.info=fixture_info,.where=fixture_where,.clock=fixture_clock};
static bool geo_case(const zl_math *m,int a,int b,int c,int d,uint32_t min,uint32_t max,int bearing) {
    zl_result r;
    return zl_geo(m,a,b,c,d,&r) && r.metres>=min && r.metres<=max && r.bearing==bearing;
}
static void fixture_key(uint8_t type,uint8_t key) {
    if(type==EV_PRESS && key==K_AB) {total=total?0:9;return;}
    if(type==EV_PRESS && detail==3) {
        if(key==K_VM) {fake_sat_used=fake_sat_used==8?11:8;return;}
        if(key==K_0) {moving_course=!moving_course;if(moving_course) {prior_selected=shown.dots[0];rotation_test=true;}return;}
        if(key==K_SIDE_A || key==K_SIDE_B || key==K_6) {gps_mode=key==K_SIDE_A?0:key==K_SIDE_B?2:1;return;}
        if(key==K_7 || key==K_8 || key==K_9) {
            memcpy(prior_distance,shown.distance,sizeof prior_distance);
            prior_selected=shown.dots[0];prior_other=shown.dots[1];
            if(key==K_7) gps_lat=5000;
            else if(key==K_8) remote_delta=5000;
            else {gps_lat=0;remote_delta=0;}
            motion_test=key==K_7?1:key==K_8?2:3;
            return;
        }
    }
    key_event(type,key);
    if(type==EV_PRESS && detail==3 && (key==K_UP || key==K_DOWN || key==K_LEFT || key==K_RIGHT))
        dk_log("fixture selected %d range %u",selected,ranges[zoom]);
}
static void fixture_tick(void) {
    radar_tick();
    if(rotation_test && !paint_mask && shown.rotation==90 && shown.used && shown.dots[0].selected) {
        int dx=(int)shown.dots[0].x-CX-((int)prior_selected.y-CY);
        int dy=(int)shown.dots[0].y-CY+((int)prior_selected.x-CX);
        dk_log(dx>=-1 && dx<=1 && dy>=-1 && dy<=1?"fixture rotation PASS":"fixture rotation FAIL");
        rotation_test=false;
    }
    if(motion_test && !paint_mask && shown.used>=2 && shown.dots[0].selected &&
        ((motion_test==3 && memcmp(&shown.dots[1],&prior_other,sizeof prior_other)) ||
         (motion_test!=3 && strcmp(shown.distance,prior_distance) &&
          memcmp(&shown.dots[0],&prior_selected,sizeof prior_selected)))) {
        dk_log("fixture motion %d PASS",motion_test);motion_test=0;
    }
}
static const cec_app_cb_t fixture_callbacks={.key=fixture_key,.tick=fixture_tick,.event=ui_event};
const void *dock_main(int entry) {
    const void *cb=production_main(entry);
    if(!mathf) { dk_log("fixtures FAIL math"); return cb; }
    zl_math m={mathf->sinf,mathf->cosf,mathf->sqrtf,mathf->atan2f};
    zl_result r;
    bool ok=geo_case(&m,0,0,0,1000000,111190,111200,90)
        && geo_case(&m,0,0,1000000,0,111190,111200,0)
        && geo_case(&m,0,179000000,0,-179000000,222380,222400,90)
        && geo_case(&m,0,0,0,0,0,0,-1)
        && geo_case(&m,0,0,0,180000000,20014900,20015200,-1)
        && geo_case(&m,90000000,0,89000000,0,111190,111200,-1)
        && !zl_geo(&m,91000000,0,0,0,&r);
    zl_dot dot;
    ok=ok && zl_plot(&m,(zl_result){5000,0},5000,&dot) && dot.x==0 && dot.y==-ZL_RADAR_R
        && zl_plot(&m,(zl_result){5000,90},5000,&dot) && dot.x==ZL_RADAR_R && dot.y==0
        && zl_plot(&m,(zl_result){5000,180},5000,&dot) && dot.x==0 && dot.y==ZL_RADAR_R
        && zl_plot(&m,(zl_result){5000,270},5000,&dot) && dot.x==-ZL_RADAR_R && dot.y==0
        && zl_plot(&m,(zl_result){0,-1},5000,&dot) && !dot.x && !dot.y
        && !zl_plot(&m,(zl_result){5001,90},5000,&dot)
        && !zl_plot(&m,(zl_result){1,-1},5000,&dot)
        && !zl_plot(&m,(zl_result){1,90},0,&dot);
    char grid[7];cec_aprs_msg_t msg={0};
    ok=ok && station_grid(0,0,grid) && !strcmp(grid,"JJ00aa")
        && station_grid(-90000000,-180000000,grid) && !strcmp(grid,"AA00aa")
        && station_grid(90000000,180000000,grid) && !strcmp(grid,"RR99xx")
        && !station_grid(91000000,0,grid);
    aprs=&fake_aprs; gps=&fake_gps;
#if HUB_WRITE
    radio=&fake_radio;
    memset(&ui_buf,0,sizeof ui_buf);
    bool guard=ui_tx_check(false,false)==0;
    fake_ack=1;guard=guard&&ui_tx_check(false,true)!=0;fake_ack=0;
    fake_ssid=8;guard=guard&&ui_tx_check(false,true)!=0;fake_ssid=7;
    gps_mode=0;guard=guard&&ui_tx_check(false,true)!=0;gps_mode=1;
    dk_sprintf(ui_buf.to,sizeof ui_buf.to,"TEST2-7");dk_sprintf(ui_buf.text,sizeof ui_buf.text,"Fixture only");
    guard=guard&&ui_tx_check(true,false)==0&&ui_tx_check(true,true)==0;
    ui_buf.to[0]='!';guard=guard&&ui_tx_check(true,true)!=0;
    dk_log(guard?"C4.2 TX guard PASS":"C4.2 TX guard FAIL");
#endif
    ok=ok && station_messages("TEST8",1,&msg)==2 && !strcmp(msg.text,"Second received test message")
        && station_messages("TEST7",0,&msg)==0;

    focus=3;
    cec_aprs_st_t st={0};
    ok=ok && count()==9 && read_station(0,&st) && positioned(&st)
        && read_station(1,&st) && !positioned(&st)
        && read_station(2,&st) && !positioned(&st);
    select_station(8); total=10; resolve_selection(count());
    ok=ok && selected==8 && !strcmp(chosen,"TEST8");
    offset=1; total=9; resolve_selection(count());
    ok=ok && selected==7 && !strcmp(chosen,"TEST8");
    total=4; resolve_selection(count()); ok=ok && selected==-1;
    total=0; ok=ok && count()==0;
    int32_t lat,lon; uint32_t age=0; bool age_valid;
    ok=ok && observer(&lat,&lon,&age,&age_valid) && !age_valid && lat==0 && lon==0;
    gps_mode=2;
    ok=ok && observer(&lat,&lon,&age,&age_valid) && age_valid && age==120;
    gps_mode=0; ok=ok && !observer(&lat,&lon,&age,&age_valid);
    total=9; offset=0; gps_mode=1;
    focus=0; chosen[0]=0; selected=-1;
    dk_log(ok?"C3 fixtures PASS":"C3 fixtures FAIL");
    return &fixture_callbacks;
}
