using System;
using System.Drawing;
using System.Linq;
using System.Collections.Generic;

static class GachaScreen {
    // Head and uniform colors shared by both camera angles.
    static bool Collar(byte[] p,int i){
        int b=p[i],g=p[i+1],r=p[i+2];
        return b>=172 && b-r>=25 && b-g>=42 && r>=g+5 && g>=105;
    }
    static bool Uniform(byte[] p,int i){
        int b=p[i],g=p[i+1],r=p[i+2];
        return b>=29 && b>r+15 && b>g+13 && g<110 && r<98;
    }
    // In profile, the far shoulder disappears behind the head. Require the
    // dark hair above the lavender face, a long navy sleeve and its light cuff.
    static Point? Profile(byte[] pixels,int w,int h,int mid,int top,int chin,int size,int count){
        if(size<18||size>110||chin-top<size/2||chin-top>size*17/10||
           count<size*size*0.35||top<size||chin+size*2>=h)return null;
        int hair=0;
        for(int y=top-size;y<top;y++)for(int x=mid-size/2;x<mid+size/2;x++){
            int i=(y*w+x)*4,b=pixels[i],g=pixels[i+1],r=pixels[i+2];
            if(b>32&&b<159&&r<125&&g<125&&Math.Abs(r-g)<30&&b>=r-5&&b-r<=69)hair++;
        }
        if(hair<size*size*0.21)return null;
        int navy=0,cuffRows=0,sumX=0,epaulet=0;
        for(int y=chin+1;y<Math.Min(h,chin+size*4);y++){
            int band=0;
            for(int x=mid-size;x<=mid+size;x++){
                int i=(y*w+x)*4;
                if(y<=chin+size*2&&Uniform(pixels,i)&&pixels[i]<155){
                    navy++;sumX+=x;
                }
                if(y<=chin+size*2/3&&Math.Abs(x-mid)<=size/2&&
                   pixels[i]>175&&pixels[i+1]>190&&pixels[i+2]>190)epaulet++;
                if(y>chin+size*3/2&&Collar(pixels,i))band++;
            }
            if(band>=size/2)cuffRows++;
        }
        // The player's shoulder can occlude the lower sleeve. Aim at
        // the visible face when the white epaulet is directly below it.
        if(epaulet>=size*size*0.045&&navy>=size*size*0.26)
            return new Point(mid,chin-Math.Max(3,(chin-top)/3));
        if(navy<size*size*0.95||cuffRows<Math.Max(2,size/12))return null;
        return new Point(sumX/navy,chin+size*2/3);
    }
    // Front view through the blue spawn shield. A lavender cuff sits
    // under a dark sleeve, opposite a bright epaulet and a pale blue face.
    static Point? Front(byte[] pixels,int w,int h,int mid,int top,int size,int height,int count){
        if(size<30||size>98||height<3||height>size*0.39||count<size*2||
           top<size*4||mid<size*4||mid+size>=w)return null;
        int navy=0,face=0,shoulder=0;
        for(int y=top-size*4;y<top;y++){
            int rise=top-y;
            for(int x=mid-size*4;x<mid+size/3;x++){
                int i=(y*w+x)*4,b=pixels[i],g=pixels[i+1],r=pixels[i+2];
                int offset=mid-x;
                if(rise<=size*1.3&&offset<=size/3&&Uniform(pixels,i)&&b<180)navy++;
                if(rise>=size*1.35&&rise<=size*3.7&&offset>=size*.55&&offset<=size*2.55&&
                   r>100&&b>=207&&g>r+8&&g>=155&&b>g+13)face++;
                if(rise>=size*1.25&&rise<=size*3.2&&offset>=size*1.5&&offset<=size*3.8&&
                   b>=210&&g>=212&&r>=195)shoulder++;
            }
        }
        if(navy<size*size*.38||face<size*size*.24||shoulder<size*size*.018)return null;
        return new Point(mid,top-size*2/3);
    }
    public static Point? Npc(Bitmap crop){
        int w=crop.Width,h=crop.Height;
        var pixels=DayScreen.Pixels(crop);
        var seen=new bool[w*h];
        var queue=new Queue<int>();
        Point? found=null;
        for(int start=0;start<seen.Length;start++){
            if(seen[start]||!Collar(pixels,start*4))continue;
            int l=start%w,r=l,t=start/w,d=t,count=0;
            seen[start]=true;queue.Enqueue(start);
            while(queue.Count>0){
                int next=queue.Dequeue(),x=next%w,y=next/w;
                l=Math.Min(l,x);r=Math.Max(r,x);t=Math.Min(t,y);d=Math.Max(d,y);count++;
                for(int j=Math.Max(0,y-1);j<=Math.Min(h-1,y+1);j++)
                for(int i=Math.Max(0,x-1);i<=Math.Min(w-1,x+1);i++){
                    int k=j*w+i;
                    if(!seen[k]&&Collar(pixels,k*4)){seen[k]=true;queue.Enqueue(k);}
                }
            }
            int size=r-l+1,mid=(l+r)/2;
            var front=Front(pixels,w,h,mid,t,size,d-t,count);
            if(front.HasValue){
                if(found.HasValue)return null;
                found=front;
                continue;
            }
            if(size<16||size>180||d-t<size/5||d-t>size*17/10||count<size*2)continue;
            int extent=size*17/10;
            if(mid-extent<0||mid+extent>=w||d+size/2>=h)continue;
            var profile=Profile(pixels,w,h,mid,t,d,size,count);
            if(profile.HasValue){
                if(found.HasValue)return null;
                found=profile;
                continue;
            }
            if(d-t>size)continue;
            int coat=0,stripes=0;
            for(int y=d+size/10;y<=d+size/2;y++)
            for(int x=mid-size/2;x<mid+size/2;x++)if(Uniform(pixels,(y*w+x)*4))coat++;
            for(int y=Math.Max(0,t-size*2/3);y<=d+size/5;y++)
            for(int x=mid+size*3/4;x<mid+extent;x++){
                int i=(y*w+x)*4;
                if(pixels[i]>171&&pixels[i+1]>189&&pixels[i+2]>192)stripes++;
            }
            if(coat<size*size*0.20||stripes<size*size*(size<32?0.028:0.055))continue;
            if(found.HasValue)return null;
            found=new Point(mid,d+size/3);
        }
        return found;
    }

