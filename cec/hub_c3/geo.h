/* SPDX-License-Identifier: GPL-3.0-only */
#ifndef ZLINK_GEO_H
#define ZLINK_GEO_H
#include <stdint.h>
#include <stdbool.h>
typedef struct { float (*sin)(float); float (*cos)(float); float (*sqrt)(float); float (*atan2)(float,float); } zl_math;
typedef struct { uint32_t metres; int bearing; } zl_result;
static inline bool zl_valid(int32_t lat,int32_t lon) {
    return lat>=-90000000 && lat<=90000000 && lon>=-180000000 && lon<=180000000;
}
static inline bool zl_geo(const zl_math *m,int32_t lat1,int32_t lon1,int32_t lat2,int32_t lon2,zl_result *out) {
    if(!zl_valid(lat1,lon1)||!zl_valid(lat2,lon2)) return false;
    const float rad=0.000000017453292519943295f;
    int32_t dl=lon2-lon1;
    if(dl>180000000) dl-=360000000;
    if(dl< -180000000) dl+=360000000;
    float p1=lat1*rad,p2=lat2*rad,d=(lat2-lat1)*rad,l=dl*rad;
    float s=m->sin(d*0.5f),t=m->sin(l*0.5f);
    float a=s*s+m->cos(p1)*m->cos(p2)*t*t;
    if(a<0) a=0;
    if(a>1) a=1;
    float dist=12742000.0f*m->atan2(m->sqrt(a),m->sqrt(1-a));
    out->metres=(uint32_t)(dist+0.5f);
    out->bearing=-1;
    if(lat1==90000000||lat1==-90000000||out->metres==0) return true;
    float y=m->sin(l)*m->cos(p2);
    // Stable near equal latitudes; avoids cancellation of two large terms.
    float h=m->sin(l*0.5f);
    float x=m->sin(d)+2*m->sin(p1)*m->cos(p2)*h*h;
    if(x*x+y*y<1e-12f && a>0.5f) return true;  // near antipode
    float deg=m->atan2(y,x)*57.29577951308232f;
    if(deg<0) deg+=360;
    out->bearing=((int)(deg+0.5f))%360;
    return true;
}
#endif
