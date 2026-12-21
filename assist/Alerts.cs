using System;
using System.IO;
using System.Net;
using System.Text;
using System.Text.RegularExpressions;
using System.Drawing.Imaging;
using System.Web.Script.Serialization;

// The URL is supplied for this session only. Never log it or include account details.
static class Alerts {
    public static bool Valid(string url){
        return url!=null&&Regex.IsMatch(url,@"\Ahttps://discord\.com/api/webhooks/[0-9]{10,25}/[a-zA-Z0-9_-]{20,150}\z");
    }
    public static bool Send(string url,string status,bool includeGame){
        if(!Valid(url))return false;
        try{
            string boundary="ramcc"+Guid.NewGuid().ToString("N");
            var req=(HttpWebRequest)WebRequest.Create(url);
            req.AllowAutoRedirect=false;req.Method="POST";req.Timeout=4500;req.ReadWriteTimeout=4500;
            req.ContentType="multipart/form-data; boundary="+boundary;
            using(var body=new MemoryStream()){
                Action<string> write=s=>{byte[] b=Encoding.UTF8.GetBytes(s);body.Write(b,0,b.Length);};
                write("--"+boundary+"\r\nContent-Disposition: form-data; name=\"payload_json\"\r\nContent-Type: application/json\r\n\r\n");
                write(new JavaScriptSerializer().Serialize(new{content="ram.cc · "+status,allowed_mentions=new{parse=new string[0]}}));
                if(includeGame&&Worker.Foreground()){
                    using(var bitmap=Worker.Capture()){
                        write("\r\n--"+boundary+"\r\nContent-Disposition: form-data; name=\"files[0]\"; filename=\"game.jpg\"\r\nContent-Type: image/jpeg\r\n\r\n");
                        bitmap.Save(body,ImageFormat.Jpeg);
                    }
                }
                write("\r\n--"+boundary+"--\r\n");req.ContentLength=body.Length;
                using(var stream=req.GetRequestStream()){body.WriteTo(stream);}
            }
            using(var response=(HttpWebResponse)req.GetResponse())return (int)response.StatusCode/100==2;
        }catch{return false;}
    }
}
