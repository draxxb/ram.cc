// Local WASAPI output loopback. Only opened for an explicitly enabled Snap run.
// Spectrum template and thresholds from Rogue Lineage Assist Tool (MIT).
using System;
using System.Runtime.InteropServices;

sealed class Sound : IDisposable {
    [ComImport,Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface Devices {
        void EnumAudioEndpoints(int flow,int flags,out IntPtr result);
        void GetDefaultAudioEndpoint(int flow,int role,out Device result);
    }
    [ComImport,Guid("D666063F-1587-4E43-81F1-B948E807363F"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface Device {
        void Activate(ref Guid id,uint context,IntPtr parameters,[MarshalAs(UnmanagedType.Interface)]out Client result);
    }
    [ComImport,Guid("1CB9AD4C-DBFA-4c32-B178-C2F568A703B2"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface Client {
        void Initialize(int mode,uint flags,long duration,long period,IntPtr format,IntPtr session);
        void GetBufferSize(out uint frames);
        void GetStreamLatency(out long latency);
        void GetCurrentPadding(out uint frames);
        void IsFormatSupported(int mode,IntPtr format,out IntPtr closest);
        void GetMixFormat(out IntPtr format);
        void GetDevicePeriod(out long a,out long b);
        void Start();
        void Stop();
        void Reset();
        void SetEventHandle(IntPtr handle);
        void GetService(ref Guid id,[MarshalAs(UnmanagedType.Interface)]out Capture result);
    }
    [ComImport,Guid("C8ADBD64-E71E-48a0-A4DE-185C395CD317"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface Capture {
        void GetBuffer(out IntPtr data,out uint frames,out uint flags,IntPtr position,IntPtr clock);
        void ReleaseBuffer(uint frames);
        void GetNextPacketSize(out uint frames);
    }
    Devices devices;
    Device device;
    Client client;
    Capture capture;
    int rate=48000,channels=2;
    float[] data=new float[0];
    double threshold;
    public int casts,dings;
    public double score;
    public void Open(double match){
        threshold=match;
        devices=(Devices)Activator.CreateInstance(Type.GetTypeFromCLSID(new Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")));
        devices.GetDefaultAudioEndpoint(0,1,out device);
        Guid iid=typeof(Client).GUID;
        device.Activate(ref iid,23,IntPtr.Zero,out client);
        IntPtr format;
        client.GetMixFormat(out format);
        try{
            channels=Marshal.ReadInt16(format,2);rate=Marshal.ReadInt32(format,4);
            ushort tag=(ushort)Marshal.ReadInt16(format);
            if(tag==65534)tag=(ushort)Marshal.ReadInt16(format,24);
            if(tag!=3||Marshal.ReadInt16(format,14)!=32||rate<22050||rate>192000||channels<1||channels>16)
                throw new Exception("Unsupported audio output. Turn off sound matching.");
            client.Initialize(0,0x20000,2000000,0,format,IntPtr.Zero);
        }finally{Marshal.FreeCoTaskMem(format);}
        iid=typeof(Capture).GUID;
        client.GetService(ref iid,out capture);
        client.Start();
    }
    public void Pump(){
        for(int i=0;i<16;i++){
            uint frames,flags;IntPtr ptr;
            capture.GetNextPacketSize(out frames);
            if(frames==0)return;
            capture.GetBuffer(out ptr,out frames,out flags,IntPtr.Zero,IntPtr.Zero);
            int count=(int)frames*channels;
            try{
                if(data.Length<count)data=new float[count];
                if((flags&2)==0)Marshal.Copy(ptr,data,0,count);else Array.Clear(data,0,count);
            }finally{capture.ReleaseBuffer(frames);}
            for(int j=0;j<count;j+=channels){
                double mono=0;
                for(int c=0;c<channels;c++)mono+=data[j+c];
                Feed(mono/channels);
            }
        }
    }
    public void Dispose(){
        if(client!=null)try{client.Stop();}catch(COMException){}
        foreach(var obj in new object[]{capture,client,device,devices})if(obj!=null)Marshal.ReleaseComObject(obj);
    }
    const int N=1024;
    static readonly double[] template={0.14,0.062,0.111,0.062,0.091,0.108,0.156,0.211,0.231,0.412,0.371,0.361,0.318,0.259,0.248,0.175,0.16,0.178,0.17,0.185};
    readonly double[] input=new double[N],re=new double[N],im=new double[N],refPower=new double[N/2],hann=new double[N];
    readonly double[,] bands=new double[12,20];
    readonly double[] totals=new double[12];
    double time,low=-1,lastDing=-2,lastCast=-2;
    int cursor,framesSeen;
    public Sound(){for(int i=0;i<N;i++)hann[i]=0.5-0.5*Math.Cos(2*Math.PI*i/(N-1));}
    void Feed(double value){
        input[cursor++]=value;
        if(cursor<N)return;
        Analyze();Array.Copy(input,256,input,0,N-256);cursor=N-256;time+=256.0/rate;
    }
    void Analyze(){
        for(int i=0,j=0;i<N;i++){
            re[j]=input[i]*hann[i];im[j]=0;
            int bit=N>>1;
            while((j&bit)!=0){j^=bit;bit>>=1;}
            j^=bit;
        }
        for(int len=2;len<=N;len*=2){
            double cr=Math.Cos(-2*Math.PI/len),ci=Math.Sin(-2*Math.PI/len);
            for(int i=0;i<N;i+=len){
                double x=1,y=0;
                for(int j=i;j<i+len/2;j++){
                    int k=j+len/2;
                    double a=x*re[k]-y*im[k],b=x*im[k]+y*re[k];
                    re[k]=re[j]-a;im[k]=im[j]-b;re[j]+=a;im[j]+=b;
                    double next=x*cr-y*ci;y=y*cr+x*ci;x=next;
                }
            }
        }
        double lo=0,hi=0,limit=Math.Min(16000,rate/2-100),scale=20/Math.Log(limit/1200);
        int n=0,idx=framesSeen++%12;
        totals[idx]=0;
        for(int i=0;i<20;i++)bands[idx,i]=0;
        for(int i=1;i<N/2;i++){
            double f=(double)i*rate/N,p=re[i]*re[i]+im[i]*im[i];
            if(f>=500&&f<=8000)refPower[n++]=p;
            if(f>=3050&&f<=3350)lo=Math.Max(lo,p);
            if(f>=4650&&f<=5000)hi=Math.Max(hi,p);
            if(f>=1200&&f<limit){
                int k=Math.Min(19,(int)(Math.Log(f/1200)*scale));bands[idx,k]+=p;totals[idx]+=p;
            }
        }
        Array.Sort(refPower,0,n);
        double floor=Math.Max(0.000025,225*refPower[n/2]);
        if(lo>floor)low=time;
        if(hi>floor&&time-low<=0.35&&time-lastDing>=0.6){dings++;low=-1;lastDing=time;}
        int peak=(idx+9)%12;double power=totals[peak];
        if(framesSeen<12||power<0.0001||power<6*totals[(peak+7)%12])return;
        for(int j=0;j<7;j++)if(totals[(idx+12-j)%12]>power)return;
        double norm=0,dot=0;
        for(int j=0;j<20;j++){norm+=template[j]*template[j];dot+=template[j]*Math.Sqrt(bands[peak,j]);}
        score=dot/Math.Sqrt(norm*power);
        if(score>=threshold&&time-lastCast>=0.05){lastCast=time;casts++;}
    }
    public static void Test(){
        using(var s=new Sound()){
            s.threshold=.99;
            for(int j=0;j<12000;j++)s.Feed(j<4800?0:Math.Sin(2*Math.PI*(j<7700?3200:4800)*j/48000));
            if(s.dings!=1||s.casts!=0)throw new Exception("Audio detection failed");
            Console.WriteLine("Synthetic mana ding OK");
        }
    }
}
