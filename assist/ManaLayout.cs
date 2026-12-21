// Only the scale needs to inspect the area beside the bar. Never read it in
// the fast percentage loop. Leave a clear column for a player's own artwork.
using System;
using System.Drawing;
using System.Collections.Generic;
using System.Linq;

static class ManaLayout {
    public const int Width=160, Margin=14;
    const int Lane=54, LabelLeft=67, LabelHeight=21, Gap=3;
    public static bool HasScale(Bitmap b,int left,int top,int height){
        if(height<100)return false;
        int hits=0;
        // Look for regularly spaced patches of red lettering and quiet gaps
        // between them. A plain red wall, a rail or a cast band is not a scale.
        int step=(int)Math.Round(height*0.097);
        int half=Math.Min(8,Math.Max(3,step/4));
        for(int i=0;i<10;i++){
            int y=top+i*step;
            int label=0,gap=0;
            for(int x=left+10;x<Math.Min(b.Width,left+46);x++){
                for(int dy=-half;dy<half;dy++){
                    if(Red(b,x,y+dy))label++;
                    if(Red(b,x,y+dy+step/2))gap++;
                }
            }
            if(label>=6&&label>gap*2+2)hits++;
        }
        return hits>=5;
    }
    static bool Red(Bitmap b,int x,int y){
        if(x<0||y<0||y>=b.Height)return false;
        var c=b.GetPixel(x,y);
        return c.R<161&&c.G<68&&c.B<69&&c.R>c.G+20&&c.R>c.B+18;
    }
    public static bool Existing(Rectangle game,Scanner.Bar m){
        int x=game.X+m.x+m.w+3,y=game.Y+m.y;
        Rectangle clip=Rectangle.Intersect(game,new Rectangle(x,y-Margin,48,m.h+2*Margin));
        if(clip.Width<24||clip.Height<m.h||!Worker.Foreground())return false;
        try{
            using(var b=Worker.Region(clip,true))return HasScale(b,0,y-clip.Y,m.h);
        }catch{return false;}
    }
    sealed class Mark {
        public int start,end,y,index;
        public string text;
    }
    static List<Mark> Marks(Move spell,int h,int inset,int span){
        var list=new List<Mark>(2);
        if(spell==null)return list;
        for(int i=0;i<2;i++){
            int lo=i==0?spell.lo:spell.lo2,hi=i==0?spell.hi:spell.hi2;
            if(hi<=lo||lo<0||hi>100)continue;
            int a=Margin+inset+span*(100-hi)/100;
            int b=Margin+inset+span*(100-lo)/100;
            list.Add(new Mark{start=a,end=b,y=(a+b-LabelHeight)/2,index=i,
                text=(i==0?"M1  ":"M2  ")+lo+"–"+hi+"%"});
        }
        list.Sort((a,b)=>a.y==b.y?a.index.CompareTo(b.index):a.y.CompareTo(b.y));
        int spacing=LabelHeight+Gap;
        if(list.Count==2&&list[1].y-list[0].y<spacing){
            int first=(list[0].y+list[1].y-spacing)/2;
            list[0].y=Math.Max(Margin,Math.Min(Margin+h-LabelHeight-spacing,first));
            list[1].y=list[0].y+spacing;
        }
        foreach(var mark in list)mark.y=Math.Max(Margin,Math.Min(Margin+h-LabelHeight,mark.y));
        if(list.Count==2&&list[0].y+spacing>list[1].y){
            list[0].y=Math.Max(Margin,Math.Min(list[0].y,Margin+h-LabelHeight-spacing));
            list[1].y=list[0].y+spacing;
        }
        return list;
    }
    public static void Paint(Graphics g,int h,bool ticks,Move spell,Font font,StringFormat center,Brush background){
        int inset=Math.Max(1,(int)Math.Round(h*0.017)),span=h-inset*2;
        if(ticks){
            int jump=span>=190?1:span>=95?2:5;
            for(int i=0;i<=10;i+=jump){
                int y=span*i/10+Margin+inset;
                g.FillRectangle(background,3,y-9,43,18);
                g.DrawLine(Pens.Aquamarine,0,y,5,y);
                g.DrawString((100-i*10)+"%",font,Brushes.White,new RectangleF(5,y-9,41,18),center);
            }
        }
        foreach(var p in Marks(spell,h,inset,span)){
            var color=p.index==0?Brushes.Aquamarine:Brushes.Orange;
            int x=Lane+p.index*5;
            g.FillRectangle(background,x-1,p.start-1,5,Math.Max(4,p.end-p.start+2));
            g.FillRectangle(color,x,p.start,3,Math.Max(2,p.end-p.start));
            g.FillRectangle(background,LabelLeft,p.y,91,LabelHeight);
            g.FillRectangle(color,LabelLeft,p.y,3,LabelHeight);
            g.DrawString(p.text,font,Brushes.White,new RectangleF(LabelLeft+3,p.y,88,LabelHeight),center);
        }
    }
    public static void Test(){
        foreach(int h in new[]{50,95,200,331,600}){
            for(int a=1;a<=100;a++)for(int b=1;b<=100;b++){
                var marks=Marks(new Move{lo=a-1,hi=a,lo2=b-1,hi2=b},h,1,h-2);
                if(marks.Count!=2||marks[0].y<Margin||marks[1].y+LabelHeight>Margin+h||
                   marks[0].y+LabelHeight+Gap>marks[1].y)throw new Exception("Overlapping cast ranges");
            }
        }
        using(var test=new Bitmap(48,359))
        using(var g=Graphics.FromImage(test)){
            g.Clear(Color.DarkRed);
            if(HasScale(test,0,Margin,331))throw new Exception("False scale");
            g.Clear(Color.Black);
            for(int i=0;i<10;i++)g.FillRectangle(Brushes.Maroon,14,Margin+i*32,16,5);
            if(!HasScale(test,0,Margin,331))throw new Exception("Missed scale");
        }
        Console.WriteLine("Scale detection and 50000 paired range placements OK");
    }
    public static void Fixture(string path,string preview){
        using(var source=new Bitmap(path)){
            var b=Scanner.Rails(source);
            if(b==null)throw new Exception("Missing rails");
            bool existing=HasScale(source,b.x+b.w+3,b.y,b.h);
            Console.WriteLine("Detected existing scale: "+existing+" · top "+b.y+" · height "+b.h);
            if(!existing)throw new Exception("Missed user's scale");
        }
        using(var canvas=new Bitmap(Width,360))
        using(var g=Graphics.FromImage(canvas))
        using(var font=new Font("Segoe UI",9,FontStyle.Bold))
        using(var center=new StringFormat{Alignment=StringAlignment.Center,LineAlignment=StringAlignment.Center})
        using(var bg=new SolidBrush(Color.FromArgb(13,24,40))){
            g.Clear(Color.SlateGray);
            Paint(g,331,true,new Move{lo=80,hi=95,lo2=80,hi2=100},font,center,bg);
            canvas.Save(preview,System.Drawing.Imaging.ImageFormat.Png);
        }
    }
}
