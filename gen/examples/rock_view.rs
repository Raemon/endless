// cargo run --release --example rock_view -- seed relief cliffs form out.ppm [plain]  : rock without a browser, in seconds: from far, the foot, in reach, the side, the top. `plain` draws bare boxes.
use gen::*;
type V=[f32;3];
fn sub(a:V,b:V)->V{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]} fn dot(a:V,b:V)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]} fn cross(a:V,b:V)->V{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]} fn nrm(a:V)->V{let l=dot(a,a).sqrt().max(1e-9);a.map(|q|q/l)}
fn h3(p:V)->V{let mut p=[(p[0]*0.1031).rem_euclid(1.),(p[1]*0.1130).rem_euclid(1.),(p[2]*0.0973).rem_euclid(1.)];let d=p[0]*(p[1]+33.33)+p[1]*(p[0]+33.33)+p[2]*(p[2]+33.33);p=p.map(|q|q+d);[((p[0]+p[1])*p[2]).rem_euclid(1.),((p[0]+p[0])*p[1]).rem_euclid(1.),((p[1]+p[0])*p[0]).rem_euclid(1.)]}
fn vn3(p:V)->V{let i=p.map(|q|q.floor());let f=[0,1,2].map(|k|{let t=p[k]-i[k];t*t*(3.-2.*t)});let mut o=[0.;3];for k in 0..8{let c=[(k&1) as f32,(k>>1&1) as f32,(k>>2) as f32];let w=(0..3).map(|a|if c[a]>0.{f[a]}else{1.-f[a]}).product::<f32>();let h=h3([i[0]+c[0],i[1]+c[1],i[2]+c[2]]);for a in 0..3{o[a]+=w*h[a];}}o}
fn sm(a:f32,b:f32,x:f32)->f32{let t=((x-a)/(b-a)).clamp(0.,1.);t*t*(3.-2.*t)}
include!("shape.inc");
struct Buf{w:usize,h:usize,z:Vec<f32>,t:Vec<u32>}
impl Buf{fn new(w:usize,h:usize)->Buf{Buf{w,h,z:vec![-1e9;w*h],t:vec![u32::MAX;w*h]}}
 /// Nearest is greatest: `s` is screen x, y and closeness.
 fn tri(&mut self,s:[V;3],id:u32){let f=|k:usize,m:f32|(s.iter().map(|q|q[k]).fold(1e9,f32::min).max(0.),s.iter().map(|q|q[k]).fold(-1e9,f32::max).min(m-1.));let (x0,x1)=f(0,self.w as f32);let (y0,y1)=f(1,self.h as f32);if x1<x0||y1<y0{return}
  let a=(s[1][0]-s[0][0])*(s[2][1]-s[0][1])-(s[2][0]-s[0][0])*(s[1][1]-s[0][1]);if a.abs()<1e-9{return}
  for y in y0 as usize..=y1 as usize{for x in x0 as usize..=x1 as usize{let (px,py)=(x as f32+0.5,y as f32+0.5);let e=|i:usize,j:usize|((s[j][0]-s[i][0])*(py-s[i][1])-(px-s[i][0])*(s[j][1]-s[i][1]))/a;let (l0,l1,l2)=(e(1,2),e(2,0),e(0,1));if l0<0.||l1<0.||l2<0.{continue}let z=l0*s[0][2]+l1*s[1][2]+l2*s[2][2];let k=y*self.w+x;if z>self.z[k]{self.z[k]=z;self.t[k]=id;}}}}}
