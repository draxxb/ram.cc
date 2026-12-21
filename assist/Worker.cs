// ram.cc Rogue Lineage companion. Its only control channel is the parent's stdin.
using System;
using System.IO;
using System.Text;
using System.Drawing;
using System.Drawing.Imaging;
using System.Windows.Forms;
using System.Web.Script.Serialization;
using System.Runtime.InteropServices;
using System.Diagnostics;
using System.Threading;
using System.Linq;
using System.Collections.Generic;

class Move:Scanner.Slot {
    public string name="";
    public double cd=0,alt=0;
    public bool split=false;
    public int lo=0,hi=0,lo2=0,hi2=0;
}
class Options {
    public bool forceScale=false;
    public bool hot=false,mana=false,percent=false,marks=false,ticks=false,cooldowns=false;
    public bool snap=false,brew=false,sell=false,day=false,gacha=false;
    public Move[] slots=new Move[0];
    public Scanner.Bar bar=null;
    public int width=0,height=0,opacity=85,barWidth=0,barHeight=0;
    public bool BarFits(Rectangle r){
        return bar!=null&&(barWidth>0?barWidth:width)==r.Width&&(barHeight>0?barHeight:height)==r.Height;
    }
    public bool Enabled(string mode){
        return (mode=="snap"&&snap)||(mode=="brew"&&brew)||(mode=="sell"&&sell)||(mode=="day"&&day)||(mode=="gacha"&&gacha);
    }
}
class Message {
    public int request=0,amount=-1;
    public string cmd="",mode="",point="";
    public Options options=null;
    public Recipe recipe=null;
    public string hook="";
    public bool screenshot=false;
}
static class Worker {
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern bool IsIconic(IntPtr w);
    [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr w,out Rectangle r);
    [DllImport("user32.dll")] static extern bool ClientToScreen(IntPtr w,ref Point p);
    [DllImport("user32.dll")] static extern bool PrintWindow(IntPtr w,IntPtr dc,uint flags);
    [DllImport("user32.dll")] public static extern short GetAsyncKeyState(int k);
    [DllImport("user32.dll")] static extern bool SetProcessDpiAwarenessContext(IntPtr v);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr w,out uint pid);
    [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(Point p);
    public static IntPtr Game;
    static Process process;
    static readonly object output=new object();
    public static void Post(object data){
        lock(output){
            try{Console.WriteLine(new JavaScriptSerializer().Serialize(data));Console.Out.Flush();}
            catch(IOException){Automation.Cancel();shutdown=true;}
        }
    }
    public static void Status(string message){Post(new{kind="status",message=message});}
    public static bool Foreground(){return Game==GetForegroundWindow()&&!IsIconic(Game);}
    public static bool Owns(Point p){uint id;GetWindowThreadProcessId(WindowFromPoint(p),out id);return id==process.Id;}
    public static Rectangle Rect(){
        Rectangle r;Point p=new Point();uint owner;
        GetWindowThreadProcessId(Game,out owner);
        if(owner!=process.Id||process.HasExited||IsIconic(Game)||!GetClientRect(Game,out r)||!ClientToScreen(Game,ref p)||r.Width<320||r.Height<240||r.Width*(long)r.Height>24000000)
            return Rectangle.Empty;
        r.Location=p;return r;
    }
    public static Bitmap Capture(){
        var r=Rect();
        if(r.IsEmpty)throw new Exception("Restore the selected Roblox window first.");
        var b=new Bitmap(r.Width,r.Height,PixelFormat.Format32bppRgb);
        try{
            using(var g=Graphics.FromImage(b)){
                var dc=g.GetHdc();
                try{if(!PrintWindow(Game,dc,3))throw new Exception("Window capture failed.");}
                finally{g.ReleaseHdc(dc);}
            }
            return b;
        }catch{b.Dispose();throw;}
    }
    [DllImport("gdi32.dll")] static extern bool BitBlt(IntPtr dc,int x,int y,int w,int h,IntPtr src,int sx,int sy,uint op);
    public static Bitmap Region(Rectangle r,bool layered=false){
        var b=new Bitmap(r.Width,r.Height,PixelFormat.Format32bppRgb);
        try{
            using(var g=Graphics.FromImage(b)){
                if(!layered)g.CopyFromScreen(r.Location,Point.Empty,r.Size);
                else using(var desktop=Graphics.FromHwnd(IntPtr.Zero)){
                    IntPtr dest=g.GetHdc(),source=desktop.GetHdc();
                    try{if(!BitBlt(dest,0,0,r.Width,r.Height,source,r.X,r.Y,0x40CC0020))throw new Exception("Scale unavailable");}
                    finally{desktop.ReleaseHdc(source);g.ReleaseHdc(dest);}
                }
            }
            return b;
        }
        catch{b.Dispose();throw;}
    }
    // One reusable narrow capture per sampling thread. Never capture the desktop at full size.
    [ThreadStatic] static Bitmap strip;
    [ThreadStatic] static Graphics surface;
    [ThreadStatic] static byte[] pixels;
    public static void ReleaseStrip(){
        if(surface!=null)surface.Dispose();
        if(strip!=null)strip.Dispose();
        strip=null;surface=null;pixels=null;
    }
    public static int Percent(Scanner.Bar m,Rectangle r){
        if(m==null||m.w<4||m.w>250||m.h<50||m.h>r.Height||m.x<0||m.y<0||m.x>r.Width-m.w||m.y>r.Height-m.h)return -1;
        var box=new Rectangle(r.X+m.x,r.Y+m.y,m.w,m.h);
        if(!Foreground()||!Owns(box.Location)||!Owns(new Point(box.Right-1,box.Bottom-1)))return -1;
        if(m.x<4||m.x>r.Width-m.w-4)return -1;
        box.Inflate(4,0);
        if(strip==null||strip.Size!=box.Size){
            ReleaseStrip();
            strip=new Bitmap(box.Width,box.Height,PixelFormat.Format32bppRgb);
            surface=Graphics.FromImage(strip);
            pixels=new byte[box.Width*box.Height*4];
        }
        surface.CopyFromScreen(box.Location,Point.Empty,box.Size);
        return Scanner.Mana(strip,pixels);
    }
    // Scan only the left HUD margin of the selected foreground client. Once
    // locked, use the tiny strip to recheck the rails instead of rescanning.
    static long nextSearch;
    static Size lastSize;
    static bool looking;
    static void AutoLocate(Options o,Rectangle r){
        if(!o.mana){looking=false;lastSize=Size.Empty;return;}
        if(r.IsEmpty||scanning||Automation.Running)return;
        long now=Stopwatch.GetTimestamp();
        if(r.Size==lastSize && now<nextSearch)return;
        lastSize=r.Size;
        nextSearch=now+Stopwatch.Frequency;
        if(o.BarFits(r) && Percent(o.bar,r)>=0){looking=false;return;}
        if(!looking){looking=true;Post(new{kind="searching"});}
        int width=Math.Min(240,r.Width);
        var area=new Rectangle(r.X,r.Y,width,r.Height);
        if(!Owns(new Point(r.X+34,r.Top+r.Height/2)))return;
        using(var b=Region(area)){
            var bar=Scanner.Rails(b);
            if(bar==null||!Foreground()||Rect()!=r||Percent(bar,r)<0)return;
            looking=false;
            Post(new{kind="autoBar",bar=bar,width=r.Width,height=r.Height});
        }
    }
    static volatile bool shutdown;
    static Options current=new Options();
    static readonly System.Collections.Concurrent.ConcurrentQueue<Message> messages=new System.Collections.Concurrent.ConcurrentQueue<Message>();
    static volatile bool scanning;
    static void Handle(Message m){
        if(m.cmd=="stop"){Automation.Cancel();return;}
        if(m.options==null)return;
        if(current.mana!=m.options.mana){nextSearch=0;looking=false;}
        current=m.options;
        if(m.cmd=="config"){if(!current.Enabled(Automation.Mode))Automation.Cancel();return;}
        if(scanning||Automation.Running){Status("Stop the current task first.");return;}
        if(m.cmd=="scanOnce"||(m.cmd=="scan"&&current.hot)||(m.cmd=="locate"&&(current.mana||current.snap))){
            scanning=true;
            var thread=new Thread(delegate(){
                try{
                    using(var b=Capture()){
                        if(m.cmd=="scan"||m.cmd=="scanOnce"){
                            var slots=Scanner.Scan(b);
                            if(slots.Length==0)throw new Exception("No numbered cards found. Open the hotbar in-game and try again.");
                            Post(new{kind="slots",slots=slots,width=b.Width,height=b.Height});
                        }else{
                            var bar=Scanner.Rails(b);
                            if(bar==null)throw new Exception("Mana bar not found. Make both edges visible or enter its bounds.");
                            Post(new{kind="bar",bar=bar,width=b.Width,height=b.Height});
                        }
                    }
                }catch(Exception e){Status(e.Message);}finally{scanning=false;}
            });
            thread.IsBackground=true;thread.Start();return;
        }
        if((m.cmd=="start"||m.cmd=="pick"||(m.cmd=="testPlay"&&m.mode=="day")||((m.cmd=="inspectNpc"||m.cmd=="testBag"||m.cmd=="testNpc"||m.cmd=="returnMenu")&&m.mode=="gacha"))&&current.Enabled(m.mode))Automation.Begin(m);
    }
    static void Reader(){
        try{
            string line;
            while((line=Console.ReadLine())!=null){
                var msg=new JavaScriptSerializer().Deserialize<Message>(line);
                if(msg.cmd=="quit")break;
                if(msg.cmd=="rollBalance"){Automation.ReceiveBalance(msg.request,msg.amount);continue;}
                if(msg.cmd=="stop")Automation.Cancel();
                messages.Enqueue(msg);
            }
        }catch(Exception e){Status(e.Message);}finally{shutdown=true;Automation.Cancel();}
    }
    [STAThread] static int Main(string[] args){
        if(args.Length==3 && args[0]=="--layout"){ManaLayout.Fixture(args[1],args[2]);return 0;}
        if(args.Length==2 && args[0]=="--cards"){Cooldown.Preview(args[1]);return 0;}
        if(args.Length==2 && args[0]=="--fixture"){Scanner.Fixture(args[1]);return 0;}
        if(args.Length==1 && args[0]=="--test"){Automation.Test();DayScreen.Test();GachaScreen.Test();RollSession.Test();Sound.Test();Scanner.Test();ManaLayout.Test();return 0;}
        if(args.Length!=3)return 2;
        SetProcessDpiAwarenessContext(new IntPtr(-4));
        process=Process.GetProcessById(int.Parse(args[0]));Game=new IntPtr(long.Parse(args[2]));
        if(!process.ProcessName.Equals("RobloxPlayerBeta",StringComparison.OrdinalIgnoreCase)||process.StartTime.ToFileTimeUtc()!=long.Parse(args[1]))return 3;
        Console.InputEncoding=new UTF8Encoding(false);Console.OutputEncoding=new UTF8Encoding(false);
        Application.EnableVisualStyles();
        var hud=new Hud();
        var timer=new System.Windows.Forms.Timer{Interval=50};
        timer.Tick+=delegate{
            if(shutdown||process.HasExited){
                timer.Stop();Automation.Cancel();Automation.WaitStopped();hud.Dispose();Application.ExitThread();return;
            }
            try{
                Message msg;while(messages.TryDequeue(out msg))Handle(msg);
                bool front=Foreground();
                var client=front?Rect():Rectangle.Empty;
                if(front && current.mana)AutoLocate(current,client);
                bool visible=front&&((current.hot&&current.cooldowns)||(current.mana&&(current.ticks||current.percent||current.marks)));
                timer.Interval=visible?15:90;
                if(visible)hud.Update(current,client);else hud.Hide();
            }catch(Exception e){hud.Hide();Status(e.Message);}
        };
        new Thread(Reader){IsBackground=true}.Start();
        timer.Start();Application.Run();return 0;
    }
}

