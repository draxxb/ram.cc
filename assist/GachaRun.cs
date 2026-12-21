using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Linq;
using System.Threading;
using System.Windows.Forms;

// One approval per Start. A charge stays pending until both the debit and
// a fresh, readable reward have been verified. Never retry a payment.
sealed class RollSession {
    public const int Price=250;
    public readonly int Limit;
    public readonly bool AutoPay;
    public int Paid {get;private set;}
    public int Balance {get;private set;}
    bool debited;
    public bool Pending {get;private set;}
    public bool Found {get;private set;}
    public bool CanContinue {get{return !Found&&!Pending&&Paid<Limit&&Balance>=Price;}}
    public RollSession(int limit,int approvedSilver,string target){
        if(limit<1||limit>500||approvedSilver!=0&&approvedSilver!=limit*Price)
            throw new Exception("Confirm the maximum silver for this run again.");
        if(limit>1&&(approvedSilver==0||GachaScreen.Normalize(target).Length<3))
            throw new Exception("Choose a scroll and approve the roll limit before repeating.");
        AutoPay=approvedSilver>0;Limit=limit;Balance=-1;
    }
    public bool Ready(int amount){
        if(amount<Price||Pending||Found||Paid>=Limit||Balance>=0&&amount!=Balance)return false;
        Balance=amount;
        return true;
    }
    public void Reserve(){
        if(!CanContinue)throw new Exception("No roll available");
        Pending=true;debited=false;
    }
    public bool Debit(int after){
        if(!Pending||debited||after!=Balance-Price)return false;
        Balance=after;Paid++;debited=true;return true;
    }
    public void Result(bool match){
        if(!Pending||!debited)throw new Exception("No verified purchase");
        Pending=false;Found=match;
    }
    public static void Test(){
        var plan=new RollSession(3,750,"Ignis");
        string[] one={"velo"},two={"trickstus","velo"};
        if(ScrollBag.Target("Scroll of Velo")!="velo"||ScrollBag.Name("Velo")!=""||
           ScrollBag.NewReward(one,two)!="trickstus"||ScrollBag.NewReward(one,one)!=null||
           ScrollBag.NewReward(one,new[]{"ignis","gate"})!=null||ScrollBag.NewReward(null,two)!=null)
            throw new Exception("Inventory comparison");
        if(!plan.Ready(900))throw new Exception("Initial balance");
        plan.Reserve();
        if(plan.CanContinue||plan.Ready(900)||plan.Debit(900)||plan.Debit(-1)||plan.Debit(400)||
           !plan.Debit(650)||plan.Debit(400)||plan.CanContinue)throw new Exception("Ambiguous debit");
        plan.Result(false);
        if(plan.Ready(901)||!plan.Ready(650))throw new Exception("Changed balance");
        plan.Reserve();if(!plan.Debit(400))throw new Exception("Second roll");
        plan.Result(true);
        if(plan.CanContinue||plan.Paid!=2||plan.Ready(400))throw new Exception("Target stop");
        var limited=new RollSession(1,250,"");
        if(limited.Ready(249)||!limited.Ready(500))throw new Exception("Insufficient funds");
        limited.Reserve();limited.Debit(250);limited.Result(false);
        if(limited.CanContinue)throw new Exception("Roll limit");
        foreach(int approval in new[]{0,250,751}){
            try{new RollSession(3,approval,"Ignis");}catch(Exception){continue;}
            throw new Exception("Invalid approval");
        }
        Console.WriteLine("Roll budget, pending debit, repeat, balance changes and target stop OK");
    }
}