    // The shield is a visual estimate. Confirm light-blue highlights in
    // multiple regions around the avatar, away from the mana strip and hotbar.
    public static bool Shield(Bitmap b){
        int smallLeft=0,smallRight=0;
        int left=0,right=0,top=0,bottom=0,outside=0;
        for(int y=0;y<24;y++)for(int x=0;x<32;x++){
            Color c=b.GetPixel((2*x+1)*b.Width/64,(2*y+1)*b.Height/48);
            if(c.B<135||c.B-c.R<45||c.B-c.G<22||c.G-c.R<7)continue;
            if(y>=7&&y<=14){
                if(x>=9&&x<16)smallLeft++;
                if(x>=16&&x<=22)smallRight++;
            }
            if(x<14&&x>=2&&y>=6&&y<=21)left++;
            if(x>=18&&x<30&&y>=6&&y<=21)right++;
            if(x>=8&&x<24&&y>=2&&y<12)top++;
            if(x>=8&&x<24&&y>=17)bottom++;
            if((x<4||x>=28)&&y<5)outside++;
        }
        // At a distance the shop counter can hide the lower hemisphere.
        bool partial=smallLeft>=8&&smallRight>=8&&top>=14&&left>=3&&right>=3;
        return outside<32&&(partial||(left>=12&&right>=12&&(top>=12||bottom>=12)));
    }

