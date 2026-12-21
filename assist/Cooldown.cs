using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Text;
using System.Globalization;

sealed class Cooldown:IDisposable {
    public const int Height=21;
    readonly Font number=new Font("Segoe UI",12,FontStyle.Bold,GraphicsUnit.Pixel);
    readonly Font small=new Font("Segoe UI",10,FontStyle.Bold,GraphicsUnit.Pixel);
    readonly StringFormat format=new StringFormat(StringFormat.GenericTypographic){
        Alignment=StringAlignment.Center,LineAlignment=StringAlignment.Center,
        FormatFlags=StringFormatFlags.NoWrap|StringFormatFlags.NoClip
    };
    static readonly Color mint=Color.FromArgb(108,246,222),amber=Color.FromArgb(255,202,124);
    static GraphicsPath Round(RectangleF r,float radius){
        var path=new GraphicsPath();
        float d=radius*2;
        path.AddArc(r.X,r.Y,d,d,180,90);path.AddArc(r.Right-d,r.Y,d,d,270,90);
        path.AddArc(r.Right-d,r.Bottom-d,d,d,0,90);path.AddArc(r.X,r.Bottom-d,d,d,90,90);
        path.CloseFigure();return path;
    }
    static string Seconds(double value){
        return value>=100?Math.Ceiling(value).ToString(CultureInfo.InvariantCulture):
            (Math.Ceiling(value*10)/10).ToString("0.0",CultureInfo.InvariantCulture);
    }
    void Value(Graphics g,int x,int y,int w,double remaining,double duration,Color tint,bool compact){
        var text=Seconds(remaining);
        var bounds=new RectangleF(x,y,w,17);
        using(var ink=new SolidBrush(compact?tint:Color.White)){
            g.DrawString(text,compact&&text.Length>3?small:number,ink,bounds,format);
        }
        using(var line=new Pen(tint,2)){
            line.StartCap=line.EndCap=LineCap.Round;
            float fill=(float)Math.Min(1,remaining/Math.Max(0.01,duration));
            g.DrawLine(line,x+2,y+17,x+2+Math.Max(1,(w-5)*fill),y+17);
        }
    }
    // Cover the numbered tab only. The game's original caption remains unobstructed.
    public void Draw(Graphics g,int center,int top,int width,char key,double primary,double duration,double other,double secondary,bool alt){
        if(primary<=0&&other<=0)return;
        var state=g.Save();
        int w=Math.Max(54,Math.Min(68,width+6)),x=center-w/2;
        Color accent=primary>0&&!alt?mint:amber;
        var box=new Rectangle(x,top,w,Height);
        using(var shape=Round(new RectangleF(x+.5f,top+.5f,w-1,Height-1),7))
        using(var fill=new LinearGradientBrush(box,Color.FromArgb(53,83,107),Color.FromArgb(7,19,35),90f))
        using(var edge=new LinearGradientBrush(box,Color.FromArgb(183,221,238),Color.FromArgb(54,87,107),90f))
        using(var rim=new Pen(edge)){
            // A color-keyed window needs opaque edge pixels around its silhouette.
            g.SmoothingMode=SmoothingMode.None;g.FillPath(fill,shape);g.DrawPath(rim,shape);
            g.SmoothingMode=SmoothingMode.AntiAlias;g.TextRenderingHint=TextRenderingHint.AntiAliasGridFit;
            using(var sheen=new Pen(Color.FromArgb(65,255,255,255)))
                g.DrawLine(sheen,x+7,top+2,x+w-8,top+2);
            if(primary>0&&other>0){
                int half=w/2;
                Value(g,x+2,top+1,half-3,primary,duration,mint,true);
                Value(g,x+half+1,top+1,half-3,other,secondary,amber,true);
            }else{
                using(var inset=Round(new RectangleF(x+4,top+3,15,15),4))
                using(var glass=new SolidBrush(Color.FromArgb(53,accent)))
                using(var ink=new SolidBrush(accent)){
                    g.FillPath(glass,inset);
                    g.DrawString(key.ToString(),small,ink,new RectangleF(x+4,top+3,15,15),format);
                }
                Value(g,x+20,top+1,w-24,primary>0?primary:other,primary>0?duration:secondary,accent,false);
            }
        }
        g.Restore(state);
    }
    public void Dispose(){number.Dispose();small.Dispose();format.Dispose();}
    public static void Preview(string path){
        using(var b=new Bitmap(308,102))
        using(var g=Graphics.FromImage(b))
        using(var timer=new Cooldown())
        using(var f=new Font("Segoe UI",11,FontStyle.Regular,GraphicsUnit.Pixel)){
            g.Clear(Color.FromArgb(52,61,70));
            string[] labels={"Grapple","Triple\nDagger\nThrow","Gelidus","Shadowrush"};
            for(int i=0;i<4;i++){
                int x=13+i*73;
                g.FillRectangle(Brushes.Wheat,x,22,62,67);
                g.DrawString(labels[i],f,Brushes.Black,new RectangleF(x,31,62,53),timer.format);
                timer.Draw(g,x+31,9,55,"=384"[i],new[]{4.2,10.3,0.0,4.9}[i],11,new[]{0.0,0.0,2.4,11.8}[i],15,false);
            }
            b.Save(path,System.Drawing.Imaging.ImageFormat.Png);
        }
    }
}
