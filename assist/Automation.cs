// Workflows adapted from Rogue Lineage Assist Tool (MIT). See NOTICE.md.
using System;
using System.Linq;
using System.Threading;
using System.Diagnostics;
using System.Drawing;
using System.Windows.Forms;
using System.Runtime.InteropServices;
using System.Collections.Generic;

class Spot {
    public int x,y,width,height;
    public string sample="";
}
class Step {
    public string key="",item="";
    public int clicks=1;
}
class Recipe {
    public int count=1,gap=150,pick=250,wait=1000,after=300,arrive=120,hold=60;
    public int playWait=3000,chairWait=500,farmWait=110000,menuWait=15000;
    public int low=0,high=0,gHold=200,gGap=20,chargeWait=500,rest=100;
    public bool weapons=false,nudge=false,sound=false;
    public int middle=100;
    public double match=0.99;
    public string key="1";
    public Step[] steps=new Step[0];
    public Dictionary<string,Spot> points=new Dictionary<string,Spot>();
}
class Automation {
    [DllImport("user32.dll")] static extern void keybd_event(byte key,byte scan,uint flags,UIntPtr extra);
    [DllImport("user32.dll")] static extern uint MapVirtualKeyW(uint key,uint type);
    [DllImport("user32.dll")] static extern void mouse_event(uint flags,uint x,uint y,uint data,UIntPtr extra);
    static readonly ManualResetEvent stop=new ManualResetEvent(false);
    static Thread task;
    public static volatile string Mode="";
    public static bool Running {get{return task!=null&&task.IsAlive;}}
    public static void Cancel(){stop.Set();}
    public static void WaitStopped(){if(Running)task.Join(1500);}
    public static int Key(char c){return c=='-'?189:c=='='?187:(int)c;}
    static int Slot(string s){
        if(s==null||s.Length!=1||!Scanner.Keys.Contains(s))throw new Exception("Choose a valid hotbar key.");
        return Key(s[0]);
    }
    readonly Message m;
    readonly Recipe r;
    Rectangle window;
    int done;
    Sound sound;
    long seatedMs;
    bool failedAlert;
    string Heard(){return sound==null?"":" · "+sound.casts+" casts heard · "+sound.dings+" dings · match "+sound.score.ToString("0.00");}
    void Notify(string text,bool screenshot=false){
        if(m.hook!=""&&!stop.WaitOne(0)&&!Alerts.Send(m.hook,text,screenshot))failedAlert=true;
    }
    List<string> trace;
    Automation(Message msg){m=msg;r=m.recipe;}
    public static void Begin(Message m){
        if(Running||m.recipe==null)return;
        Mode=m.mode;stop.Reset();
        task=new Thread(new Automation(m).Run){IsBackground=true};task.Start();
    }
    void Report(string why,bool active){
        Worker.Post(new{kind="run",mode=m.mode,running=active,count=done,message=why});
    }
    void Check(){
        if(trace!=null)return;
        if(stop.WaitOne(0)||Worker.GetAsyncKeyState(27)<0)throw new Exception("Stopped");
        if(!Worker.Foreground()||window.IsEmpty||window!=Worker.Rect())throw new Exception("Stopped · game focus or window changed");
    }
    void Wait(int ms){
        if(trace!=null)return;
        var watch=Stopwatch.StartNew();
        ms=Math.Min(3600000,Math.Max(0,ms));
        for(;;){
            Check();if(sound!=null)sound.Pump();int left=ms-(int)watch.ElapsedMilliseconds;
            if(left<=0)return;
            stop.WaitOne(Math.Min(left,40));
        }
    }
    static void Send(int k,bool up){
        if(k==1)mouse_event(up?4u:2u,0,0,0,UIntPtr.Zero);
        else keybd_event((byte)k,(byte)MapVirtualKeyW((uint)k,0),up?2u:0u,UIntPtr.Zero);
    }
    void Tap(int k,int duration){
        if(trace!=null){trace.Add(k.ToString());return;}
        Check();
        if(k==1&&(!window.Contains(Cursor.Position)||!Worker.Owns(Cursor.Position)))throw new Exception("Cursor left the selected game");
        if(Worker.GetAsyncKeyState(k)<0)throw new Exception("Release the mouse or key first");
        Send(k,false);try{Wait(Math.Max(5,Math.Min(duration,5000)));}finally{Send(k,true);}
    }
    Point PointFor(string key){
        if(key=="center")return new Point(window.X+window.Width/2,window.Y+window.Height/2);
        Spot p;
        if(!r.points.TryGetValue(key,out p)||p.width!=window.Width||p.height!=window.Height||
           p.x<0||p.y<0||p.x>=window.Width||p.y>=window.Height)
            throw new Exception("Set "+key+" for this window size first");
        return new Point(window.X+p.x,window.Y+p.y);
    }
    // Compare the text and artwork around the taught point, never a full screenshot.
    byte[] Sample(Point p){
        Check();
        var box=new Rectangle(p.X-26,p.Y-18,52,36);
        if(!window.Contains(box)||!Worker.Owns(p))throw new Exception("Hover over the middle of the item card");
        using(var b=Worker.Region(box)){
            var bytes=new byte[52*36];
            for(int y=0;y<b.Height;y++)for(int x=0;x<b.Width;x++){
                var c=b.GetPixel(x,y);bytes[y*52+x]=(byte)((c.R+2*c.G+c.B)/4);
            }
            return bytes;
        }
    }
    void Learn(){
        var p=Cursor.Position;
        if(!window.Contains(p)||!Worker.Owns(p))throw new Exception("Hover inside the selected game");
        var spot=new Spot{x=p.X-window.X,y=p.Y-window.Y,width=window.Width,height=window.Height};
        if(m.point.StartsWith("item")){
            var pixels=Sample(p);
            if(pixels.Max()-pixels.Min()<45)throw new Exception("No recognizable card here. Hover over its text.");
            spot.sample=Convert.ToBase64String(pixels);
        }
        Worker.Post(new{kind="point",point=m.point,value=spot,mode=m.mode});
    }
    void Click(string key){
        if(trace!=null){trace.Add(key);return;}
        Check();
        var p=PointFor(key);
        if(r.nudge&&window.Contains(p.X+2,p.Y))Cursor.Position=new Point(p.X+2,p.Y);
        Cursor.Position=p;Wait(r.arrive);
        if(Cursor.Position!=p)throw new Exception("Pointer moved. Unlock the game cursor.");
        if(key.StartsWith("item")){
            var before=Convert.FromBase64String(r.points[key].sample);
            var now=Sample(p);
            if(before.Length!=now.Length||before.Zip(now,(a,b)=>Math.Abs(a-b)).Average()>9||
               before.Zip(now,(a,b)=>Math.Abs(a-b)).Count(d=>d>40)>35)
                throw new Exception("Learned item missing or changed. Check your inventory.");
        }
        Tap(1,r.hold);
    }
    void Select(Step s){
        if(s.item!="")Click(s.item);else Tap(Slot(s.key),30);
        Wait(r.pick);
    }
    void Prepare(){
        if(m.hook!=""&&!Alerts.Valid(m.hook))throw new Exception("Check the Discord webhook address");
        if(r.count<1||r.count>5000)throw new Exception("Choose 1–5000 rounds");
        if(m.mode=="day"){PointFor("play");Slot(r.key);}
        if(m.mode=="sell")foreach(var name in new[]{"merchant","item","appraise","confirm"})PointFor(name);
        if(m.mode=="brew"){
            PointFor("pot");PointFor("tool");
            if(r.steps.Length<1)throw new Exception("Add an ingredient");
            foreach(var s in r.steps){if(s.item!="")PointFor(s.item);else Slot(s.key);}
        }
        if(m.mode=="snap"){
            Slot(r.key);
            if(m.options.bar==null||m.options.width!=window.Width||m.options.height!=window.Height)
                throw new Exception("Find the mana bar at this window size first");
            if(r.low<0||r.high>100||r.low>=r.high)throw new Exception("Choose a mana range");
            int shrink=(int)((r.high-r.low)*(100-Math.Min(100,Math.Max(1,r.middle)))/200.0);
            r.low+=shrink;r.high-=shrink;
            if(r.sound){sound=new Sound();sound.Open(r.match);}
        }
    }
    int Mana(){
        if(trace!=null)return r.low;
        Check();int v=Worker.Percent(m.options.bar,window);
        if(v<0)throw new Exception("Mana bar unavailable");
        return v;
    }
    void Snap(){
        var watch=Stopwatch.StartNew();
        int v=Mana();
        while(v<r.low||v>r.high){
            if(watch.ElapsedMilliseconds>12000)throw new Exception("Mana did not reach the cast range");
            if(v<r.low){
                if(r.gGap<=0){Wait(35);}
                else {
                    Check();if(Worker.GetAsyncKeyState(71)<0)throw new Exception("Release G first");
                    Send(71,false);
                    try{
                        var press=Stopwatch.StartNew();int dings=sound==null?0:sound.dings;
                        do{Wait(10);}while((sound==null||sound.dings==dings)&&press.ElapsedMilliseconds<Math.Min(2000,r.gHold)&&Mana()<r.low);
                    }finally{Send(71,true);}
                    Wait(r.gGap);
                }
            }else Wait(35);
            v=Mana();
        }
        int k=Slot(r.key);
        Tap(k,5);Wait(5);Tap(1,5);Wait(5);Tap(k,5);Wait(Math.Max(50,r.rest));
        if(Mana()<r.low)Wait(r.chargeWait);
    }
    void Round(){
        switch(m.mode){
        case "brew":
            foreach(var step in r.steps){
                Select(step);
                for(int i=0;i<Math.Max(1,Math.Min(99,step.clicks));i++){
                    if(i>0&&r.weapons)Select(step);
                    Click("pot");Wait(r.gap);
                }
            }
            if(!r.weapons)Select(r.steps.Last());
            Wait(r.wait);Click("tool");Wait(r.after);break;
        case "sell":
            Click("merchant");Wait(r.gap);Click("item");Wait(r.pick);Wait(r.wait);
            Click("appraise");Wait(r.gap);Click("confirm");Wait(r.gap);Click("confirm");Wait(r.after);break;
        case "day":
            Click("play");Wait(r.playWait);Tap(Slot(r.key),20);Wait(r.chairWait);
            Click("center");
            int left=Math.Min(3600000,r.farmWait);
            while(left>0){
                int duration=Math.Min(left,30000);Wait(duration);left-=duration;seatedMs+=duration;
                if(seatedMs>=1800000){Notify("Day Farm · 30 minutes of chair waits",m.screenshot);seatedMs-=1800000;}
            }
            foreach(int key in new[]{220,13,220}){Tap(key,20);Wait(60);}
            Wait(r.menuWait);break;
        case "snap":Snap();break;
        }
    }
    void Run(){
        string end="Finished";
        try{
            for(int n=4;n>0;n--){
                Report((m.cmd=="pick"?"Hover over "+m.point:"Focus the selected game")+" · "+n+"s",true);
                for(int t=0;t<25;t++)if(stop.WaitOne(40)||Worker.GetAsyncKeyState(27)<0)throw new Exception("Stopped");
            }
            window=Worker.Rect();Check();
            if(m.cmd=="pick"){Learn();end="Point saved";}
            else {
                Prepare();
                while(done<r.count){
                    Report("Running · "+done+" / "+r.count+Heard(),true);
                    Round();done++;
                    if(m.mode=="snap"&&done%250==0)Notify("Snap Trainer · "+done+" attempts"+Heard());
                }
            }
        }catch(Exception e){end=e.Message;}
        finally{
            Worker.ReleaseStrip();
            if(sound!=null)sound.Dispose();
            if(m.mode=="brew"&&m.cmd=="start"&&(end=="Finished"||end.StartsWith("Learned item")))
                Notify("Alchemy / Smith · "+(end=="Finished"?"finished":"check ingredients")+" · "+done+" rounds");
            Report(end+(m.cmd=="pick"?"":" · "+done+" completed"+Heard())+(failedAlert?" · Alert failed":""),false);
            Mode="";
        }
    }
    public static void Test(){
        if(Alerts.Valid("http://discord.com/api/webhooks/1234567890/12345678901234567890")||Alerts.Valid("https://example.org")||!Alerts.Valid("https://discord.com/api/webhooks/1234567890/12345678901234567890"))throw new Exception("Webhook validation failed");
        var recipe=new Recipe{key="1",low=25,high=40,steps=new[]{new Step{key="2",clicks=2}}};
        var msg=new Message{recipe=recipe};
        var sim=new Automation(msg){trace=new List<string>()};
        Action<string,string> verify=(mode,result)=>{
            msg.mode=mode;sim.trace.Clear();sim.Round();
            string seq=string.Join(",",sim.trace);
            if(seq!=result)throw new Exception(seq);
            Console.WriteLine(mode+" "+seq+" OK");
        };
        verify("snap","49,1,49");verify("brew","50,pot,pot,50,tool");recipe.weapons=true;
        verify("brew","50,pot,50,pot,tool");verify("sell","merchant,item,appraise,confirm,confirm");
        verify("day","play,49,center,220,13,220");
        try{sim.PointFor("missing");throw new InvalidOperationException();}
        catch(Exception e){if(!e.Message.Contains("Set missing"))throw;}
        if(Key('-')!=189||Key('=')!=187)throw new Exception("slots");
    }
}
