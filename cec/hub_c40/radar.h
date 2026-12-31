/* SPDX-License-Identifier: GPL-3.0-only */
#ifndef ZLINK_RADAR_H
#define ZLINK_RADAR_H
#include "geo.h"
#define ZL_RADAR_R 79
typedef struct { int x,y; } zl_dot;
static inline bool zl_plot(const zl_math *m,zl_result p,uint32_t range,zl_dot *dot) {
    if(!range || p.metres>range) return false;
    if(!p.metres) {dot->x=0;dot->y=0;return true;}
    if(p.bearing<0 || p.bearing>=360) return false;
    float angle=p.bearing*0.017453292519943295f;
    float radius=(float)p.metres*ZL_RADAR_R/(float)range;
    float x=radius*m->sin(angle), y=-radius*m->cos(angle);
    dot->x=(int)(x+(x<0?-0.5f:0.5f));
    dot->y=(int)(y+(y<0?-0.5f:0.5f));
    return true;
}
#endif
