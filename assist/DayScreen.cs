using System;
using System.Drawing;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;
using System.Collections.Generic;

// A Play click needs both menu labels. Score the contrast across each glyph
// boundary, not the background color behind the menu. Coordinates are relative
// to the selected client's bottom edge, so resizing does not move the target.
static class DayScreen {
    public static readonly Size MenuSize=new Size(200,204);
    public const int Bottom=290;
    // Same 36 x 12 text masks as the counter watcher's hud.rs.
    static readonly ulong[] Play={
        0xfe3807186,0xff380f1c6,0xe7380f0ce,0xe3380d8cc,
        0xe3380d87c,0xe73819878,0xff3819c78,0xfc381fc30,
        0xe0383fc30,0xe03838c30,0xe03e10610,0xe03c80030
    };
    static readonly ulong[] Controls={
        0x1e0f0619f,0x3f3f8719f,0x7239c7183,0xe070c7983,
        0xc060c7983,0xc060c6d83,0xc060c6d83,0xc060c6783,
        0xe070c6783,0x7339c6383,0x7f3f86383,0x1e0e06183
    };
    struct Edge { public int inside,outside; }
    static Edge[] Edges(ulong[] mask){
        var list=new List<Edge>();
        for(int y=0;y<12;y++)for(int x=0;x<35;x++){
            int p=y*200+x;
            bool a=(mask[y]&(1UL<<(35-x)))!=0;
            bool b=(mask[y]&(1UL<<(34-x)))!=0;
            if(a!=b)list.Add(new Edge{inside=a?p:p+1,outside=a?p+1:p});
        }
        return list.ToArray();
    }
    static readonly Edge[] playEdges=Edges(Play),controlEdges=Edges(Controls);
    static int Contrast(byte[] light,int start,Edge[] edges){
        int score=0;
        foreach(var e in edges){
            int d=light[start+e.inside]-light[start+e.outside];
            if(d>18)score++;
            else if(d< -18)score--;
        }
        return score*100/edges.Length;
    }
    public static byte[] Pixels(Bitmap b){
        var data=new byte[b.Width*b.Height*4];
        var bits=b.LockBits(new Rectangle(Point.Empty,b.Size),ImageLockMode.ReadOnly,PixelFormat.Format32bppRgb);
        try{Marshal.Copy(bits.Scan0,data,0,data.Length);}finally{b.UnlockBits(bits);}
        return data;
    }
    public static Point? FindPlay(Bitmap crop){
        if(crop.Size!=MenuSize)return null;
        var data=Pixels(crop);
        var light=new byte[200*204];
        for(int i=0;i<light.Length;i++)light[i]=data[4*i+1];
        Point? found=null;
        int best=0;
        for(int y=1;y<=159;y++)for(int x=18;x<=105;x++){
            int at=y*200+x;
            int a=Contrast(light,at,playEdges);
            if(a<36)continue;
            for(int gap=28;gap<=32;gap++){
                int b=Contrast(light,at+gap*200,controlEdges);
                if(b<36||a+b<91||a+b<=best)continue;
                found=new Point(x+18,y+6);
                best=a+b;
            }
        }
        return found;
    }
    // The three day tiles are part of the in-world HUD. They disappear
    // on the title screen, including while mana guides remain visible.
    public static bool HasDays(Bitmap crop){
        var data=Pixels(crop);
        int w=crop.Width;
        for(int y=0;y<crop.Height-10;y++){
            int row=y*w*4;
            for(int x=1;x<w-39;x++){
                int start=row+x*4;
                if(data[start+1]>125 || data[start+4*13+1]>125 || data[start+4*26+1]>125)continue;
                int count=0;
                for(int k=0;k<3;k++){
                    int p=start+k*13*4;
                    for(int j=1;j<=12;j++){
                        int i=p+j*4;
                        int r=data[i+2],g=data[i+1],b=data[i];
                        if(r>=219&&g>=206&&b>=180&&r>=g&&g>=b&&r-b>=9&&r-b<=61)count++;
                    }
                }
                if(count<32)continue;
                int lower=start+10*w*4;
                if(data[lower+1]<135&&data[lower+53]<135&&data[lower+105]<135&&
                   data[lower+25]>180&&data[lower+77]>180&&data[lower+129]>180)return true;
            }
        }
        return false;
    }
    public static Rectangle DaysBox(Rectangle window){
        return new Rectangle(window.X+window.Width/2+Math.Min(65,window.Width/8),
            window.Bottom-154,Math.Min(195,window.Width/2-Math.Min(65,window.Width/8)),115);
    }
    public static void Test(){
        using(var b=new Bitmap(200,204)){
            if(FindPlay(b)!=null||HasDays(b))throw new Exception("Blank screen detected");
            foreach(var mask in new[]{Play,Controls}){
                int y0=mask==Play?65:95;
                for(int y=0;y<12;y++)for(int x=0;x<36;x++)
                    if((mask[y]&(1UL<<(35-x)))!=0)b.SetPixel(x+51,y+y0,Color.White);
                var hit=FindPlay(b);
                if(mask==Play?hit.HasValue:hit!=new Point(69,71))throw new Exception("Play pair mismatch");
            }
        }
        Console.WriteLine("Play and Controls required, blank and partial menus rejected");
    }
}