    static bool Paper(Color c){return c.R>=204&&c.G>=175&&c.R-c.B>=38&&c.G>c.B;}
    // Hovering darkens the fill and the custom pointer covers the label.
    // Match the two long beveled edges at the known top-right button inset.
    static bool Rim(Bitmap b,int x,int y){
        int g=b.GetPixel(x,y).G;
        return g>=140&&g>=b.GetPixel(x,y-1).G+44&&g>=b.GetPixel(x,y+1).G+44;
    }
    static Point? HighlightedMenu(Bitmap b){
        if(b.Width!=110||b.Height!=50)return null;
        for(int y=20;y<=29;y++)for(int x=39;x<=57;x++){
            int pairs=0;
            for(int dx=-20;dx<=20;dx+=4)
                if(Rim(b,x+dx,y-10)&&Rim(b,x+dx,y+11))pairs++;
            if(pairs<5)continue;
            int sides=0;
            for(int dy=-6;dy<=6;dy+=3){
                int l=b.GetPixel(x-25,y+dy).G,r=b.GetPixel(x+26,y+dy).G;
                if(l>=140&&r>=140&&l>b.GetPixel(x-24,y+dy).G+44&&r>b.GetPixel(x+25,y+dy).G+44)sides++;
            }
            if(sides==5||(sides>=4&&pairs>=8))return new Point(x,y);
        }
        return null;
    }
    public static Point? Menu(Bitmap b){
        for(int y=11;y<b.Height-10;y++)for(int x=26;x<b.Width-26;x++){
            if(!Paper(b.GetPixel(x-20,y))||!Paper(b.GetPixel(x+20,y))||
               !Paper(b.GetPixel(x,y-7))||!Paper(b.GetPixel(x,y+7))||
               Paper(b.GetPixel(x-25,y))||Paper(b.GetPixel(x+25,y)))continue;
            int dark=0;
            for(int j=y-4;j<y+6;j++)for(int i=x-14;i<x+14;i++)if(b.GetPixel(i,j).R<110)dark++;
            if(dark>=20&&dark<=125)return new Point(x,y);
        }
        return HighlightedMenu(b);
    }
    // Xenyari's ordinary offer is below the character, above the health bar.
    public static Rectangle OfferBox(Rectangle game){
        return new Rectangle(game.X+game.Width/2-240,game.Bottom-300,480,144);
    }
    public static bool IsOffer(string body,string pay,string bye){
        return Normalize(body)=="xenyarifinishedwithyourstudyingits250silverforanewscroll" &&
            Normalize(pay)=="illpay" && Normalize(bye)=="bye";
    }
    static string ReadLabel(Bitmap b,Rectangle crop,int scale=3){
        using(var region=b.Clone(crop,System.Drawing.Imaging.PixelFormat.Format32bppRgb))
            return Scanner.Text(region,scale);
    }
    public static bool Offer(Bitmap b){
        if(b.Width!=480||b.Height!=144)return false;
        string body=ReadLabel(b,new Rectangle(7,4,466,96));
        if(!Normalize(body).Contains("250silver"))return false;
        return IsOffer(body,ReadLabel(b,new Rectangle(32,110,166,30)),
            ReadLabel(b,new Rectangle(282,110,166,30)));
    }
    public static bool IsReceipt(string body,string close){
        return Normalize(body)=="xenyarithisoneisafinescrollwhydontyoulearnfromit" &&
            Normalize(close)=="bye";
    }
    public static bool IsDayReminder(string body,string close){
        return Normalize(body)=="xenyariyoushouldexaminethescrollmorethoroughlybeforecomingback" &&
            Normalize(close)=="bye";
    }
    public static bool DayReminder(Bitmap b){return SingleBye(b,IsDayReminder);}
    public static bool Receipt(Bitmap b){return SingleBye(b,IsReceipt);}
    public static bool KnownBye(Bitmap b){
        return SingleBye(b,(body,button)=>IsDayReminder(body,button)||IsReceipt(body,button));
    }
    static bool SingleBye(Bitmap b,Func<string,string,bool> matches){
        if(!SameReceipt(b,b))return false;
        var message=new Rectangle(7,4,466,96);
        string body=ReadLabel(b,message);
        if(!matches(body,"Bye")){
            body=ReadLabel(b,message,4);
            if(!matches(body,"Bye"))return false;
        }
        return matches(body,ReadLabel(b,new Rectangle(210,110,60,30)))||
            matches(body,ReadLabel(b,new Rectangle(190,110,100,30),4));
    }
    static readonly Rectangle[] OfferLabels={
        new Rectangle(12,9,420,46),new Rectangle(83,116,66,22),new Rectangle(345,116,39,22)
    };
    static readonly Rectangle[] ReceiptLabels={
        // The game cursor can cover the end of Bye on hover. Compare the
        // left portion of the centered word and the full message above it.
        new Rectangle(12,9,450,80),new Rectangle(223,116,20,20)
    };
    public static bool SameReceipt(Bitmap a,Bitmap b){
        // A two-choice offer is never a receipt, including during a transition.
        return SameLabels(a,b,ReceiptLabels,true);
    }
    // Compare the letters again immediately before clicking. A changed
    // price, vanished prompt or moved window invalidates the OCR result.
    public static bool SameOffer(Bitmap a,Bitmap b){
        return SameLabels(a,b,OfferLabels);
    }
    static bool SameLabels(Bitmap a,Bitmap b,Rectangle[] labels,bool receipt=false){
        if(a.Size!=b.Size||a.Width!=480||a.Height!=144)return false;
        var p=DayScreen.Pixels(a);
        var q=DayScreen.Pixels(b);
        if(receipt){
            foreach(var side in OfferLabels.Skip(1)){
                int letters=0;
                for(int y=side.Top;y<side.Bottom;y++)for(int x=side.Left;x<side.Right;x++){
                    int i=(y*480+x)*4+1;
                    if(p[i]>=175||q[i]>=175)letters++;
                }
                if(letters>=30)return false;
            }
        }
        foreach(var box in labels){
            int ink=0,changed=0;
            for(int y=box.Top;y<box.Bottom;y++)for(int x=box.Left;x<box.Right;x++){
                int i=(y*480+x)*4+1;
                if(p[i]>=175)ink++;
                if((p[i]>=175)!=(q[i]>=175)&&Math.Abs(p[i]-q[i])>38)changed++;
            }
            int minimum=receipt&&box.Width==20?12:30;
            if(ink<minimum||changed>Math.Max(6,ink/50))return false;
        }
        return true;
    }
    public static string Normalize(string text){
        return new string((text??"").ToLowerInvariant().Where(char.IsLetterOrDigit).ToArray());
    }
    public static bool Matches(string target,string label){
        string t=Normalize(target),s=Normalize(label);
        return t.Length>=3 && (s==t||s=="scrollof"+t||s==t+"scroll"||s=="scroll"+t);
    }
    public static int Cutoff(int dayWait,int margin){
        if(dayWait<15000||dayWait>3600000||margin<5000||dayWait-margin<10000)
            throw new Exception("Allow at least 10 seconds before the early return and a margin of 5 seconds or more.");
        return dayWait-Math.Max(30000,margin);
    }
    public static void Test(){
        if(Cutoff(110000,10000)!=80000||Cutoff(110000,35000)!=75000||!Matches("Ignis","Scroll of Ignis")||
           Matches("Ignis","Greater Ignis")||Matches("","Scroll"))throw new Exception("Gacha settings");
        const string text="Xenyari Finished with your studying? It's 250 Silver for a new scroll.";
        if(!IsOffer(text,"I'll pay.","Bye")||IsOffer(text.Replace("250","1250"),"I'll pay.","Bye")||
            IsOffer(text,"Bye","I'll pay.")||IsOffer(text.Replace("Xenyari",""),"I'll pay.","Bye")||
            IsOffer(text,"I'll pay.",""))throw new Exception("Unexpected offer accepted");
        const string receipt="Xenyari This one is a fine scroll. Why don't you learn from it?";
        if(!IsReceipt(receipt,"Bye")||IsReceipt(text,"Bye")||IsReceipt(receipt,"I'll pay")||
           IsReceipt("","Bye")||IsOffer(receipt,"I'll pay","Bye"))throw new Exception("Receipt mismatch");
        const string reminder="Xenyari You should examine the scroll more thoroughly before coming back.";
        if(!IsDayReminder(reminder,"Bye")||IsReceipt(reminder,"Bye")||IsDayReminder(receipt,"Bye")||
           IsDayReminder(reminder,"Pay")||IsDayReminder(text,"Bye"))throw new Exception("Day reminder mismatch");
        using(var panel=new Bitmap(480,144)){
            using(var g=Graphics.FromImage(panel)){
                g.Clear(Color.FromArgb(32,32,32));
                g.FillRectangle(Brushes.White,24,24,150,7);
                g.FillRectangle(Brushes.White,230,122,20,7);
            }
            using(var hover=(Bitmap)panel.Clone()){
                using(var g=Graphics.FromImage(hover))g.FillRectangle(Brushes.White,248,126,13,15);
                if(!SameReceipt(panel,hover))throw new Exception("Pointer obscured Bye");
                using(var g=Graphics.FromImage(hover))g.FillRectangle(Brushes.White,105,121,29,6);
                if(SameReceipt(panel,hover))throw new Exception("Additional shop option accepted");
                using(var g=Graphics.FromImage(hover))g.Clear(Color.Black);
                if(SameReceipt(panel,hover))throw new Exception("Dismissed receipt accepted");
            }
        }
        foreach(int invalid in new[]{-1,0,4999,100001,110000}){
            bool refused=false;
            try{Cutoff(110000,invalid);}catch(Exception){refused=true;}
            if(!refused)throw new Exception("Invalid return margin accepted");
        }
        using(var b=new Bitmap(110,50)){
            using(var g=Graphics.FromImage(b)){
                g.Clear(Color.DarkSlateGray);
                g.DrawRectangle(Pens.Tan,19,14,51,21);
                if(Menu(b)!=new Point(44,24))throw new Exception("Hovered Menu missed");
                g.Clear(Color.SlateGray);
                if(Menu(b).HasValue)throw new Exception("Plain gray area mistaken for Menu");
            }
        }
        using(var b=new Bitmap(480,340)){
            using(var g=Graphics.FromImage(b)){
                g.Clear(Color.DimGray);
                g.FillRectangle(Brushes.MidnightBlue,285,160,59,90);
                g.FillRectangle(Brushes.LightSkyBlue,230,106,52,42);
                g.FillRectangle(Brushes.White,184,147,29,6);
                using(var cuff=new SolidBrush(Color.FromArgb(173,140,240)))g.FillRectangle(cuff,290,250,50,7);
                if(Npc(b)!=new Point(314,217))throw new Exception("Tinted sleeve missed");
                g.FillRectangle(Brushes.DimGray,184,147,29,6);
                if(Npc(b).HasValue)throw new Exception("Missing epaulet");
            }
        }
        using(var b=new Bitmap(320,240)){
            if(Shield(b)||Npc(b)!=null||Menu(b)!=null)throw new Exception("Blank Gacha screen");
            using(var g=Graphics.FromImage(b)){
                g.Clear(Color.DodgerBlue);
                if(Shield(b))throw new Exception("Uniform blue backdrop");
                g.Clear(Color.Black);
                g.FillRectangle(Brushes.DodgerBlue,120,90,80,40);
                if(!Shield(b))throw new Exception("Partially visible shield");
                g.FillRectangle(Brushes.Black,160,90,40,40);
                if(Shield(b))throw new Exception("One-sided shield");
            }
        }
        Console.WriteLine("Gacha cutoff, scroll comparison and blank screen OK");
    }
}
