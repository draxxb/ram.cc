using System;
using System.Drawing;
using System.Drawing.Imaging;
using System.Drawing.Drawing2D;
using System.Linq;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Runtime.InteropServices.WindowsRuntime;
using Windows.Media.Ocr;
using Windows.Graphics.Imaging;

static class Scanner {
    static string Text(Bitmap input) {
        using(var big=new Bitmap(input.Width*6+48,input.Height*6+48,PixelFormat.Format32bppArgb)){
            using(var g=Graphics.FromImage(big)){
                g.Clear(Color.White);
                g.InterpolationMode=InterpolationMode.HighQualityBicubic;
                g.PixelOffsetMode=PixelOffsetMode.HighQuality;
                g.DrawImage(input,new Rectangle(24,24,big.Width-48,big.Height-48));
            }
            var bits=big.LockBits(new Rectangle(0,0,big.Width,big.Height),ImageLockMode.ReadOnly,PixelFormat.Format32bppArgb);
            byte[] pixels=new byte[big.Width*big.Height*4];
            Marshal.Copy(bits.Scan0,pixels,0,pixels.Length);big.UnlockBits(bits);
            using(var bmp=new SoftwareBitmap(BitmapPixelFormat.Bgra8,big.Width,big.Height,BitmapAlphaMode.Ignore)){
                using(var writer=new Windows.Storage.Streams.DataWriter()){writer.WriteBytes(pixels);bmp.CopyFromBuffer(writer.DetachBuffer());}
                var engine=OcrEngine.TryCreateFromUserProfileLanguages();
                if(engine==null)throw new Exception("Install an English OCR language pack in Windows.");
                var op=engine.RecognizeAsync(bmp);
                for(int k=0;k<500 && op.Status==Windows.Foundation.AsyncStatus.Started;k++)System.Threading.Thread.Sleep(10);
                return op.GetResults().Text;
            }
        }
    }
    public const string Keys="1234567890-=";
    public class Slot {public int slot,x,y,w,h;public string text;}
    public class Bar {public int x,y,w,h;}
    static bool Cream(Color p){return Math.Abs(p.R-255)+Math.Abs(p.G-221)+Math.Abs(p.B-162)<33;}
    static bool Ink(Color p){return p.R+p.G+p.B<438;}
    static int Key(Bitmap b, Rectangle box){
        var r=Rectangle.Empty;
        for(int y=box.Top;y<box.Bottom;y++)for(int x=box.Left;x<box.Right;x++){
            if(!Ink(b.GetPixel(x,y)))continue;
            var pix=new Rectangle(x,y,1,1);r=r.IsEmpty?pix:Rectangle.Union(r,pix);
        }
        if(r.Width<2||r.Height<1)return -1;
        int best=-1;double min=0.32;
        for(int k=0;k<13;k++){
            string[] lines=(k==12?".####./.####./.##.../.####./.#.###/....##/######/.####.":Tabs.Glyphs[k]).Split('/');
            int w=lines[0].Length,h=lines.Length;
            double error=0;
            for(int j=0;j<h;j++)for(int i=0;i<w;i++)
                if(Ink(b.GetPixel(r.X+(2*i+1)*r.Width/(2*w),r.Y+(2*j+1)*r.Height/(2*h)))!=(lines[j][i]=='#'))error++;
            error=error/(w*h)+Math.Abs((double)r.Height/r.Width-(double)h/w)*0.32;
            if(error<min){best=k==12?4:k;min=error;}
        }
        return best;
    }
    public static Slot[] Scan(Bitmap b){
        int start=Math.Max(0,b.Height-Math.Max(145,b.Height/6)),width=b.Width;
        var seen=new bool[width*(b.Height-start)];
        var tabs=new List<Rectangle>();
        for(int y=start;y<b.Height-24;y++)for(int x=1;x<width-1;x++){
            int id=(y-start)*width+x;
            if(seen[id]||!Cream(b.GetPixel(x,y)))continue;
            var queue=new Queue<int>();queue.Enqueue(id);seen[id]=true;
            int l=x,r=x,t=y,d=y,count=0;
            while(queue.Count>0){
                int at=queue.Dequeue(),xx=at%width,yy=start+at/width;
                l=Math.Min(l,xx);r=Math.Max(r,xx);t=Math.Min(t,yy);d=Math.Max(d,yy);count++;
                foreach(int offset in new int[]{-1,1,-width,width}){
                    int next=at+offset;
                    if(next<0||next>=seen.Length||seen[next])continue;
                    seen[next]=true;
                    if(Cream(b.GetPixel(next%width,start+next/width)))queue.Enqueue(next);
                }
            }
            if(r-l>=9&&r-l<34&&d-t>=7&&d-t<28&&count>=(r-l)*(d-t)*0.44&&r-l>d-t)tabs.Add(new Rectangle(l,t,r-l+1,d-t+1));
        }
        if(tabs.Count==0)return new Slot[0];
        int row=tabs.OrderByDescending(q=>tabs.Count(p=>Math.Abs(p.Top-q.Top)<=2)).First().Top;
        var ordered=tabs.Where(q=>Math.Abs(q.Top-row)<=2).OrderBy(q=>q.X).ToArray();
        var list=new List<Slot>();
        foreach(var tab in ordered){
            int k=ordered.Length==12?list.Count:Key(b,tab);
            if(k<0||k>11||list.Any(z=>z.slot==k))continue;
            double scale=tab.Width/16.0;
            int w=(int)Math.Round(55*scale),h=(int)Math.Round(51*scale);
            var bounds=new Rectangle(tab.X+tab.Width/2-w/2,tab.Bottom+1,w,h);
            if(bounds.X<0||bounds.Right>b.Width||bounds.Bottom>b.Height)continue;
            string text;
            using(var crop=b.Clone(bounds,PixelFormat.Format32bppArgb))text=Text(crop);
            list.Add(new Slot{slot=k,x=bounds.X,y=bounds.Y,w=w,h=h,text=text});
        }
        return list.ToArray();
    }
    static bool Gold(int r,int g,int b){
        return Math.Abs(r-230)+Math.Abs(g-171)+Math.Abs(b-113)<=24 ||
               (r>=215&&g>=205&&b>=150&&b<=r-28&&Math.Abs(r-g)<=40);
    }
    public static Bar Rails(Bitmap b){
        var bars=new List<Bar>();
        int limit=Math.Max(55,b.Height/8);
        for(int x=1;x<b.Width*0.4;x++){
            int n=0;
            for(int y=0;y<b.Height;y++){
                var p=b.GetPixel(x,y);
                if(Gold(p.R,p.G,p.B)){n++;continue;}
                if(n>limit)bars.Add(new Bar{x=x,y=y-n,h=n});n=0;
            }
        }
        Bar best=null;
        foreach(var l in bars)foreach(var r in bars)
            if(r.x-l.x>12 && r.x-l.x<100 && Math.Abs(l.h-r.h)<5 && Math.Abs(l.y-r.y)<4 &&
               (best==null||l.h>best.h))best=new Bar{x=l.x+3,y=l.y,w=r.x-l.x-5,h=l.h};
        return best;
    }
    static readonly int[][] EmptyColors={new[]{82,64,73},new[]{91,72,79},new[]{65,51,58},new[]{151,120,136},new[]{167,132,145},new[]{120,94,107}};
    static bool Empty(byte[] data,int offset){
        int r=data[offset+2],g=data[offset+1],b=data[offset];
        // Dark crimson cast guides can tint the empty track. Amber fill has much less blue, even under the guide.
        if(r<156&&g<88&&b>=32&&b>=g-16&&b<92&&r>g+26&&r>b+20)return true;
        foreach(var e in EmptyColors)if(Math.Abs(e[0]-r)+Math.Abs(e[1]-g)+Math.Abs(e[2]-b)<=29)return true;
        return false;
    }
    static bool Border(byte[] data,int offset){
        for(int j=0;j<6;j++,offset+=4)
            if(Gold(data[offset+2],data[offset+1],data[offset]))return true;
        return false;
    }
    // Keep the rails in the capture to reject menus and loading screens. Exclude
    // both beveled end caps from the fill height instead of rounding low mana to 0.
    public static int Mana(Bitmap b,byte[] pixels){
        int width=b.Width,h=b.Height,stride=4*width;
        var bits=b.LockBits(new Rectangle(0,0,width,h),ImageLockMode.ReadOnly,PixelFormat.Format32bppRgb);
        try{Marshal.Copy(bits.Scan0,pixels,0,stride*h);}finally{b.UnlockBits(bits);}
        return ReadPixels(pixels,width,h);
    }
    public static int ReadPixels(byte[] pixels,int width,int h){
        int stride=4*width;
        int rails=0;
        for(int i=1;i<=7;i++){
            int row=stride*(h*i/8);
            if(Border(pixels,row)&&Border(pixels,row+stride-24))rails++;
        }
        if(rails<5)return -1;
        int inset=Math.Max(1,(int)Math.Round(h*0.017));
        int best=0,score=0,edge=inset;
        int mid=width/2,delta=Math.Max(1,(width-8)/6);
        for(int y=inset;y<h-inset;y++){
            int p=stride*y+mid*4;
            bool a=Empty(pixels,p),b1=Empty(pixels,p-delta*4);
            bool empty=a==b1?a:Empty(pixels,p+delta*4);
            score+=empty?1:-1;
            if(score>best){best=score;edge=y+1;}
        }
        return (int)Math.Round(100.0*(h-inset-edge)/(h-2*inset));
    }
    public static void Test(){
        using(var b=new Bitmap(34,330))
        using(var g=Graphics.FromImage(b))
        using(var gold=new SolidBrush(Color.FromArgb(230,171,113)))
        using(var guide=new SolidBrush(Color.FromArgb(112,49,55)))
        using(var amber=new SolidBrush(Color.FromArgb(132,77,26)))
        using(var tinted=new SolidBrush(Color.FromArgb(138,54,18)))
        using(var charged=new SolidBrush(Color.FromArgb(226,45,45)))
        using(var empty=new SolidBrush(Color.FromArgb(82,64,73))){
            var bytes=new byte[b.Width*b.Height*4];
            g.Clear(Color.Black);
            if(Mana(b,bytes)!=-1)throw new Exception("Missing bar");
            g.FillRectangle(gold,1,0,1,330);g.FillRectangle(gold,32,0,1,330);
            var timer=System.Diagnostics.Stopwatch.StartNew();
            for(int n=0;n<404;n++){
                int v=n%202<101?n%101:100-n%101;
                int fill=(int)Math.Round(v*318/100.0);
                g.FillRectangle(empty,4,6,26,318);
                if(n>=101){
                    g.FillRectangle(guide,4,54,26,32);
                    g.FillRectangle(guide,4,132,26,33);
                    g.FillRectangle(guide,4,245,26,28);
                }
                g.FillRectangle(n>=303?tinted:n>=202?amber:n>=101?charged:Brushes.Cyan,4,324-fill,26,fill);
                g.Flush();
                int result=Mana(b,bytes);
                if(result!=v)throw new Exception("Expected "+v+" but read "+result);
            }
            Console.WriteLine("Mana 0..100..0 and missing bar OK: 404 samples in "+timer.ElapsedMilliseconds+" ms");
        }
    }
    public static void Fixture(string path){
        using(var b=new Bitmap(path)){
            foreach(var s in Scan(b)) Console.WriteLine(Keys[s.slot]+" "+s.x+","+s.y+" "+s.text);
            var m=Rails(b);
            if(m==null){Console.WriteLine("Missing mana");return;}
            using(var strip=b.Clone(new Rectangle(m.x-4,m.y,m.w+8,m.h),PixelFormat.Format32bppRgb))
                Console.WriteLine("Mana: "+m.x+","+m.y+" "+m.w+"x"+m.h+" "+Mana(strip,new byte[strip.Width*strip.Height*4]));
        }
    }
}