partial class Automation {
    static int sequence;
    static volatile Message balanceReply;
    public static void ReceiveBalance(int request,int amount){
        balanceReply=new Message{request=request,amount=amount};
    }
    RollSession plan;
    string phase="";
    int lastSeconds=-1,misses;
    long nextShield;
    long choiceStarted=-1,hiddenSince=-1;
    bool WaitingForOffer {get{return choiceStarted>=0&&spawn.ElapsedMilliseconds-choiceStarted<35000;}}
    bool ShopReady(){
        if(Worker.GetAsyncKeyState(1)<0||misses!=0||!OfferVisible()||!Shield())return false;
        Guard(175);
        return Worker.GetAsyncKeyState(1)>=0&&misses==0&&OfferVisible()&&Shield();
    }
    sealed class EndVisit:Exception {
        public readonly bool resume;
        public EndVisit(string reason,bool repeat=false):base(reason){resume=repeat;}
    }
    void Phase(string text){
        if(phase!=text){phase=text;lastSeconds=-1;}
    }
    void Guard(int delay=0){
        long until=spawn.ElapsedMilliseconds+delay;
        while(true){
            Check();
            if(Remaining<=0)throw new EndVisit("Early Menu cutoff",plan.CanContinue);
            if(!scanningBag&&spawn.ElapsedMilliseconds>=nextShield){
                misses=Shield()?0:misses+1;
                nextShield=spawn.ElapsedMilliseconds+145;
                // The player's prompt temporarily obscures the center of the shield.
                // While waiting, tolerate short gaps without moving the mouse or paying.
                if(misses==0)hiddenSince=-1;
                else if(hiddenSince<0)hiddenSince=spawn.ElapsedMilliseconds;
                if(misses>=2&&(!WaitingForOffer||spawn.ElapsedMilliseconds-hiddenSince>=3000))
                    throw new EndVisit("Shield no longer confirmed");
            }
            int seconds=(Remaining+999)/1000;
            if(lastSeconds!=seconds){
                Report(phase+" · "+plan.Paid+"/"+plan.Limit+" rolls · "+plan.Paid*RollSession.Price+" silver · Menu in "+seconds+"s",true);
                lastSeconds=seconds;
            }
            int left=(int)(until-spawn.ElapsedMilliseconds);
            if(left<=0)return;
            Wait(Math.Min(Math.Min(left,100),Math.Max(0,Remaining)));
        }
    }
    int Balance(int timeout,int previous=-1){
        long end=spawn.ElapsedMilliseconds+timeout;
        int last=-1;
        while(spawn.ElapsedMilliseconds<end){
            Guard();
            int request=Interlocked.Increment(ref sequence);
            Worker.Post(new{kind="rollBalance",request=request});
            long limit=Math.Min(end,spawn.ElapsedMilliseconds+400);
            while(spawn.ElapsedMilliseconds<limit){
                Guard(35);
                var response=balanceReply;
                if(response==null||response.request!=request)continue;
                int amount=response.amount;
                if(amount>=0&&amount!=previous&&amount==last)return amount;
                last=amount;break;
            }
            Guard(125);
        }
        throw new EndVisit("Silver unconfirmed · no further clicks");
    }
    // Background tasks only read immutable crops. All input and timing stay
    // on the foreground loop, including during slow Windows OCR calls.
    T Read<T>(Rectangle area,Func<Bitmap,T> inspect){
        Guard();
        if(!window.Contains(area))throw new EndVisit("Reader outside the game window");
        return Inspect(Worker.Region(area),inspect);
    }
    T ReadFrame<T>(Bitmap source,Func<Bitmap,T> inspect){
        Guard();
        return Inspect((Bitmap)source.Clone(),inspect);
    }
    T Inspect<T>(Bitmap frame,Func<Bitmap,T> inspect){
        var task=System.Threading.Tasks.Task.Factory.StartNew(delegate(){
            using(frame)return inspect(frame);
        });
        long until=spawn.ElapsedMilliseconds+3800;
        while(!task.IsCompleted){
            Guard(40);
            if(spawn.ElapsedMilliseconds>until)throw new EndVisit("Reading timed out");
        }
        if(task.IsFaulted)throw new EndVisit("Could not read game text · check Windows OCR");
        return task.Result;
    }
    bool scanningBag;
    string[] baseline;
    string target;
    const int MinimumForRoll=12000;
    bool BagVisible(){
        Check();
        using(var b=Worker.Region(ScrollBag.Area(window)))return !ScrollBag.Panel(b).IsEmpty;
    }
    string[] Inventory(){
        Phase("Reading inventory");
        RequireShield();
        if(Remaining<4000)throw new EndVisit("No time to verify inventory");
        if(BagVisible())throw new EndVisit("Close inventory before starting");
        scanningBag=true;
        try{
            Tap(192,55);
            Guard(300);
            if(!BagVisible()){Guard(300);if(!BagVisible())throw new EndVisit("Inventory did not open");}
            var region=ScrollBag.Area(window);
            var first=Read(region,ScrollBag.Read);
            if(first==null)throw new EndVisit("Inventory unreadable");
            var second=Read(region,ScrollBag.Read);
            if(second==null||!first.SequenceEqual(second))throw new EndVisit("Scroll list changed while reading");
            return first;
        }finally{
            scanningBag=false;
            Check();
            if(BagVisible()){Tap(192,55);Wait(210);}
            if(BagVisible())throw new EndVisit("Close inventory manually");
            misses=0;nextShield=0;
        }
    }
    void RequireShield(){
        Guard();
        if(!Shield())throw new EndVisit("Shield not confirmed");
    }
    void Sit(){
        Phase("Equipping Day Farm chair");
        RequireShield();
        if(Remaining<r.chairWait+MinimumForRoll)throw new EndVisit("Not enough time to sit and roll");
        Tap(Slot(r.key),30);
        Guard(r.chairWait);
        RequireShield();
        Click("center");
        Guard(450);
        RequireShield();
        Phase("Unequipping chair");
        Tap(Slot(r.key),55);
        Guard(420);
    }
    static bool SameNpc(Point a,Point b){
        return Math.Abs(a.X-b.X)<=8&&Math.Abs(a.Y-b.Y)<=8;
    }
    void Meet(){
        Phase("Locating Xenyari");
        long until=spawn.ElapsedMilliseconds+8500;
        Point? last=null;
        string failure="Xenyari not visible · show the head and uniform";
        while(spawn.ElapsedMilliseconds<until){
            Guard(120);
            if(Remaining<MinimumForRoll)throw new EndVisit("Not enough time for interaction",true);
            if(misses!=0)continue;
            CheckDayReminder();
            // The player may have opened the ordinary shop during acquisition.
            // Payment still requires a fresh match and the normal approval.
            if(OfferVisible()&&VerifiedOffer()){choiceStarted=spawn.ElapsedMilliseconds;return;}
            var p=LocateNpc();
            if(!p.HasValue){last=null;continue;}
            if(!Worker.Owns(p.Value))throw new EndVisit("Another window covers Xenyari");
            if(!last.HasValue||!SameNpc(last.Value,p.Value)){
                last=p;
                failure="Xenyari moved · keep the camera still";
                continue;
            }
            if(!LocateMenu().HasValue){
                failure="Xenyari found · Menu button not visible";
                continue;
            }
            Aim(p.Value);Guard(140);
            // Shield particles and pointer animation can obscure the uniform for a few frames.
            // Keep the cursor still. A different location always requires a fresh acquisition.
            Point? check=null;
            for(int attempt=0;attempt<6&&spawn.ElapsedMilliseconds<until;attempt++){
                if(attempt>0)Guard(85);
                if(Cursor.Position!=p.Value||!Worker.Owns(p.Value))
                    throw new EndVisit("Pointer moved before NPC click · unlock the cursor");
                check=LocateNpc();
                if(check.HasValue)break;
            }
            if(!check.HasValue||!SameNpc(p.Value,check.Value)){
                failure="Lost Xenyari on hover · adjust camera";
                last=null;continue;
            }
            RequireShield();
            if(Remaining<MinimumForRoll)throw new EndVisit("Not enough time for interaction",true);
            if(!LocateMenu().HasValue||Cursor.Position!=p.Value||!Worker.Owns(p.Value))throw new EndVisit("NPC click interrupted");
            Tap(1,95);
            choiceStarted=spawn.ElapsedMilliseconds;
            Phase("Clicked Xenyari");
            Guard(450);
            return;
        }
        // The chair can hide the uniform. Leave the pointer alone while
        // the player opens the shop or a delayed response finishes loading.
        Phase("Waiting for Xenyari · click the NPC if needed");
        choiceStarted=spawn.ElapsedMilliseconds;
        while(WaitingForOffer&&Remaining>MinimumForRoll){
            Guard(200);
            CheckDayReminder();
            if(ShopReady()&&VerifiedOffer())return;
        }
        throw new EndVisit(failure);
    }
    // The only dialogue read before payment is the ordinary shop panel.
    // No mouse movement is performed while waiting for the player's choice.
    bool OfferVisible(){
        Check();
        using(var b=Worker.Region(GachaScreen.OfferBox(window)))return GachaScreen.SameOffer(b,b);
    }
    bool VerifiedOffer(){
        return OfferVisible()&&Read(GachaScreen.OfferBox(window),GachaScreen.Offer);
    }
    void Purchase(){
        if(!plan.AutoPay){
            Phase("Choose the creature and pay in game");
            plan.Reserve();
            return;
        }
        Phase("Choose the creature · waiting for Xenyari’s offer");
        var box=GachaScreen.OfferBox(window);
        while(Remaining>MinimumForRoll){
            Guard(240);
            CheckDayReminder();
            if(!ShopReady())continue;
            using(var expected=Worker.Region(box)){
                // Tie the OCR finding to the exact frame used at click time.
                if(!ReadFrame(expected,GachaScreen.Offer))continue;
                if(Balance(1900)!=plan.Balance)throw new EndVisit("Silver changed before payment");
                if(Remaining<=MinimumForRoll||Worker.GetAsyncKeyState(1)<0)continue;
                var p=new Point(box.Left+175,box.Top+126);
                using(var now=Worker.Region(box))
                    if(!GachaScreen.SameOffer(expected,now)||!Worker.Owns(p))continue;
                RequireShield();
                choiceStarted=-1;
                Aim(p);Guard(95);
                using(var now=Worker.Region(box)){
                    if(!GachaScreen.SameOffer(expected,now)||Cursor.Position!=p||!Worker.Owns(p)||
                        Worker.GetAsyncKeyState(1)<0||Remaining<=MinimumForRoll)
                        throw new EndVisit("Offer changed · payment cancelled");
                    RequireShield();
                    plan.Reserve();
                    Tap(1,70);
                    return;
                }
            }
        }
        throw new EndVisit("No verified offer before cutoff",true);
    }
    // The delivered scroll has a single centered Bye. Never retry Pay, even
    // if the receipt or balance cannot be read. A missing receipt can mean
    // the player already closed it, so still verify the debit and inventory.
    bool CloseReceipt(int timeout){
        if(!plan.Pending)return false;
        Phase("Waiting for the scroll receipt");
        var box=GachaScreen.OfferBox(window);
        long end=spawn.ElapsedMilliseconds+timeout;
        while(spawn.ElapsedMilliseconds<end&&Remaining>4500){
            Guard(180);
            if(Worker.GetAsyncKeyState(1)<0)continue;
            using(var expected=Worker.Region(box)){
                if(!ReadFrame(expected,GachaScreen.Receipt))continue;
                DismissBye(expected,false);
                return true;
            }
        }
        return false;
    }
    void DismissBye(Bitmap expected,bool returningNow){
        var box=GachaScreen.OfferBox(window);
        Action<int> pause=returningNow?(Action<int>)Wait:Guard;
        // Keep the OCR-verified frame. Only this exact dialogue may be
        // retried, even if a new offer appears at the same position.
        for(int attempt=0;attempt<3;attempt++){
            if(!returningNow&&Remaining<1500)throw new EndVisit("Menu cutoff · closing Bye");
            Report("Closing Xenyari dialogue · Bye "+(attempt+1)+"/3",true);
            if(returningNow)Check();else RequireShield();
            var close=new Point(box.Left+(attempt==0?252:248),box.Top+126);
            if(!Worker.Owns(close)||Worker.GetAsyncKeyState(1)<0)
                throw new Exception("Dialogue covered or mouse held · check Bye");
            using(var now=Worker.Region(box))
                if(!GachaScreen.SameReceipt(expected,now))
                    throw new Exception("Dialogue changed before Bye · check dialogue");
            Aim(close);pause(135);
            if(returningNow)Check();else RequireShield();
            using(var now=Worker.Region(box)){
                if(Cursor.Position!=close||!Worker.Owns(close)||Worker.GetAsyncKeyState(1)<0||
                   !GachaScreen.SameReceipt(expected,now))
                    throw new Exception("Dialogue or pointer changed · check Bye");
                Tap(1,105);
            }
            // Two clear frames confirm dismissal. A flicker never
            // authorizes another click or counts as a closed panel.
            pause(460);
            int clear=0;
            for(int sample=0;sample<3;sample++){
                if(sample>0)pause(155);
                using(var now=Worker.Region(box)){
                    if(GachaScreen.SameReceipt(expected,now)){clear=0;continue;}
                    if(++clear<2)continue;
                    // Bright scenery can pass the cheap ink check after
                    // the panel disappears. Confirm labels with OCR.
                    if(GachaScreen.SameOffer(now,now)&&GachaScreen.Offer(now))
                        throw new Exception("Shop changed after Bye · check dialogue");
                    if(GachaScreen.SameReceipt(now,now)&&GachaScreen.KnownBye(now))
                        throw new Exception("Dialogue changed after Bye · check dialogue");
                    return;
                }
            }
        }
        throw new Exception("Bye unconfirmed after 3 clicks · check dialogue");
    }
    long nextReminder;
    void CheckDayReminder(){
        if(spawn.ElapsedMilliseconds<nextReminder||Worker.GetAsyncKeyState(1)<0)return;
        nextReminder=spawn.ElapsedMilliseconds+550;
        Check();
        using(var b=Worker.Region(GachaScreen.OfferBox(window))){
            if(!GachaScreen.SameReceipt(b,b)||!ReadFrame(b,GachaScreen.DayReminder))return;
            choiceStarted=-1;
            DismissBye(b,false);
            FinishRoll("Xenyari · wait for the next day · no purchase");
        }
    }
    // Menu cannot work with a shop panel open. This final check also covers
    // early exits (including failed NPC acquisition) and the Menu-only command.
    bool ClearBeforeMenu(){
        Check();
        using(var b=Worker.Region(GachaScreen.OfferBox(window))){
            if(!GachaScreen.KnownBye(b))return false;
            DismissBye(b,true);
            return true;
        }
    }
    void TestShop(){
        if(m.cmd!="testNpc"||plan.AutoPay)throw new Exception("Use Test NPC click for this check");
        Phase("Test · choose the creature in game · waiting for the offer");
        long end=choiceStarted+35000;
        var box=GachaScreen.OfferBox(window);
        while(spawn.ElapsedMilliseconds<end&&Remaining>4500){
            Guard(200);
            CheckDayReminder();
            if(!ShopReady())continue;
            using(var expected=Worker.Region(box)){
                if(!ReadFrame(expected,GachaScreen.Offer))continue;
                var bye=new Point(box.Left+310,box.Top+126);
                RequireShield();
                if(!Worker.Owns(bye)||Worker.GetAsyncKeyState(1)<0)continue;
                choiceStarted=-1;
                Aim(bye);Guard(140);
                using(var now=Worker.Region(box)){
                    if(!GachaScreen.SameOffer(expected,now)||Cursor.Position!=bye||
                       !Worker.Owns(bye)||Worker.GetAsyncKeyState(1)<0)continue;
                    RequireShield();
                    Tap(1,95);
                }
            }
            Guard(600);
            if(VerifiedOffer())throw new EndVisit("Test · Bye unconfirmed · no payment");
            throw new EndVisit("Test · selected Bye · no payment");
        }
        throw new EndVisit("Test · no verified offer · no payment");
    }
    // Spend the unused part of this visit seated. The clock starts at Play,
    // so loading, the shop and inventory checks all count towards the same limit.
    void FinishRoll(string reason,bool repeat=false){
        if(r.stayForDays&&m.cmd=="start"&&!plan.Pending&&Remaining>300){
            Phase(reason+" · staying seated for days");
            RequireShield();
            while(Remaining>300){
                Guard(Math.Min(500,Remaining-300));
            }
        }
        throw new EndVisit(reason,repeat);
    }
    void Visit(){
        Phase("Waiting for spawn protection");
        long end=spawn.ElapsedMilliseconds+2200;
        int good=0;
        while(Remaining>0&&spawn.ElapsedMilliseconds<end&&good<2){
            if(Shield())good++;else good=0;
            Wait(110);
        }
        if(good<2)throw new EndVisit("Shield not confirmed");
        Sit();
        if(m.cmd=="testNpc"){
            Meet();
            TestShop();
            return;
        }
        var current=Inventory();
        if(target.Length>=3&&current.Contains(target))throw new EndVisit("Already have "+r.desired);
        if(baseline!=null&&!baseline.SequenceEqual(current))throw new EndVisit("Inventory changed between visits");
        baseline=current;
        while(true){
            if(Remaining<MinimumForRoll+5000)throw new EndVisit("Chair timer · starting fresh",plan.CanContinue);
            Phase("Checking silver");
            int start=Balance(2300);
            if(!plan.Ready(start))throw new EndVisit(start<RollSession.Price?"Not enough silver":"Silver changed");
            if(VerifiedOffer())throw new EndVisit("Close existing dialogue before starting");
            Meet();
            Purchase();
            bool delivered=plan.AutoPay&&CloseReceipt(2300);
            if(plan.AutoPay)Phase("Verifying 250 silver payment");
            int after=Balance(plan.AutoPay?5000:Math.Max(0,Remaining-4500),start);
            if(!plan.Debit(after))throw new EndVisit("Unexpected balance · check your silver");
            choiceStarted=-1;
            done=plan.Paid;
            // A slow server may deliver the dialogue after the balance updates.
            if(!delivered)delivered=CloseReceipt(4000);
            Guard(650);
            var updated=Inventory();
            var reward=ScrollBag.NewReward(baseline,updated);
            if(reward==null){
                // A verified delivery at the cap is final. Never infer a scroll
                // name or allow another purchase from the receipt alone.
                if(delivered&&plan.Paid==plan.Limit){
                    plan.Result(false);
                    FinishRoll("Scroll delivered · check name in inventory");
                }
                throw new EndVisit("New scroll not confirmed · check inventory");
            }
            baseline=updated;
            plan.Result(reward==target);
            string result="Received "+reward;
            if(plan.Found)FinishRoll("Found "+r.desired);
            if(!plan.CanContinue)FinishRoll(result+(plan.Paid>=plan.Limit?" · roll limit":" · low silver"));
            if(Remaining<MinimumForRoll+5000)FinishRoll(result+" · refreshing chair",true);
            Phase(result);
            Guard(450);
            if(VerifiedOffer()){
                Phase("Payment verified · waiting for the previous shop to close");
                while(Remaining>MinimumForRoll+5000&&OfferVisible())Guard(250);
                if(OfferVisible())throw new EndVisit("Shop still open · no repeat charge");
            }
        }
    }
    string Gacha(){
        if(window.Width<640||window.Height<400)throw new Exception("Enlarge the Roblox window before starting Gacha.");
        if(m.cmd=="inspectNpc"){
            var hit=LocateNpc();
            return (hit.HasValue?"NPC found · "+(hit.Value.X-window.X)+", "+(hit.Value.Y-window.Y):"NPC not confirmed")+
                (Shield()?" · blue shield visible":" · shield not confirmed")+
                (LocateMenu().HasValue?" · Menu visible":" · Menu not confirmed");
        }
        target=ScrollBag.Target(r.desired);
        if(m.cmd=="testBag"){
            using(var b=Worker.Region(ScrollBag.Area(window))){
                var names=ScrollBag.Read(b);
                return names==null?"Open inventory with the backtick key and retry":
                    "Scrolls · "+(names.Length>0?string.Join(", ",names):"none visible")+
                    (names.Contains(target)?" · target found":"");
            }
        }
        deadline=GachaScreen.Cutoff(r.farmWait,r.margin);
        if(r.chairWait<0||r.chairWait>60000||deadline<r.chairWait+21000||r.menuWait<0||r.menuWait>3600000)
            throw new Exception("Check Day Farm timing · leave 21 seconds after chair delay");
        Slot(r.key);
        plan=m.cmd=="testNpc"?new RollSession(1,0,""):new RollSession(r.count,r.approvedSilver,target);
        for(;;){
            nextReminder=0;spawn=null;choiceStarted=hiddenSince=-1;misses=0;nextShield=0;lastSeconds=-1;
            int paidBefore=plan.Paid;
            PlayDay();
            string reason;
            bool repeat=false;
            try{Visit();reason="Finished";}
            catch(EndVisit e){reason=e.Message;repeat=e.resume&&plan.CanContinue&&plan.Paid>paidBefore;}
            if(ClearBeforeMenu()){repeat=false;reason+=" · dismissed Bye";}
            ReturnToMenu(reason);
            if(!repeat&&plan.Pending)return reason+" · check silver and inventory before restarting · "+menuResult;
            if(!repeat)return reason+" · "+plan.Paid+" verified · "+plan.Paid*RollSession.Price+" silver · "+menuResult;
            Report("Chair cycle complete · waiting before Play",true);
            Wait(r.menuWait);
        }
    }
}

