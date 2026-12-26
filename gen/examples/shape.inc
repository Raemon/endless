/// The drawn form of a block, to be ported to GLSL: triangles, and for tops how far each faces up.
fn shape(c:V,h:V,look:u32,near:bool,plain:bool,org:[f32;2])->Vec<([V;3],f32)>{
 let least=h[0].min(h[1]).min(h[2]);let n=if near{4}else{1};let id=h3([c[0]*7.7+org[0],c[1]*7.7,c[2]*7.7+org[1]]);
 let place=|p:V|->V{ if plain{return [c[0]+p[0]*h[0],c[1]+p[1]*h[1],c[2]+p[2]*h[2]]}
  let mut q=p;for a in 0..3{if q[a].abs()<0.99{let j=h3([p[a]*5.+a as f32*3.1+id[0]*40.,id[1]*40.,id[2]*40.]);q[a]+=(j[0]-0.5)*0.36;}}
  let w=[c[0]+q[0]*h[0]+org[0],c[1]+q[1]*h[1],c[2]+q[2]*h[2]+org[1]];
  let a=vn3(w.map(|v|v*0.9));let b=vn3(w.map(|v|v*3.1+5.));let side=[p[0].abs()>0.99,p[1].abs()>0.99,p[2].abs()>0.99];let lip=p[1]>0.99;let y=p[1]*0.5+0.5;let mut o=[q[0]*h[0],q[1]*h[1],q[2]*h[2]];let small=(least/0.3).min(1.);
  if look==3{let t=0.3+0.7*y;let t=t+(1.-t)*0.2*b[1];for k in [0,2]{o[k]*=t;if side[k]{o[k]-=p[k]*0.012*b[k];}}if lip{o[1]-=0.02*b[1]*(least/0.05).min(1.);}return [c[0]+o[0],c[1]+o[1],c[2]+o[2]]}
  for k in [0,2]{if side[k]{let mut r=if lip{0.03*b[k]}else{0.13*a[k]+0.06*b[k]+0.05*(1.-y)*a[1]};if look==1&&!lip{r=0.09*a[k]+0.04*b[k]+if p[1]<0.{0.1*p[1].abs().powi(4)}else{0.};}if look==2{r*=0.5;}o[k]-=p[k].signum()*r*small;}}
  if side[0]&&side[2]{let cut=if look==2{0.28*h[0].min(h[2])}else if lip{(0.05*a[1]+0.02)*small}else{(0.02+0.12*a[1]*b[0])*small};o[0]-=p[0]*cut;o[2]-=p[2]*cut;}
  if lip{o[1]-=(if side[0]||side[2]{0.035*b[1]}else{0.05*a[1]})*small;}
  [c[0]+o[0],c[1]+o[1],c[2]+o[2]]};
 let mut out=vec![];for ax in 0..3{for s in [-1f32,1.]{for i in 0..n{for j in 0..n{let g=|i:usize,j:usize|{let mut p=[0.;3];p[ax]=s;p[(ax+1)%3]=-1.+2.*i as f32/n as f32;p[(ax+2)%3]=-1.+2.*j as f32/n as f32;place(p)};let (a,b,c2,d)=(g(i,j),g(i+1,j),g(i+1,j+1),g(i,j+1));for t in if (i+j)%2==0{[[a,b,c2],[a,c2,d]]}else{[[a,b,d],[b,c2,d]]}{let m=nrm(cross(sub(t[1],t[0]),sub(t[2],t[0])));out.push((t,if ax==1&&s>0.{m[1].abs()}else{0.}));}}}}}out}