class Glass:Form{
    public Action<Graphics> paint;
    public Glass(){
        FormBorderStyle=FormBorderStyle.None;ShowInTaskbar=false;TopMost=true;StartPosition=FormStartPosition.Manual;
        BackColor=Color.Fuchsia;TransparencyKey=BackColor;DoubleBuffered=true;AutoScaleMode=AutoScaleMode.None;
    }
    protected override CreateParams CreateParams{get{var c=base.CreateParams;c.ExStyle|=0x80000|0x20|0x80|0x08000000;return c;}}
    protected override bool ShowWithoutActivation{get{return true;}}
    protected override void OnPaint(PaintEventArgs e){if(paint!=null)paint(e.Graphics);}
    public void Draw(Rectangle r,Action<Graphics> fn,int opacity){
        if(r.Width<=0||r.Height<=0){Hide();return;}
        paint=fn;if(Bounds!=r)Bounds=r;
        double a=Math.Max(30,Math.Min(100,opacity))/100.0;
        if(Math.Abs(Opacity-a)>0.005)Opacity=a;
        if(!Visible)Show();Invalidate();
    }
}
class Hud:IDisposable{
    readonly Glass bar=new Glass(),cards=new Glass(),badge=new Glass();
    readonly Font font=new Font("Segoe UI",9,FontStyle.Bold);
    readonly Stopwatch watch=Stopwatch.StartNew();
    readonly bool[] last=new bool[256];
    readonly double[] until=new double[24],duration=new double[24];
    readonly bool[] alternate=new bool[24];
    readonly Cooldown timerCard=new Cooldown();
    double paintAfter;
    int selected=-1;
    Meter meter;
    bool present;
    void Display(int value,Options o,Rectangle r){
        present=value>=0;
        if(!present){badge.Hide();bar.Hide();drawn=null;return;}
        var mbar=o.bar;
        int x=Math.Max(r.X,Math.Min(r.Right-58,r.X+mbar.x+mbar.w/2-29));
        int y=Math.Max(r.Y,r.Y+mbar.y-29);
        string label=value+"%";
        badge.Draw(new Rectangle(x,y,58,22),g=>{
            g.FillRectangle(background,0,0,58,22);
            g.DrawLine(Pens.Aquamarine,0,21,57,21);
            g.DrawString(label,font,Brushes.White,new RectangleF(0,0,58,21),centered);
        },o.opacity);
        badge.Update();
    }
    Options drawn;
    bool showTicks;
    int lastSelection=-2;
    Rectangle previousRect;
    readonly StringFormat centered=new StringFormat{Alignment=StringAlignment.Center,LineAlignment=StringAlignment.Center};
    readonly SolidBrush background=new SolidBrush(Color.FromArgb(13,24,40));
    bool Edge(int key){bool on=Worker.GetAsyncKeyState(key)<0,edge=on&&!last[key];last[key]=on;return edge;}
    void HideMana(){
        if(meter!=null)meter.Pause();present=false;
        if(bar.Visible)bar.Hide();
        if(badge.Visible)badge.Hide();
        drawn=null;
    }
    public void Hide(){HideMana();if(cards.Visible)cards.Hide();selected=-1;}
    public void Update(Options o,Rectangle r){
        if(r.IsEmpty){Hide();return;}
        double now=watch.Elapsed.TotalSeconds;
        bool valid=o.width==r.Width&&o.height==r.Height;
        var moves=!(o.hot&&o.cooldowns)&&!(o.mana&&o.marks)?Array.Empty<Move>():o.slots.Where(s=>s.slot>=0&&s.slot<12&&s.w>=12&&s.w<200&&s.h>0&&s.h<200&&s.x>=0&&s.x<=r.Width-s.w&&s.y>=0&&s.y<=r.Height-s.h).ToArray();
        if(valid&&moves.Length>0&&((o.hot&&o.cooldowns)||(o.mana&&o.marks))){
            foreach(var s in moves)if(Edge(Automation.Key(Scanner.Keys[s.slot])))selected=selected==s.slot?-1:s.slot;
            var point=Cursor.Position;
            bool main=Edge(1),alt=Edge(2);
            if(main||alt){
                var under=moves.FirstOrDefault(s=>new Rectangle(r.X+s.x,r.Y+s.y,s.w,s.h).Contains(point));
                if(under!=null)selected=under.slot;
                else if(r.Contains(point)&&Worker.Owns(point)){
                    var m=moves.FirstOrDefault(s=>s.slot==selected);
                    if(m!=null&&o.hot&&o.cooldowns){
                        int i=selected+(alt&&m.split?12:0);
                        if(until[i]<=now){
                            duration[i]=alt?m.alt:m.cd;alternate[i]=alt;
                            until[i]=now+duration[i];paintAfter=0;
                        }
                    }
                }
            }
        }
        if(valid&&o.hot&&o.cooldowns&&moves.Length>0&&until.Any(v=>v>now)){
            if(now>=paintAfter||!cards.Visible){
                paintAfter=now+0.032;
                int y0=Math.Max(0,moves.Min(m=>m.y)-Cooldown.Height+2);
                int end=moves.Max(m=>m.y)+2;
                int x0=Math.Max(0,moves.Min(m=>m.x)-9),right=Math.Min(r.Width,moves.Max(m=>m.x+m.w)+10);
                cards.Draw(new Rectangle(r.X+x0,r.Y+y0,right-x0,end-y0),g=>{
                    foreach(var s in moves){
                        int i=s.slot;
                        timerCard.Draw(g,s.x-x0+s.w/2,s.y-y0-Cooldown.Height+2,s.w,Scanner.Keys[i],
                            until[i]-now,duration[i],until[i+12]-now,duration[i+12],alternate[i]);
                    }
                },o.opacity);
            }
        }else if(cards.Visible)cards.Hide();
        var mbar=o.bar;
        if(!o.BarFits(r)||!o.mana||mbar==null||mbar.w<4||mbar.w>250||mbar.h<50||mbar.h>r.Height||mbar.x<0||mbar.x>r.Width-mbar.w||mbar.y<0||mbar.y>r.Height-mbar.h){HideMana();return;}
        bool layout=drawn!=o||previousRect!=r;
        int h=mbar.h;
        if(o.percent){
            if(meter==null)meter=new Meter(Display);
            meter.Target(o,r);
            if(!present)return;
        }else{
            if(meter!=null){meter.Dispose();meter=null;}
            if(badge.Visible)badge.Hide();
        }
        if(!layout&&lastSelection==selected)return;
        if(layout){
            if(bar.Visible)bar.Hide();
            showTicks=o.ticks&&(o.forceScale||!ManaLayout.Existing(r,mbar));
        }
        drawn=o;lastSelection=selected;previousRect=r;
        var spell=o.marks?moves.FirstOrDefault(s=>s.slot==selected):null;
        if(!showTicks&&spell==null){if(bar.Visible)bar.Hide();return;}
        bar.Draw(new Rectangle(r.X+mbar.x+mbar.w+3,r.Y+mbar.y-ManaLayout.Margin,ManaLayout.Width,h+2*ManaLayout.Margin),
            g=>ManaLayout.Paint(g,h,showTicks,spell,font,centered,background),o.opacity);
    }
    public void Dispose(){if(meter!=null)meter.Dispose();timerCard.Dispose();bar.Dispose();cards.Dispose();badge.Dispose();font.Dispose();background.Dispose();centered.Dispose();Worker.ReleaseStrip();}
}
