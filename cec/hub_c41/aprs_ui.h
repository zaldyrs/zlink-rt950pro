/* SPDX-License-Identifier: GPL-3.0-only */
/* APRS native module only. No background TX, no direct SPI/register writes. */
enum { UI_MENU, UI_FIELDS, UI_NATIVE, UI_INBOX, UI_BEACON, UI_SMS, UI_EDIT, UI_RESULT, UI_MESSAGE };
static uint8_t ui_page,ui_row,ui_group,ui_return,ui_depth,ui_path[4],ui_result_back;
#if HUB_WRITE
static uint8_t ui_input;
#endif
#define UI_BG RGB565(3,12,23)
#define UI_SEL RGB565(24,65,78)
#define UI_AMBER RGB565(255,195,85)
static const char *const ui_menu[]={"Navigation","Heard stations","Messages","Beacon setup","Beacon type","Advanced","Native APRS setup","Manual beacon","Compose SMS"};
typedef struct {const char *label;uint8_t id,max,group;} ui_field;
static const ui_field ui_fields[]={
 {"Callsign",100,6,3},{"SSID",CEC_AS_SSID,15,3},{"Path",CEC_AS_PATH,4,3},
 {"Symbol",CEC_AS_SYMBOL,4,3},{"Position",CEC_AS_GPSPOS,1,3},{"Comment",101,40,3},
 {"Mode",CEC_AS_TIMING,1,4},{"Interval",CEC_AS_INTERVAL,9,4},
 {"APRS",CEC_AS_ON,1,5},{"Slot",CEC_AS_SLOT,2,5},{"TX delay",CEC_AS_TXDELAY,8,5},
 {"Message ACK",CEC_AS_MSGACK,1,5},{"RX popup",CEC_AS_POPUP,1,5},{"Mute",CEC_AS_MUTE,1,5}};
