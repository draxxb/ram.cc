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
    public bool hot=false,mana=false,percent=false,marks=false,ticks=false,cooldowns=false;
    public bool snap=false,brew=false,sell=false,day=false;
    public Move[] slots=new Move[0];
    public Scanner.Bar bar=null;
    public int width=0,height=0,opacity=85;
    public bool Enabled(string mode){
        return (mode=="snap"&&snap)||(mode=="brew"&&brew)||(mode=="sell"&&sell)||(mode=="day"&&day);
    }
}
class Message {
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
    public static Bitmap Region(Rectangle r){
        var b=new Bitmap(r.Width,r.Height,PixelFormat.Format32bppRgb);
        try{using(var g=Graphics.FromImage(b))g.CopyFromScreen(r.Location,Point.Empty,r.Size);return b;}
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
    static volatile bool shutdown;
    static Options current=new Options();
    static readonly System.Collections.Concurrent.ConcurrentQueue<Message> messages=new System.Collections.Concurrent.ConcurrentQueue<Message>();
    static volatile bool scanning;
    static void Handle(Message m){
        if(m.cmd=="stop"){Automation.Cancel();return;}
        if(m.options==null)return;
        current=m.options;
        if(m.cmd=="config"){if(!current.Enabled(Automation.Mode))Automation.Cancel();return;}
        if(scanning||Automation.Running){Status("Stop the current task first.");return;}
        if((m.cmd=="scan"&&current.hot)||(m.cmd=="locate"&&(current.mana||current.snap))){
            scanning=true;
            var thread=new Thread(delegate(){
                try{
                    using(var b=Capture()){
                        if(m.cmd=="scan"){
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
        if((m.cmd=="start"||m.cmd=="pick")&&current.Enabled(m.mode))Automation.Begin(m);
    }
    static void Reader(){
        try{
            string line;
            while((line=Console.ReadLine())!=null){
                var msg=new JavaScriptSerializer().Deserialize<Message>(line);
                if(msg.cmd=="quit")break;
                if(msg.cmd=="stop")Automation.Cancel();
                messages.Enqueue(msg);
            }
        }catch(Exception e){Status(e.Message);}finally{shutdown=true;Automation.Cancel();}
    }
    [STAThread] static int Main(string[] args){
        if(args.Length==2 && args[0]=="--fixture"){Scanner.Fixture(args[1]);return 0;}
        if(args.Length==1 && args[0]=="--test"){Automation.Test();Sound.Test();Scanner.Test();return 0;}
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
                bool visible=Foreground()&&((current.hot&&current.cooldowns)||(current.mana&&(current.ticks||current.percent||current.marks)));
                timer.Interval=visible?15:90;
                if(visible)hud.Update(current,Rect());else hud.Hide();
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
    readonly double[] until=new double[24];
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
    static void Label(Graphics g,string s,Font f,int x,int y){
        g.DrawString(s,f,Brushes.Black,x+1,y+1);g.DrawString(s,f,Brushes.White,x,y);
    }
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
                        if(until[i]<=now)until[i]=now+(alt?m.alt:m.cd);
                    }
                }
            }
        }
        if(valid&&o.hot&&o.cooldowns&&moves.Length>0&&until.Any(v=>v>now)){
            int y0=moves.Min(m=>m.y),end=moves.Max(m=>m.y+m.h);
            cards.Draw(new Rectangle(r.X,r.Y+y0,r.Width,end-y0),g=>{
                foreach(var s in moves)for(int i=0;i<2;i++){
                    double left=until[s.slot+i*12]-now;
                    if(left<=0)continue;
                    int y=s.y-y0+i*21;
                    g.FillRectangle(i==0?Brushes.MidnightBlue:Brushes.DarkSlateGray,s.x,y,s.w,20);
                    Label(g,left.ToString("0.0"),font,s.x+5,y+1);
                }
            },o.opacity);
        }else if(cards.Visible)cards.Hide();
        var mbar=o.bar;
        if(!valid||!o.mana||mbar==null||mbar.w<4||mbar.w>250||mbar.h<50||mbar.h>r.Height||mbar.x<0||mbar.x>r.Width-mbar.w||mbar.y<0||mbar.y>r.Height-mbar.h){HideMana();return;}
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
        drawn=o;lastSelection=selected;previousRect=r;
        if(!o.ticks&&(!o.marks||selected<0)){if(bar.Visible)bar.Hide();return;}
        bar.Draw(new Rectangle(r.X+mbar.x+mbar.w+3,r.Y+mbar.y-16,128,h+40),g=>{
            int inset=Math.Max(1,(int)Math.Round(h*0.017)),span=h-inset*2;
            if(o.ticks)for(int i=0;i<=10;i++){
                int y=span*i/10+16+inset;
                g.FillRectangle(background,3,y-9,43,18);
                g.DrawLine(Pens.Aquamarine,0,y,5,y);
                g.DrawString((100-i*10)+"%",font,Brushes.White,new RectangleF(5,y-9,41,18),centered);
            }
            var spell=moves.FirstOrDefault(s=>s.slot==selected);
            if(o.marks&&spell!=null){
                for(int i=0;i<2;i++){
                    int lo=i==0?spell.lo:spell.lo2,hi=i==0?spell.hi:spell.hi2;
                    if(hi<=lo||lo<0||hi>100)continue;
                    int y=16+inset+span*(100-hi)/100;
                    g.FillRectangle(i==0?Brushes.Aquamarine:Brushes.Orange,1+i*5,y,5,Math.Max(2,span*(hi-lo)/100));
                    Label(g,(i==0?"M1 ":"M2 ")+lo+"–"+hi,font,48,y-5+i*12);
                }
            }

        },o.opacity);
    }
    public void Dispose(){if(meter!=null)meter.Dispose();bar.Dispose();cards.Dispose();badge.Dispose();font.Dispose();background.Dispose();centered.Dispose();Worker.ReleaseStrip();}
}
