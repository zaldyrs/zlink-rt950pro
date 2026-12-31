/* SPDX-License-Identifier: GPL-3.0-only */
/* Emulator-only package; never install on a physical radio. */
#define dock_main production_main
#include "../hub_c2/main.c"
#undef dock_main
static int total=9, offset=0, gps_mode=1;
static int fixture_count(void) { return total; }
static bool fixture_heard(int i,cec_aprs_st_t *st) {
    if(i<0 || i>=total) return false;
    *st=(cec_aprs_st_t){0};
    dk_sprintf(st->call,sizeof st->call,"TEST%d",i+offset);
    st->age_s=20+i;
    st->has_pos=(i!=1);
    st->lat=0; st->lon=i==2?181000000:1000000;
    st->course=90; st->speed=25;
    return true;
}
static bool fixture_gps(cec_gps_t *g) {
    *g=(cec_gps_t){.fix=gps_mode==1,.lat=0,.lon=0};
    return gps_mode!=0;
}
static bool fixture_where(cec_where_t *w) {
    *w=(cec_where_t){.src=CEC_WH_MANAGER,.lat_e6=0,.lon_e6=0,.unix_s=1000};
    return gps_mode==2;
}
static bool fixture_clock(cec_clock_t *c) {
    *c=(cec_clock_t){.valid=1,.unix_s=1120}; return true;
}
static const cec_aprs_t fake_aprs={.heard_count=fixture_count,.heard=fixture_heard};
static const cec_gps_mod_t fake_gps={.h={.ver=2},.get=fixture_gps,.where=fixture_where,.clock=fixture_clock};
static bool geo_case(const zl_math *m,int a,int b,int c,int d,uint32_t min,uint32_t max,int bearing) {
    zl_result r;
    return zl_geo(m,a,b,c,d,&r) && r.metres>=min && r.metres<=max && r.bearing==bearing;
}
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
    aprs=&fake_aprs; gps=&fake_gps;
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
    dk_log(ok?"C2 fixtures PASS":"C2 fixtures FAIL");
    return cb;
}