static bool ui_api(void) {return aprs && aprs->h.ver>=2 && aprs->get && aprs->text;}
static const ui_field *ui_field_at(int row) {
    for(unsigned i=0;i<sizeof ui_fields/sizeof *ui_fields;i++)
        if(ui_fields[i].group==ui_group && row--==0) return &ui_fields[i];
    return 0;
}
static int ui_field_count(void){int n=0;while(ui_field_at(n))n++;return n;}
static bool ui_native_node(const uint8_t *p,int d,cec_cfg_t *n) {
    return sys && sys->h.ver>=5 && sys->cfg_info && sys->cfg_info(p,d,n)==0;
}
static bool ui_native_open(void) {
    cec_cfg_t n={0};
    if(!ui_native_node(ui_path,0,&n) || n.type!=CEC_CFG_SUB) return false;
    for(int i=0;i<n.n && i<64;i++){
        cec_cfg_t c={0};ui_path[0]=i;
        if(ui_native_node(ui_path,1,&c)&&c.type==CEC_CFG_SUB&&!strcmp(c.name,"APRS")) {ui_depth=1;return true;}
    }
    return false;
}
static int ui_messages(void) {
    int n=aprs && aprs->msg_count && aprs->msg?aprs->msg_count():0;
    return n<0?0:n>8?8:n;
}
static void ui_clip(int y,int x,int w,const char *s,int f,uint16_t bg,uint16_t fg) {
    char b[80];unsigned i=0;
    while(s[i] && i<sizeof b-1){char c=s[i];b[i++]=c>=32&&c<=126?c:'?';}
    b[i]=0;while(i && nav_width(b,f)>w)b[--i]=0;
    nav_text(y,x,b,f,bg,fg);
}
static void ui_line(int y,const char *a,const char *b,bool sel) {
    uint16_t bg=sel?UI_SEL:UI_BG;
    gfx->canvas_open(0,240,y,y+38,bg);
    ui_clip(y+3,8,224,a,NAV_BODY,bg,sel?TEAL:C_WHITE);
    if(b && *b)ui_clip(y+20,8,224,b,NAV_LABEL,bg,ICE);
    gfx->canvas_flush();
}
static void ui_wrap(int top,const char *s,uint16_t fg) {
    char line[80];int n=0;
    for(int y=top;y<=top+100&&*s;y+=20){
        n=0;while(*s&&n<(int)sizeof line-1){
            char c=*s;line[n++]=c>=32&&c<=126?c:'?';line[n]=0;
            if(nav_width(line,NAV_BODY)>224){line[--n]=0;break;}s++;
        }
        if(!n)break;
        gfx->canvas_open(0,240,y,y+20,UI_BG);nav_text(y+2,8,line,NAV_BODY,UI_BG,fg);gfx->canvas_flush();
    }
}
static void ui_heading(const char *s,const char *help) {
    gfx->fill(20,0,240,300,UI_BG);
    gfx->canvas_open(0,240,20,56,UI_BG);
    ui_clip(23,8,224,s,NAV_TITLE,UI_BG,C_WHITE);
    gfx->hline(54,8,224,TEAL);gfx->canvas_flush();
    gfx->canvas_open(0,240,286,320,UI_BG);
    hub_center(120,286,17,232,help,NAV_LABEL,UI_BG,TEAL);
    hub_center(120,303,17,232,"EXIT Back",NAV_LABEL,UI_BG,ICE);
    gfx->canvas_flush();
}
static void ui_field_value(const ui_field *f,char *b,int n,int val) {
    if(!f || !ui_api()){dk_sprintf(b,n,"Unavailable");return;}
    if(f->id>=100){b[0]=0;if(aprs->text(f->id-100,b,n)<0)dk_sprintf(b,n,"Unavailable");b[n-1]=0;return;}
    int v=val<0?aprs->get(f->id):val;
    if(v<0||v>f->max){dk_sprintf(b,n,"Unavailable");return;}
    static const char *const path[]={"None","WIDE1-1","WIDE1-1,WIDE2-1","User path 1","User paths 1+2"};
    static const char *const sym[]={"Person","Bicycle","Car","Vehicle","Custom"};
    static const char *const intervals[]={"30 s","1 min","2 min","3 min","5 min","10 min","15 min","20 min","30 min","60 min"};
    static const int delays[]={100,150,200,250,300,400,500,750,1000};
    switch(f->id){
    case CEC_AS_SLOT:dk_sprintf(b,n,"VFO %c",'A'+v);break;
    case CEC_AS_PATH:dk_sprintf(b,n,"%s",path[v]);break;
    case CEC_AS_SYMBOL:dk_sprintf(b,n,"%s",sym[v]);break;
    case CEC_AS_INTERVAL:dk_sprintf(b,n,"%s",intervals[v]);break;
    case CEC_AS_TXDELAY:dk_sprintf(b,n,"%d ms",delays[v]);break;
    case CEC_AS_SSID:dk_sprintf(b,n,"%d",v);break;
    case CEC_AS_GPSPOS:dk_sprintf(b,n,"%s",v?"GPS":"Fixed");break;
    case CEC_AS_TIMING:dk_sprintf(b,n,"%s",v?"Timed":"Manual");break;
    default:dk_sprintf(b,n,"%s",v?"On":"Off");break;
    }
}
#if HUB_WRITE
/* Shared with the ticker storage, never active during navigation. */
#define ui_buf ui_scratch.edit
static bool ui_call_ok(const char *s,bool ssid) {
    int n=0;while((*s>='A'&&*s<='Z')||(*s>='0'&&*s<='9')){n++;s++;}
    if(n<1||n>6)return false;
    if(!*s)return true;
    if(!ssid||*s++!='-'||!*s)return false;
    int v=0,k=0;while(*s>='0'&&*s<='9'&&k<2){v=v*10+*s++-'0';k++;}
    return !*s&&v<=15;
}
static bool ui_printable(const char *s,unsigned limit,bool empty) {
    unsigned n=0;while(*s){if(*s<32||*s>126||++n>limit)return false;s++;}
    return empty||n>0;
}
static bool ui_editable(const ui_field *f) {
    return f&&ui_api()&&aprs->set&&aprs->set_text&&f->id!=CEC_AS_ON&&f->id!=CEC_AS_TIMING&&f->id!=CEC_AS_MSGACK;
}
static const char *ui_tx_check(bool sms,bool snapshot) {
    cec_aprsinfo_t a={0};cec_vfo_cfg_t v={0};cec_gps_t g={0};char call[8]={0};
    if(!ui_api()||aprs->h.ver<3||!aprs->info||!radio||!radio->vfo_get||!radio->tx_allowed||
       (sms?!aprs->send:!aprs->beacon_now))return "Native TX unavailable";
    if(aprs->info(&a)||!a.on)return "APRS off";
    if(a.busy||a.timing||a.digipeat||a.tnc_mode||aprs->get(CEC_AS_TIMING)!=0)return "Busy or automatic mode";
    if(aprs->get(CEC_AS_MSGACK)!=0)return "Disable auto ACK first";
    int slot=aprs->get(CEC_AS_SLOT),ssid=aprs->get(CEC_AS_SSID);
    if(slot<0||slot>2||ssid<0||ssid>15||aprs->text(CEC_AT_CALL,call,7)<1||!ui_call_ok(call,false))return "Invalid identity or slot";
    if(radio->vfo_get(slot,&v)||!v.tx_f10||v.rx_f10!=v.tx_f10||v.dir||v.mod!=RX_FM||v.power!=PWR_LOW||
       v.tx_tone_type||v.rx_tone_type||!radio->tx_allowed(v.tx_f10))return "Use allowed low-power FM simplex";
    if(!sms&&(aprs->get(CEC_AS_GPSPOS)!=1||!a.gps_fix||!gps||!gps->get||!gps->get(&g)||!g.fix||
        g.lat<-90000000||g.lat>90000000||g.lon<-180000000||g.lon>180000000))return "Live GPS required";
    if(sms&&(!ui_call_ok(ui_buf.to,true)||!ui_printable(ui_buf.text,67,false)))return "Invalid SMS";
    if(snapshot&&(v.tx_f10!=ui_buf.freq||slot!=ui_buf.slot||ssid!=ui_buf.ssid||strcmp(call,ui_buf.call)))return "Settings changed; open again";
    if(!snapshot){ui_buf.freq=v.tx_f10;ui_buf.slot=slot;ui_buf.ssid=ssid;memcpy(ui_buf.call,call,7);}
    return 0;
}
static void ui_result(const char *message,int back) {
    ui_result_back=back;ui_page=UI_RESULT;
    dk_sprintf(ui_buf.text,sizeof ui_buf.text,"%s",message);
}
static void ui_input_start(int kind,const char *title,char *buf,unsigned max,unsigned flags) {
    ui_input=kind;ui_buf.req=(cec_input_req_t){title,buf,max,flags};
    if(!dk->text_input||dk->text_input(&ui_buf.req)!=0){ui_input=0;ui_result("Input unavailable",UI_MENU);}
}
#endif
static void ui_draw(void) {
    int n=0;const char *title="APRS";char b[80];cec_cfg_t root={0};
    if(ui_page==UI_MENU){n=sizeof ui_menu/sizeof *ui_menu;title="APRS options";}
    else if(ui_page==UI_FIELDS){n=ui_field_count();title=ui_menu[ui_group];}
    else if(ui_page==UI_NATIVE){title="Native setup (read only)";if(ui_depth&&ui_native_node(ui_path,ui_depth,&root)&&root.type==CEC_CFG_SUB){n=root.n;title=root.name;}}
    else if(ui_page==UI_INBOX){n=ui_messages();title="Received messages";}
    if(ui_page==UI_MESSAGE){
        cec_aprs_msg_t m={0};int count=ui_messages();
        if(ui_row<count&&aprs->msg(count-1-ui_row,&m)){m.from[sizeof m.from-1]=0;m.text[sizeof m.text-1]=0;ui_heading(m.from,"Received message");ui_wrap(72,m.text,C_WHITE);}
        else {ui_heading("Message","");ui_line(72,"No longer available",0,false);}return;
    }
    if(ui_page<=UI_INBOX){
        ui_heading(title,ui_page==UI_FIELDS?(HUB_WRITE?"MENU Edit / arrows":"Read only / arrows"):"MENU Open / arrows");
        if(!n){ui_line(72,"Nothing available",0,false);return;}
        if(ui_row>=n)ui_row=n-1;
        int start=(ui_row/6)*6;
        for(int i=start;i<n&&i<start+6;i++){
            const char *a="";b[0]=0;cec_cfg_t c={0};cec_aprs_msg_t m={0};
            if(ui_page==UI_MENU)a=ui_menu[i];
            if(ui_page==UI_FIELDS){const ui_field *f=ui_field_at(i);a=f->label;ui_field_value(f,b,sizeof b,-1);}
            if(ui_page==UI_NATIVE&&ui_depth<sizeof ui_path){ui_path[ui_depth]=i;if(ui_native_node(ui_path,ui_depth+1,&c)){a=c.name;
                if(c.type==CEC_CFG_SUB)dk_sprintf(b,sizeof b,">");
                else if(c.type==CEC_CFG_OPT)dk_sprintf(b,sizeof b,"%s",c.label);
                else if(c.type==CEC_CFG_EDIT&&sys->cfg_text)sys->cfg_text(ui_path,ui_depth+1,b);
                else dk_sprintf(b,sizeof b,"Native action (read only)");}}
            if(ui_page==UI_INBOX&&aprs->msg(n-1-i,&m)){m.from[sizeof m.from-1]=0;m.text[sizeof m.text-1]=0;a=m.from;dk_sprintf(b,sizeof b,"%s",m.text);}
            ui_line(56+38*(i-start),a,b,i==ui_row);
        }
        dk_log("aprs ui page %u row %u",ui_page,ui_row);return;
    }
#if HUB_WRITE
    if(ui_page==UI_RESULT){ui_heading("Result","");ui_wrap(72,ui_buf.text,C_WHITE);return;}
    if(ui_page==UI_EDIT){
        const ui_field *f=ui_field_at(ui_row);ui_heading(f?f->label:"Edit","MENU Save / EXIT Cancel");
        if(f){if(f->id>=100)dk_sprintf(b,sizeof b,"%s",ui_buf.text);else ui_field_value(f,b,sizeof b,ui_buf.value);
            ui_line(70,"New value",b,true);ui_line(116,"Only this setting will change",0,false);}
        return;
    }
    if(ui_page==UI_BEACON||ui_page==UI_SMS){
        bool sms=ui_page==UI_SMS;
        const char *why=ui_tx_check(sms,true);
        ui_heading(sms?"Confirm SMS":"Confirm beacon",why?"EXIT Cancel":"MENU Transmit once");
        if(why){ui_line(72,"Blocked",why,false);return;}
        dk_sprintf(b,sizeof b,"%s-%u  VFO %c",ui_buf.call,ui_buf.ssid,'A'+ui_buf.slot);
        ui_line(60,"Transmit identity",b,false);
        dk_sprintf(b,sizeof b,"%u.%05u MHz",(unsigned)(ui_buf.freq/100000),(unsigned)(ui_buf.freq%100000));
        ui_line(102,"Low-power FM simplex",b,false);
        if(sms){ui_line(144,ui_buf.to,0,false);ui_wrap(180,ui_buf.text,C_WHITE);}
        else ui_line(144,"Live GPS position","Single native beacon",false);
        ui_line(234,"Confirm only if authorized",0,false);
        return;
    }
#else
    ui_heading(ui_page==UI_BEACON?"Manual beacon":"Compose SMS","Read only");
    ui_line(72,"TX not enabled in this build","Planned for v0.4.2",false);
#endif
}
static void ui_open(int page) {
    ui_return=detail==1?1:3;detail=5;ui_page=page;ui_row=0;ui_depth=0;
#if HUB_WRITE
    memset(&ui_buf,0,sizeof ui_buf);
    if(page==UI_BEACON){const char *why=ui_tx_check(false,false);if(why)ui_result(why,UI_MENU);}
#endif
    ui_draw();
}
static void ui_back(void) {
    if(ui_page==UI_MENU){detail=ui_return;if(detail==3)radar();else {draw_title();page();}return;}
    if(ui_page==UI_NATIVE&&ui_depth>1){ui_depth--;ui_row=0;ui_draw();return;}
    if(ui_page==UI_MESSAGE){ui_page=UI_INBOX;ui_draw();return;}
    if(ui_page==UI_EDIT){ui_page=UI_FIELDS;ui_draw();return;}
    if(ui_page==UI_RESULT){ui_page=ui_result_back;ui_draw();return;}
    ui_page=UI_MENU;ui_row=0;ui_draw();
}
static void ui_key(uint8_t type,uint8_t key) {
    if(type!=EV_PRESS&&type!=EV_REPEAT)return;
#if HUB_WRITE
    if(ui_input)return;
#endif
    if(type==EV_PRESS&&key==K_EXIT){ui_back();return;}
    int step=key==K_UP||key==K_LEFT?-1:key==K_DOWN||key==K_RIGHT?1:0;
    if(step){
#if HUB_WRITE
        if(ui_page==UI_EDIT){const ui_field *f=ui_field_at(ui_row);if(f&&f->id<100){
            int max=f->id==CEC_AS_PATH?2:f->id==CEC_AS_SYMBOL?3:f->id==CEC_AS_GPSPOS?1:f->max;
            int v=ui_buf.value+step;if(v>=0&&v<=max)ui_buf.value=v;ui_draw();}return;}
#endif
        if(ui_page<=UI_INBOX){int v=ui_row+step;if(v>=0&&v<255)ui_row=v;ui_draw();}return;
    }
    if(type!=EV_PRESS||key!=K_MENU)return;
    if(ui_page==UI_MENU){
        int item=ui_row;ui_row=0;
        if(item<2){detail=item==0?3:1;if(detail==3)radar();else{draw_title();page();}return;}
        if(item==2)ui_page=UI_INBOX;
        else if(item<=5){ui_group=item;ui_page=UI_FIELDS;}
        else if(item==6){ui_page=UI_NATIVE;ui_depth=0;ui_native_open();}
        else if(item==7){ui_page=UI_BEACON;
#if HUB_WRITE
            memset(&ui_buf,0,sizeof ui_buf);const char *why=ui_tx_check(false,false);if(why)ui_result(why,UI_MENU);
#endif
        }else if(item==8){ui_page=UI_SMS;
#if HUB_WRITE
            memset(&ui_buf,0,sizeof ui_buf);ui_input_start(2,"Destination callsign",ui_buf.to,sizeof ui_buf.to,CEC_TI_UPPER|CEC_TI_NOSPACE);if(ui_input)return;
#endif
        }
    }else if(ui_page==UI_INBOX){if(ui_messages()){ui_page=UI_MESSAGE;}}else if(ui_page==UI_NATIVE&&ui_depth&&ui_depth<sizeof ui_path-1){
        cec_cfg_t c={0};ui_path[ui_depth]=ui_row;
        if(ui_native_node(ui_path,ui_depth+1,&c)&&c.type==CEC_CFG_SUB){ui_depth++;ui_row=0;}
    }
#if HUB_WRITE
    else if(ui_page==UI_FIELDS){
        const ui_field *f=ui_field_at(ui_row);
        if(ui_editable(f)){memset(&ui_buf,0,sizeof ui_buf);ui_page=UI_EDIT;
            if(f->id>=100){ui_field_value(f,ui_buf.text,sizeof ui_buf.text,-1);
                ui_input_start(1,f->label,ui_buf.text,f->max+1,f->id==100?CEC_TI_UPPER|CEC_TI_NOSPACE:0);if(ui_input)return;}
            else {int v=aprs->get(f->id);if(v<0||v>f->max)ui_result("Setting unavailable",UI_FIELDS);else ui_buf.value=v;}
        }
    }else if(ui_page==UI_EDIT){
        const ui_field *f=ui_field_at(ui_row);int rc=-1;bool verify=false;
        if(ui_editable(f)){
            if(f->id>=100){if((f->id==100?ui_call_ok(ui_buf.text,false):ui_printable(ui_buf.text,40,true))){
                char read[41]={0};rc=aprs->set_text(f->id-100,ui_buf.text);
                verify=rc==0&&aprs->text(f->id-100,read,sizeof read)>=0&&!strcmp(read,ui_buf.text);}}
            else if(ui_buf.value<=f->max && (f->id!=CEC_AS_PATH||ui_buf.value<=2)&&(f->id!=CEC_AS_SYMBOL||ui_buf.value<=3)){
                rc=aprs->set(f->id,ui_buf.value);verify=rc==0&&aprs->get(f->id)==ui_buf.value;}
        }
        dk_log("aprs save rc %d verified %d",rc,verify);
        ui_result(verify?"Saved and read back":rc==0?"Readback mismatch":"Not saved",UI_FIELDS);
    }else if(ui_page==UI_BEACON||ui_page==UI_SMS){
        bool sms=ui_page==UI_SMS;
        const char *why=ui_tx_check(sms,true);
        if(why)ui_result(why,UI_MENU);
        else {int rc=sms?aprs->send(ui_buf.to,ui_buf.text):aprs->beacon_now();
            dk_log("aprs explicit request rc %d",rc);
            ui_result(rc==0?"Queued (not delivery proof)":rc==-2?"APRS off":rc==-3?"Native busy":rc==-4?"Permission denied":"Request rejected",UI_MENU);}
    }
#endif
    ui_draw();
}
static void ui_event(uint32_t ev,uint32_t arg) {
#if HUB_WRITE
    if(detail!=5)return;
    if(ev==CEC_AE_INPUT_DONE&&ui_input){
        int kind=ui_input;ui_input=0;
        if(!arg){ui_page=kind==1?UI_FIELDS:UI_MENU;ui_draw();return;}
        if(kind==2){ui_input_start(3,"Message text",ui_buf.text,sizeof ui_buf.text,0);if(ui_input)return;}
        if(kind==3){const char *why=ui_tx_check(true,false);if(why)ui_result(why,UI_MENU);}
        ui_draw();
    }else if(ev==CEC_AE_RESUME&&!ui_input)ui_draw();
#else
    (void)ev;(void)arg;
#endif
}