fn main(){
 let a:Vec<String>=std::env::args().collect();let v=|i:usize|a[i].parse::<f32>().unwrap();let form=v(4) as usize;let plain=a.len()>6;
 let o=std::process::Command::new(std::env::current_exe().unwrap().with_file_name("cliffs")).args([&a[1],&a[2],&a[3]]).output().expect("build the example `cliffs` too");let l:Vec<f64>=String::from_utf8(o.stdout).unwrap().lines().map(|l|l.split(' ').map(|q|q.parse().unwrap()).collect::<Vec<f64>>()).find(|q|q[0] as usize==form).expect("no such country near");
 let (fx,fz,ux,uz,tall)=(l[1],l[2],l[3] as f32,l[4] as f32,l[5] as f32);init(v(1) as u32,v(2),v(3),-1.,-1.,-1.,-1.,-1.,-1.);let fl=|i:usize|unsafe{std::slice::from_raw_parts(fptr(i),flen(i))}.to_vec();
 let mut tris:Vec<([V;3],V)>=vec![];let (cx,cz)=((fx/96.).floor() as i32,(fz/96.).floor() as i32);let mut n=[0,0];
 for i in -2..=2{for j in -2..=2{chunk(cx+i,cz+j,96.,48,0);let (ox,oz)=(((cx+i) as f64*96.-fx) as f32,((cz+j) as f64*96.-fz) as f32);let p=fl(0);let idx=unsafe{std::slice::from_raw_parts(iptr(0),ilen(0))}.to_vec();let m=unsafe{std::slice::from_raw_parts(bptr(),blen())}.to_vec();let mut b=fl(4);
  for t in idx.chunks(3){let q=[t[0],t[1],t[2]].map(|k|{let k=k as usize*3;[p[k]+ox,p[k+1],p[k+2]+oz]});let k=t[0] as usize*16;let up=nrm(cross(sub(q[1],q[0]),sub(q[2],q[0])))[1].abs();let c=|o:usize|[0,1,2].map(|q|(m[k+o+q] as f32/255.).powi(2));let st=sm(0.84,0.62,up);let (g,r,lo)=(c(0),c(4),c(12));let ba=sm(0.32,0.68,m[k+3] as f32/255.);let sn=m[k+8] as f32/255.;tris.push((q,[0,1,2].map(|a|{let x=g[a]+(lo[a]-g[a])*ba;let x=x+(r[a]*0.95-x)*st;x+(0.62-x)*sn*(1.-st*0.72)})));}
  n[0]+=b.len()/12;holds(cx+i,cz+j,96.,48);let hb=fl(4);n[1]+=hb.len()/12;b.extend(hb);
  for q in b.chunks(12){let c=[q[0]+ox,q[1],q[2]+oz];let d=c[0].hypot(c[2]);let how=q[7] as u32;if (how>>7)&3==2&&d>50.{continue}for (t,top) in shape(c,[q[4],q[5],q[6]],(how>>5)&3,d<40.&&!plain,plain,[(fx%512.) as f32,(fz%512.) as f32]){let k=if top>0.75&&q[11]>0.{sm(0.05,0.4,q[11].min(1.))*0.85}else{0.};let s=(q[11]-1.).max(0.)*sm(0.25,0.6,top);tris.push((t,[0,1,2].map(|a|{let x=q[8+a]*(1.-k)+[0.12,0.14,0.05][a]*k;x+(0.6-x)*s})));}}}}
 eprintln!("{} pieces, {} holds, {} triangles",n[0],n[1],tris.len());
 let y0=height(fx,fz);let b=tall.min(45.);let sun=nrm([-ux*0.55+uz*0.75,0.75,-uz*0.55-ux*0.75]);let sr=nrm(cross([0.,1.,0.],sun));let su=cross(sun,sr);let sn=2400;let sc=sn as f32/150.;let mid=[ux*20.,y0+20.,uz*20.];
 let sp=|w:V|{let d=sub(w,mid);[dot(d,sr)*sc+sn as f32/2.,dot(d,su)*sc+sn as f32/2.,dot(d,sun)]};let mut sh=Buf::new(sn,sn);for (t,_) in &tris{sh.tri(t.map(sp),0);}
 let mut plan=Buf::new(1200,1200);for (t,_) in &tris{plan.tri(t.map(|p|[p[0]*10.+600.,p[2]*10.+600.,p[1]]),0);}let at=|b:f32,y:f32,s:f32|[ux*b-uz*s,y,uz*b+ux*s];
 let g=|b:f32,s:f32|{let p=at(b,0.,s);let (x,z)=((p[0]*10.+600.) as usize,(p[2]*10.+600.) as usize);if x<1200&&z<1200{plan.z[z*1200+x]}else{height(fx+p[0] as f64,fz+p[2] as f64)}};
 let mut near=-3.;while near<12.&&g(near+0.9,0.)-g(near,0.)<1.6{near+=0.3;}let mut high=1.;while high<40.&&g(high,0.)<y0+b*0.6{high+=1.;}
 let views=[(at(-95.,(y0+14.).max(g(-95.,0.)+2.),0.),at(10.,y0+b*0.5,0.)),(at(-9.,g(-9.,2.)+1.7,2.),at(2.,y0+(b*0.5).min(9.),0.)),(at(near,g(near,0.)+1.7,0.),at(near+2.,g(near,0.)+1.9,0.3)),(at(-6.,y0+b*0.3,-22.),at(b*0.3,y0+b*0.32,0.)),(at(high,g(high,0.)+1.6,0.),at(high-5.,g(high,0.)-5.,0.))];
 let (w,h)=(720,500);let mut img=vec![0u8;w*h*3*views.len()];
 for (vi,(e,t)) in views.iter().enumerate(){let f=nrm(sub(*t,*e));let r=nrm(cross(f,[0.,1.,0.]));let u=cross(r,f);let mut bf=Buf::new(w,h);let fo=h as f32/2./29f32.to_radians().tan();let pj=|p:V|{let d=sub(p,*e);let z=dot(d,f);[w as f32/2.+dot(d,r)/z*fo,h as f32/2.-dot(d,u)/z*fo,1./z]};
  for (id,(t,_)) in tris.iter().enumerate(){let zs=t.map(|p|dot(sub(p,*e),f)-0.05);let mut poly=vec![];for i in 0..3{let j=(i+1)%3;if zs[i]>=0.{poly.push(t[i]);}if (zs[i]>=0.)!=(zs[j]>=0.){let k=zs[i]/(zs[i]-zs[j]);poly.push([0,1,2].map(|a|t[i][a]+k*(t[j][a]-t[i][a])));}}for i in 1..poly.len().max(1)-1{bf.tri([poly[0],poly[i],poly[i+1]].map(pj),id as u32);}}
  for y in 0..h{for x in 0..w{let k=y*w+x;let sky=[0.55,0.68,0.85];let mut c=sky;if bf.t[k]!=u32::MAX{let (t,col)=&tris[bf.t[k] as usize];let z=1./bf.z[k];let dir=[0,1,2].map(|a|f[a]+r[a]*(x as f32+0.5-w as f32/2.)/fo-u[a]*(y as f32+0.5-h as f32/2.)/fo);let p=[0,1,2].map(|a|e[a]+dir[a]*z);let mut m=nrm(cross(sub(t[1],t[0]),sub(t[2],t[0])));if dot(m,dir)>0.{m=m.map(|q|-q);}
    let s=sp(p);let mut lit=0.;for a in -1..=1{for b in -1..=1{let (i,j)=(s[0] as i32+a,s[1] as i32+b);if i<0||j<0||i>=sn as i32||j>=sn as i32||sh.z[j as usize*sn+i as usize]<s[2]+0.12{lit+=1./9.;}}}
    let tx=0.72+0.3*vn3(p.map(|v|v*6.))[0]+0.25*vn3(p.map(|v|v*1.7+9.))[1];let nl=dot(m,sun).max(0.);let fog=1.-(-z/900.).exp();for a in 0..3{let q=col[a]*tx*([1.75,1.6,1.35][a]*nl*lit+[0.30,0.36,0.45][a]*(0.5+0.5*m[1])+0.05);c[a]=q+(sky[a]-q)*fog;}}
    for a in 0..3{img[(y*w*views.len()+vi*w+x)*3+a]=((c[a]/(1.+c[a]*0.25)).clamp(0.,1.).powf(0.4545)*255.) as u8;}}}}
 let mut o=format!("P6 {} {h} 255\n",w*views.len()).into_bytes();o.extend(img);std::fs::write(&a[5],o).unwrap();
}
