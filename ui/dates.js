const g2j=(gy,gm,gd)=>{const m=[0,31,59,90,120,151,181,212,243,273,304,334],y2=gm>2?gy+1:gy;let d=355666+365*gy+~~((y2+3)/4)-~~((y2+99)/100)+~~((y2+399)/400)+gd+m[gm-1],jy=-1595+33*~~(d/12053);d%=12053;jy+=4*~~(d/1461);d%=1461;if(d>365){jy+=~~((d-1)/365);d=(d-1)%365}return[jy,d<186?1+~~(d/31):7+~~((d-186)/30),1+(d<186?d%31:(d-186)%30)]};
const j2g=(jy,jm,jd)=>{jy+=1595;let d=-355668+365*jy+~~(jy/33)*8+~~((jy%33+3)/4)+jd+(jm<7?(jm-1)*31:(jm-7)*30+186),gy=400*~~(d/146097);d%=146097;if(d>36524){gy+=100*~~(--d/36524);d%=36524;if(d>=365)d++}gy+=4*~~(d/1461);d%=1461;if(d>365){gy+=~~((d-1)/365);d=(d-1)%365}let gd=d+1,gm=0;const a=[0,31,(gy%4==0&&gy%100!=0)||gy%400==0?29:28,31,30,31,30,31,31,30,31,30,31];for(;gm<13&&gd>a[gm];gm++)gd-=a[gm];return[gy,gm,gd]};
const iso2j=i=>g2j(...i.split("-").map(Number));
const inDate=i=>{if(db.cal!=="j"||!i)return i;const[y,m,d]=iso2j(i);return`${y}/${pad(m)}/${pad(d)}`};
const j2iso=t=>{const m=/^(\d{4})[\/-](\d{1,2})[\/-](\d{1,2})$/.exec(t.trim().replace(/[۰-۹]/g,c=>c.charCodeAt(0)-1776));if(!m)return null;const j=m.slice(1).map(Number),[a,b,c]=j2g(...j);const r=`${a}-${pad(b)}-${pad(c)}`;return iso2j(r).join()===j.join()?r:null};
const fmt=(i,o)=>new Date(i+"T12:00").toLocaleDateString(db.cal==="j"?"fa-IR-u-ca-persian-nu-latn":"en-US",o);
const fd=i=>db.cal==="j"?fmt(i,{year:"numeric",month:"short",day:"numeric"}):i;
const wd=i=>(new Date(i+"T12:00").getDay()+(db.cal==="j"?1:0))%7;
const dn=i=>db.cal==="j"?iso2j(i)[2]:+i.slice(8);
const mk=i=>db.cal==="j"?iso2j(i).slice(0,2).join():i.slice(0,7);