// Only inspect the visible, framed inventory and numbered hotbar cards.
static class ScrollBag {
    public static Rectangle Area(Rectangle game){
        int w=Math.Min(game.Width,1600),h=Math.Min(game.Height,game.Height/2+125);
        return new Rectangle(game.Left+(game.Width-w)/2,game.Bottom-h,w,h);
    }
    static bool Gold(Bitmap b,int x,int y){
        Color c=b.GetPixel(x,y);
        return Math.Abs(c.R-230)+Math.Abs(c.G-171)+Math.Abs(c.B-113)<16;
    }
    public static Rectangle Panel(Bitmap b){
        int y=b.Height-81;
        if(y<110||b.Width<300)return Rectangle.Empty;
        int l=-1,r=-1;
        for(int x=0;x<b.Width;x++){
            if(!Gold(b,x,y-28)||!Gold(b,x,y-65)||!Gold(b,x,y-90))continue;
            if(l<0)l=x;
            r=x;
        }
        if(l<0||r-l<270)return Rectangle.Empty;
        for(int t=0;t<y-70;t++){
            if(!Gold(b,l+6,t)||!Gold(b,r-6,t))continue;
            int hits=0;
            for(int x=l+10;x<r-10;x+=20)if(Gold(b,x,t))hits++;
            if(hits*25>=r-l-20)return Rectangle.FromLTRB(l,t,r+1,y+1);
        }
        return Rectangle.Empty;
    }
    static bool Card(Bitmap b,int x,int y){
        int gold=0;
        for(int dx=8;dx<=53;dx+=9)if(Gold(b,x+dx,y+2))gold++;
        return gold>=4;
    }
    public static string Name(string label){
        string raw=GachaScreen.Normalize(label);
        if(raw.StartsWith("scrollof"))return raw.Substring(8);
        if(raw.StartsWith("scroll"))return raw.Substring(6);
        if(raw.EndsWith("scroll"))return raw.Substring(0,raw.Length-6);
        return "";
    }
    public static string Target(string label){
        string name=Name(label);
        return name!=""?name:GachaScreen.Normalize(label);
    }
    public static string[] Read(Bitmap b){
        var panel=Panel(b);
        if(panel.IsEmpty)return null;
        var list=new List<string>();
        int cards=0;
        for(int y=panel.Top+12;y+64<panel.Bottom;y+=70){
            for(int x=panel.Left+12;x+64<panel.Right;x+=70){
                if(!Card(b,x,y))continue;
                cards++;
                using(var part=b.Clone(new Rectangle(x+5,y+8,55,50),b.PixelFormat)){
                    var name=Name(Scanner.Text(part,4));
                    if(name.Length>=3)list.Add(name);
                }
            }
        }
        using(var bar=b.Clone(new Rectangle(0,b.Height-90,b.Width,90),b.PixelFormat)){
            foreach(var slot in Scanner.Scan(bar)){
                string name=Name(slot.text);
                if(name.Length>=3)list.Add(name);
            }
        }
        if(cards==0&&list.Count==0)return null;
        list.Sort(StringComparer.Ordinal);
        return list.ToArray();
    }
    public static string NewReward(string[] before,string[] after){
        if(before==null||after==null||after.Length!=before.Length+1)return null;
        var extra=new List<string>(after);
        foreach(var name in before)if(!extra.Remove(name))return null;
        return extra.Single();
    }
}
