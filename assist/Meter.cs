// High-frequency sampling is scoped to the selected, foreground game's mana strip.
// Keep the GDI handles on one thread. Post only changes, never queue old frames.
using System;
using System.Diagnostics;
using System.Drawing;
using System.Runtime.InteropServices;
using System.Threading;
using System.Windows.Forms;

sealed class ManaStrip : IDisposable {
    [StructLayout(LayoutKind.Sequential)]
    struct Header {
        public int size,width,height;
        public short planes,depth;
        public int compression,bytes,x,y,used,important;
    }
    [DllImport("user32.dll")] static extern IntPtr GetDC(IntPtr hwnd);
    [DllImport("user32.dll")] static extern int ReleaseDC(IntPtr hwnd,IntPtr dc);
    [DllImport("gdi32.dll")] static extern IntPtr CreateCompatibleDC(IntPtr dc);
    [DllImport("gdi32.dll")] static extern IntPtr CreateDIBSection(IntPtr dc,ref Header info,uint usage,out IntPtr bits,IntPtr section,uint offset);
    [DllImport("gdi32.dll")] static extern IntPtr SelectObject(IntPtr dc,IntPtr obj);
    [DllImport("gdi32.dll")] static extern bool DeleteObject(IntPtr obj);
    [DllImport("gdi32.dll")] static extern bool DeleteDC(IntPtr dc);
    [DllImport("gdi32.dll")] static extern bool GdiFlush();
    [DllImport("gdi32.dll")] static extern bool BitBlt(IntPtr dest,int x,int y,int w,int h,IntPtr src,int sx,int sy,uint op);
    IntPtr screen,dc,dib,old,bits;
    byte[] pixels;
    Size size;
    public void Dispose(){
        if(old!=IntPtr.Zero)SelectObject(dc,old);
        if(dib!=IntPtr.Zero)DeleteObject(dib);
        if(dc!=IntPtr.Zero)DeleteDC(dc);
        if(screen!=IntPtr.Zero)ReleaseDC(IntPtr.Zero,screen);
        old=dib=dc=screen=bits=IntPtr.Zero;size=Size.Empty;
    }
    public int Sample(Rectangle r){
        if(size!=r.Size){
            Dispose();
            screen=GetDC(IntPtr.Zero);
            dc=CreateCompatibleDC(screen);
            var info=new Header{size=40,width=r.Width,height=-r.Height,planes=1,depth=32};
            dib=CreateDIBSection(screen,ref info,0,out bits,IntPtr.Zero,0);
            if(screen==IntPtr.Zero||dc==IntPtr.Zero||dib==IntPtr.Zero||bits==IntPtr.Zero){Dispose();return -1;}
            old=SelectObject(dc,dib);
            size=r.Size;
            pixels=new byte[size.Width*size.Height*4];
        }
        if(!BitBlt(dc,0,0,r.Width,r.Height,screen,r.X,r.Y,0x00CC0020))return -1;
        GdiFlush();
        Marshal.Copy(bits,pixels,0,pixels.Length);
        return Scanner.ReadPixels(pixels,r.Width,r.Height);
    }
}
sealed class Meter : IDisposable {
    [DllImport("kernel32.dll",CharSet=CharSet.Unicode)] static extern IntPtr CreateWaitableTimerExW(IntPtr attr,string name,uint flags,uint access);
    [DllImport("kernel32.dll")] static extern bool SetWaitableTimer(IntPtr timer,ref long due,int interval,IntPtr callback,IntPtr param,bool resume);
    [DllImport("kernel32.dll")] static extern uint WaitForSingleObject(IntPtr handle,uint ms);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr handle);
    sealed class Region {
        public Rectangle window,strip;
        public Options options;
    }
    readonly Control ui=new Control();
    readonly Action<int,Options,Rectangle> paint;
    readonly AutoResetEvent wake=new AutoResetEvent(false);
    readonly Thread thread;
    volatile bool closed;
    volatile Region active;
    int queued,latest=-2;
    long lastSample;
    double lastPaint;
    public Meter(Action<int,Options,Rectangle> render){
        paint=render;ui.CreateControl();
        thread=new Thread(Loop){IsBackground=true,Name="Mana strip"};
        thread.Start();
    }
    public void Target(Options o,Rectangle r){
        var old=active;
        if(old!=null&&old.options==o&&old.window==r)return;
        var m=o.bar;
        if(m.x<4||m.x+m.w>r.Width-4){Pause();return;}
        active=new Region{options=o,window=r,strip=new Rectangle(r.X+m.x-4,r.Y+m.y,m.w+8,m.h)};
        wake.Set();
    }
    public void Pause(){active=null;}
    void Loop(){
        var timer=CreateWaitableTimerExW(IntPtr.Zero,null,2,0x1F0003);
        var watch=Stopwatch.StartNew();
        long start=0;
        int frames=0,changes=0,previous=-2;
        double total=0;
        Region current=null;
        using(var sampler=new ManaStrip()){
            try{
                while(!closed){
                    var region=active;
                    if(region==null){
                        sampler.Dispose();current=null;wake.WaitOne();continue;
                    }
                    if(current!=region){
                        current=region;frames=changes=0;total=0;start=watch.ElapsedMilliseconds;previous=-2;
                    }
                    var rect=region.strip;
                    long tick=Stopwatch.GetTimestamp();
                    int value=-1;
                    if(Worker.Foreground()&&Worker.Rect()==region.window&&Worker.Owns(new Point(rect.Left+4,rect.Top))&&Worker.Owns(new Point(rect.Right-5,rect.Bottom-1)))
                        value=sampler.Sample(rect);
                    if(region!=active||closed)continue;
                    total+=(Stopwatch.GetTimestamp()-tick)*1000.0/Stopwatch.Frequency;
                    frames++;
                    if(value!=previous){
                        previous=value;changes++;
                        Interlocked.Exchange(ref lastSample,tick);
                        Volatile.Write(ref latest,value);
                        if(Interlocked.Exchange(ref queued,1)==0){
                            ui.BeginInvoke((Action)delegate{
                                Interlocked.Exchange(ref queued,0);
                                if(region!=active||closed||!Worker.Foreground())return;
                                var stamp=Interlocked.Read(ref lastSample);
                                paint(Volatile.Read(ref latest),region.options,region.window);
                                Interlocked.Exchange(ref lastPaint,(Stopwatch.GetTimestamp()-stamp)*1000.0/Stopwatch.Frequency);
                            });
                        }
                    }
                    long elapsed=watch.ElapsedMilliseconds-start;
                    if(elapsed>=1000){
                        Worker.Post(new{kind="meter",rate=(int)Math.Round(frames*1000.0/elapsed),value=value,
                            capture=Math.Round(total/frames,1),draw=Math.Round(Volatile.Read(ref lastPaint),1),changes=changes});
                        frames=changes=0;total=0;start=watch.ElapsedMilliseconds;
                    }
                    // Pace the loop without changing global timer resolution or spinning.
                    long delay=(value<0?330000:55555)-(Stopwatch.GetTimestamp()-tick)*10000000/Stopwatch.Frequency;
                    if(delay>0){
                        long due=-delay;
                        if(timer!=IntPtr.Zero&&SetWaitableTimer(timer,ref due,0,IntPtr.Zero,IntPtr.Zero,false))
                            WaitForSingleObject(timer,50);
                        else Thread.Sleep(Math.Max(1,(int)(delay/10000)));
                    }else Thread.Yield();
                }
            }catch(Exception){if(!closed)Worker.Status("Mana capture stopped. Toggle live percentage to retry.");}
            finally{if(timer!=IntPtr.Zero)CloseHandle(timer);}
        }
    }
    public void Dispose(){
        closed=true;wake.Set();if(thread.Join(300))wake.Dispose();ui.Dispose();
    }
}
